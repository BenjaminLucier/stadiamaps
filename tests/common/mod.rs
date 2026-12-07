#![allow(dead_code, reason = "each test binary uses some of these")]

use serde_json::Value;
use stadiamaps::Client;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

pub(crate) const API_KEY: &str = "secret-api-key";

/// A server that gives every request the same answer, and a client for it.
pub(crate) async fn answering(status: u16, body: Value) -> (MockServer, Client) {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(&server)
        .await;
    let client = Client::builder(API_KEY)
        .base_url(server.uri())
        .build()
        .unwrap();
    (server, client)
}

/// The only request the server received.
pub(crate) async fn only_request(server: &MockServer) -> Request {
    let mut requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    requests.remove(0)
}

/// A request's query parameters, in order.
pub(crate) fn query(request: &Request) -> Vec<(String, String)> {
    request.url.query_pairs().into_owned().collect()
}
