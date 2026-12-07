//! Geocoding requests and responses.

mod common;

use common::{answering, only_request, query};
use serde_json::{Value, json};
use stadiamaps::geocoding::{
    Boundary, BulkQuery, Layer, PlaceDetailsRequest, ReverseRequest, SearchRequest, Source,
    StructuredSearchRequest,
};
use stadiamaps::models::Coordinate;
use stadiamaps::{Error, GeocodingApi};

fn no_results() -> Value {
    json!({"type": "FeatureCollection", "geocoding": {"attribution": "x"}, "features": []})
}

/// Expected query parameters, as the owned pairs a request has.
fn pairs<const N: usize>(pairs: [(&str, &str); N]) -> Vec<(String, String)> {
    let mut pairs = pairs.map(|(name, value)| (name.to_owned(), value.to_owned()));
    pairs.sort();
    pairs.into()
}

fn sorted(mut pairs: Vec<(String, String)>) -> Vec<(String, String)> {
    pairs.sort();
    pairs
}

#[tokio::test]
async fn a_search_sends_every_option() {
    let (server, client) = answering(200, no_results()).await;
    let request = SearchRequest::new("Põhja pst 27 & co")
        .focus(Coordinate::new(59.4, 24.7))
        .boundary(Boundary::Circle {
            center: Coordinate::new(59.0, 24.0),
            radius_km: 35.0,
        })
        .layers([Layer::Address, Layer::Unknown("metro".into())])
        .sources([Source::Openstreetmap])
        .countries(["EE", "FI"])
        .within_gid("whosonfirst:country:1")
        .size(5)
        .lang("en");
    client.search(&request).await.unwrap();

    let request = only_request(&server).await;
    assert_eq!(request.url.path(), "/geocoding/v1/search");
    assert_eq!(
        sorted(query(&request)),
        pairs([
            ("text", "Põhja pst 27 & co"),
            ("focus.point.lat", "59.4"),
            ("focus.point.lon", "24.7"),
            ("boundary.circle.lat", "59"),
            ("boundary.circle.lon", "24"),
            ("boundary.circle.radius", "35"),
            ("layers", "address,metro"),
            ("sources", "openstreetmap"),
            ("boundary.country", "EE,FI"),
            ("boundary.gid", "whosonfirst:country:1"),
            ("size", "5"),
            ("lang", "en"),
        ])
    );
}

#[tokio::test]
async fn unset_options_are_not_sent() {
    let (server, client) = answering(200, no_results()).await;
    client.search_v2(&SearchRequest::new("x")).await.unwrap();
    assert_eq!(query(&only_request(&server).await), pairs([("text", "x")]));
}

#[tokio::test]
async fn a_rectangle_sends_both_corners() {
    let (server, client) = answering(200, no_results()).await;
    let request = SearchRequest::new("x").boundary(Boundary::Rect {
        min: Coordinate::new(1.0, 2.0),
        max: Coordinate::new(3.0, 4.0),
    });
    client.autocomplete(&request).await.unwrap();
    assert_eq!(
        sorted(query(&only_request(&server).await)),
        pairs([
            ("text", "x"),
            ("boundary.rect.min_lat", "1"),
            ("boundary.rect.min_lon", "2"),
            ("boundary.rect.max_lat", "3"),
            ("boundary.rect.max_lon", "4"),
        ])
    );
}

#[tokio::test]
async fn place_details_joins_the_gids() {
    let (server, client) = answering(200, no_results()).await;
    let request = PlaceDetailsRequest::new(["a:b:1", "a:b:2"]).lang("et");
    client.place_details_v2(&request).await.unwrap();
    assert_eq!(
        sorted(query(&only_request(&server).await)),
        pairs([("ids", "a:b:1,a:b:2"), ("lang", "et")])
    );
}

#[tokio::test]
async fn a_bulk_search_mixes_queries_and_reports_each_status() {
    let (server, client) = answering(
        200,
        json!([
            {"status": 200, "response": no_results()},
            {"status": 400, "msg": "bad layer"},
            {"status": 200, "response": no_results()},
        ]),
    )
    .await;

    let mut address = StructuredSearchRequest::new();
    address.address = Some("11 Wall St".into());
    let queries: [BulkQuery; 3] = [
        SearchRequest::new("Tallinn")
            .layers([Layer::Locality])
            .into(),
        address.into(),
        ReverseRequest::new(Coordinate::new(48.8, 2.3))
            .radius_km(0.5)
            .into(),
    ];
    let responses = client.search_bulk(&queries).await.unwrap();
    assert_eq!(responses[1].msg.as_deref(), Some("bad layer"));
    assert!(responses[1].response.is_none());

    assert_eq!(
        only_request(&server).await.body_json::<Value>().unwrap(),
        json!([
            {"endpoint": "/v1/search", "query": {"text": "Tallinn", "layers": ["locality"]}},
            {"endpoint": "/v1/search/structured", "query": {"address": "11 Wall St"}},
            {"endpoint": "/v1/reverse", "query": {
                "point.lat": 48.8, "point.lon": 2.3, "boundary.circle.radius": 0.5,
            }},
        ])
    );
}

#[tokio::test]
async fn errors_listed_in_a_200_response_are_errors() {
    for body in [
        json!({"geocoding": {"errors": ["bad layer"]}, "features": []}),
        json!({
            "type": "FeatureCollection",
            "geocoding": {"attribution": "x", "error": "bad layer"},
            "features": [],
        }),
    ] {
        let v2 = body["geocoding"]["error"].is_string();
        let (_server, client) = answering(200, body).await;
        let request = SearchRequest::new("x");
        let err = if v2 {
            client.search_v2(&request).await.unwrap_err()
        } else {
            client.search(&request).await.unwrap_err()
        };
        assert!(
            matches!(&err, Error::Api { status: 200, message: Some(m), .. } if m == "bad layer"),
            "{err:?}"
        );
    }
}

#[tokio::test]
async fn a_place_has_a_coordinate_unless_it_came_from_autocomplete() {
    let place = |geometry: Value| {
        json!({
            "type": "FeatureCollection",
            "geocoding": {"attribution": "x"},
            "features": [{"type": "Feature", "geometry": geometry, "properties": {
                "gid": "whosonfirst:locality:1",
                "layer": "locality",
                "name": "Seoul",
                "precision": "centroid",
            }}],
        })
    };
    let request = SearchRequest::new("Seoul");

    let (_server, client) = answering(
        200,
        place(json!({"type": "Point", "coordinates": [127.0, 37.5]})),
    )
    .await;
    let expected = Some(Coordinate::new(37.5, 127.0));
    let v1 = client.search(&request).await.unwrap();
    assert_eq!(v1.features[0].coordinate(), expected);
    let v2 = client.search_v2(&request).await.unwrap();
    assert_eq!(v2.features[0].coordinate(), expected);
    assert_eq!(v2.features[0].properties.layer, Layer::Locality);

    let (_server, client) = answering(200, place(Value::Null)).await;
    let suggestions = client.autocomplete_v2(&request).await.unwrap();
    assert_eq!(suggestions.features[0].coordinate(), None);
}

#[tokio::test]
async fn a_test_double_only_answers_what_it_implements() {
    struct Fake;
    impl GeocodingApi for Fake {}

    let err = Fake.search(&SearchRequest::new("x")).await.unwrap_err();
    assert!(matches!(err, Error::Unimplemented("search")));
}
