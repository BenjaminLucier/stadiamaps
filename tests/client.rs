//! Authentication, configuration and errors.

mod common;

use std::error::Error as _;
use std::time::Duration;

use common::{API_KEY, answering, only_request};
use serde_json::json;
use stadiamaps::geospatial::TzLookupRequest;
use stadiamaps::models::Coordinate;
use stadiamaps::{Client, Error, GeospatialApi};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

fn seoul() -> TzLookupRequest {
    TzLookupRequest::new(Coordinate::new(37.56, 126.99))
}

#[tokio::test]
async fn the_key_is_sent_in_the_header_and_not_in_the_url() {
    let (server, client) = answering(500, json!({})).await;
    client.tz_lookup_v2(&seoul()).await.unwrap_err();

    let request = only_request(&server).await;
    assert_eq!(
        request.headers["authorization"],
        format!("Stadia-Auth {API_KEY}")
    );
    assert!(!request.url.as_str().contains(API_KEY));
}

#[tokio::test]
async fn a_failed_request_names_the_endpoint_but_not_the_key_or_the_query() {
    // Nothing listens on port 1.
    let client = Client::builder(API_KEY)
        .base_url("http://127.0.0.1:1")
        .build()
        .unwrap();
    let err = client.tz_lookup_v2(&seoul()).await.unwrap_err();
    assert_eq!(err.to_string(), "request to tz/lookup/v2 failed");

    let mut text = format!("{err:?}");
    let mut source = err.source();
    while let Some(err) = source {
        text.push_str(&err.to_string());
        source = err.source();
    }
    for private in [API_KEY, "37.56", "126.99"] {
        assert!(!text.contains(private), "{private} is in {text}");
    }
}

#[test]
fn debug_output_hides_the_key() {
    let builder = Client::builder(API_KEY);
    assert!(!format!("{builder:?}").contains(API_KEY));
    assert!(!format!("{:?}", builder.build().unwrap()).contains(API_KEY));
}

#[test]
fn a_base_url_with_credentials_is_rejected_without_showing_them() {
    for base_url in [
        "https://user:hunter2@proxy.example/api",
        "https://hunter2@proxy.example/api",
        "https://:hunter2@proxy.example/api",
        "https://user:hunter2@not a host",
    ] {
        let builder = Client::builder(API_KEY).base_url(base_url);
        assert!(!format!("{builder:?}").contains("hunter2"));
        match builder.build() {
            Err(err @ Error::InvalidInput(_)) => {
                assert!(!format!("{err} {err:?}").contains("hunter2"));
            }
            other => panic!("{base_url}: {other:?}"),
        }
    }
}

#[test]
fn debug_output_hides_the_base_url_query() {
    let builder = Client::builder(API_KEY).base_url("https://proxy.example/api?token=hunter2");
    for debug in [
        format!("{builder:?}"),
        format!("{:?}", builder.build().unwrap()),
    ] {
        assert!(!debug.contains("hunter2"));
        assert!(debug.contains("https://proxy.example/api/"));
    }
}

#[tokio::test]
async fn each_error_shape_gives_its_message() {
    for (body, expected) in [
        (
            json!({"error": "No valid authentication provided."}),
            Some("No valid authentication provided."),
        ),
        (
            json!({"geocoding": {"errors": ["bad layer", "bad size"]}}),
            Some("bad layer, bad size"),
        ),
        (
            json!({"geocoding": {"error": "bad layer"}}),
            Some("bad layer"),
        ),
        (
            json!({"code": "NoRoute", "message": "No route"}),
            Some("No route"),
        ),
        (json!(["unexpected"]), None),
    ] {
        let (_server, client) = answering(400, body).await;
        match client.tz_lookup(&seoul()).await.unwrap_err() {
            Error::Api {
                status, message, ..
            } => assert_eq!((status, message.as_deref()), (400, expected)),
            other => panic!("{other:?}"),
        }
    }
}

#[tokio::test]
async fn an_error_body_that_is_not_json_keeps_the_status() {
    let long = "é".repeat(500);
    let cut = format!("{}…", "é".repeat(200));
    for (status, body, content_type, expected) in [
        (502, "<html>Bad Gateway</html>", "text/html", None),
        (500, "", "text/plain", None),
        (500, " \n", "text/plain", None),
        (
            429,
            "slow down\n",
            "text/plain; charset=utf-8",
            Some("slow down"),
        ),
        (
            429,
            "error code: 1015",
            "Text/Plain",
            Some("error code: 1015"),
        ),
        (500, &long, "text/plain", Some(cut.as_str())),
    ] {
        let server = MockServer::start().await;
        Mock::given(any())
            .respond_with(ResponseTemplate::new(status).set_body_raw(body, content_type))
            .mount(&server)
            .await;
        let client = Client::builder(API_KEY)
            .base_url(server.uri())
            .build()
            .unwrap();

        match client.tz_lookup(&seoul()).await.unwrap_err() {
            Error::Api {
                status: got,
                message,
                ..
            } => assert_eq!((got, message.as_deref()), (status, expected), "{body:?}"),
            other => panic!("{other:?}"),
        }
    }
}

#[tokio::test]
async fn a_redirect_to_another_host_does_not_get_the_key() {
    let (other, _) = answering(500, json!({})).await;
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(307).insert_header("location", other.uri()))
        .mount(&server)
        .await;
    let client = Client::builder(API_KEY)
        .base_url(server.uri())
        .build()
        .unwrap();

    client.tz_lookup(&seoul()).await.unwrap_err();
    assert!(
        !only_request(&other)
            .await
            .headers
            .contains_key("authorization")
    );
}

#[tokio::test]
async fn a_rate_limit_says_how_long_to_wait() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "7"))
        .mount(&server)
        .await;
    let client = Client::builder(API_KEY)
        .base_url(server.uri())
        .build()
        .unwrap();

    let err = client.tz_lookup(&seoul()).await.unwrap_err();
    assert!(err.is_rate_limited());
    assert_eq!(err.retry_after(), Some(Duration::from_secs(7)));
}

#[tokio::test]
async fn a_base_url_keeps_its_path() {
    let (server, _) = answering(500, json!({})).await;
    let client = Client::builder(API_KEY)
        .base_url(format!("{}/proxy?ignored=1", server.uri()))
        .build()
        .unwrap();
    client.tz_lookup(&seoul()).await.unwrap_err();
    assert_eq!(
        only_request(&server).await.url.path(),
        "/proxy/tz/lookup/v1"
    );
}

#[test]
fn unusable_settings_are_rejected() {
    for builder in [
        Client::builder(""),
        Client::builder("line\nbreak"),
        Client::builder(API_KEY).base_url("not a url"),
        Client::builder(API_KEY).base_url("ftp://example.com"),
    ] {
        assert!(matches!(builder.build(), Err(Error::InvalidInput(_))));
    }
}
