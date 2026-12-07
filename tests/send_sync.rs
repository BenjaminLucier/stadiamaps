//! The client can be shared between threads, and its futures can be spawned.

use stadiamaps::geocoding::SearchRequest;
use stadiamaps::{Client, Error, GeocodingApi, GeospatialApi, RoutingApi};

fn assert_send<T: Send>(_: T) {}
fn assert_shared<T: Clone + Send + Sync + 'static>() {}
fn assert_error<T: std::error::Error + Send + Sync + 'static>() {}
fn assert_apis<T: GeocodingApi + GeospatialApi + RoutingApi>() {}

/// As a handler that is generic over the API would call it.
fn generic_futures_are_send<T: GeocodingApi>(api: &T, request: &SearchRequest) {
    assert_send(api.search(request));
}

#[test]
fn the_client_is_shareable_and_its_futures_are_send() {
    assert_shared::<Client>();
    assert_error::<Error>();
    assert_apis::<Client>();
    let client = Client::new("key").unwrap();
    generic_futures_are_send(&client, &SearchRequest::new("Tallinn"));
}
