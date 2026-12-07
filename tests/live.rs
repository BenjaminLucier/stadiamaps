//! Tests against the real Stadia Maps API. All are ignored by default, and they use credits:
//!
//! ```sh
//! STADIA_MAPS_API_KEY=... cargo test --all-features --test live -- --ignored
//! ```

use stadiamaps::geocoding::{
    BulkQuery, Layer, PlaceDetailsRequest, ReverseRequest, SearchRequest, StructuredSearchRequest,
};
use stadiamaps::geospatial::{HeightRequest, TzLookupRequest};
use stadiamaps::models::{Coordinate, MapMatchWaypoint};
use stadiamaps::routing::{
    Contour, CostingModel, IsochroneRequest, MapMatchRequest, MatrixRequest, NearestRoadsRequest,
    OptimizedRouteRequest, RouteRequest, TraceAttributesRequest,
};
use stadiamaps::{Client, EU_BASE_URL, GeocodingApi, GeospatialApi, RoutingApi};

fn key() -> String {
    std::env::var("STADIA_MAPS_API_KEY").expect("STADIA_MAPS_API_KEY must be set for live tests")
}

fn client() -> Client {
    Client::new(key()).unwrap()
}

fn assert_found<T>(features: &[T]) {
    assert_ne!(features.len(), 0, "nothing was found");
}

/// Three points in central Tallinn.
fn tallinn() -> [Coordinate; 3] {
    [
        Coordinate::new(59.4370, 24.7536),
        Coordinate::new(59.4340, 24.7450),
        Coordinate::new(59.4401, 24.7372),
    ]
}

fn stops<T: From<Coordinate>>() -> Vec<T> {
    tallinn().map(T::from).into()
}

#[tokio::test]
#[ignore = "calls the real API"]
async fn geocoding_v1_answers() {
    let client = client();
    let tallinn_city = SearchRequest::new("Tallinn").layers([Layer::Locality]);

    let found = client.search(&tallinn_city).await.unwrap();
    let place = found.features[0].properties.as_ref().unwrap();
    assert_eq!(place.name.as_deref(), Some("Tallinn"));

    let gid = place.gid.clone().unwrap();
    let details = client.place_details(&PlaceDetailsRequest::new([gid])).await;
    assert_eq!(details.unwrap().features.len(), 1);

    let suggestions = client.autocomplete(&SearchRequest::new("Tallin")).await;
    assert_found(&suggestions.unwrap().features);

    let reverse = ReverseRequest::new(tallinn()[0].clone());
    assert_found(&client.reverse(&reverse).await.unwrap().features);

    let mut address = StructuredSearchRequest::new();
    address.locality = Some("Tallinn".to_owned());
    address.country = Some("Estonia".to_owned());
    let structured = client.search_structured(&address).await.unwrap();
    assert_found(&structured.features);

    let queries: [BulkQuery; 3] = [tallinn_city.into(), address.into(), reverse.into()];
    let answers = client.search_bulk(&queries).await.unwrap();
    let statuses: Vec<_> = answers.iter().map(|answer| answer.status).collect();
    assert_eq!(statuses, [200, 200, 200]);
}

#[tokio::test]
#[ignore = "calls the real API"]
async fn geocoding_v2_answers() {
    let client = client();

    let found = client.search_v2(&SearchRequest::new("Tallinn")).await;
    let gid = found.unwrap().features[0].properties.gid.clone();

    let details = client
        .place_details_v2(&PlaceDetailsRequest::new([gid]))
        .await;
    assert!(details.unwrap().features[0].coordinate().is_some());

    let suggestions = client.autocomplete_v2(&SearchRequest::new("Tallin")).await;
    assert_found(&suggestions.unwrap().features);

    let reverse = ReverseRequest::new(tallinn()[0].clone());
    let nearby = client.reverse_v2(&reverse).await.unwrap();
    assert_found(&nearby.features);
}

#[tokio::test]
#[ignore = "calls the real API"]
async fn routing_answers() {
    let client = client();
    let walk = CostingModel::Pedestrian;

    let request = RouteRequest::new(stops(), walk.clone());
    let route = client.route(&request).await.unwrap();
    assert_eq!(route.trip.legs.len(), 2);
    assert!(route.trip.legs[0].coordinates().unwrap().len() > 2);
    client.route_osrm(&request).await.unwrap();

    let request = OptimizedRouteRequest::new(stops(), walk.clone());
    client.optimized_route(&request).await.unwrap();
    client.optimized_route_osrm(&request).await.unwrap();

    let request = MatrixRequest::new(stops(), stops(), walk.clone());
    let matrix = client.time_distance_matrix(&request).await.unwrap();
    assert_eq!(matrix.sources_to_targets.len(), 3);

    let start = vec![tallinn()[0].clone()];
    let mut request =
        IsochroneRequest::new(start.clone(), walk.clone(), vec![Contour::minutes(10.0)]);
    request.polygons = Some(true);
    let area = client.isochrone(&request).await.unwrap();
    assert_eq!(area.features.len(), 1);
    #[cfg(feature = "geo")]
    area.features[0].to_geometry().unwrap();

    let roads = client.nearest_roads(&NearestRoadsRequest::new(start)).await;
    assert_eq!(roads.unwrap().len(), 1);

    let shape = route.trip.legs[0].shape.clone();
    let request = MapMatchRequest::from_polyline(shape.clone(), walk.clone());
    client.map_match(&request).await.unwrap();

    let points = route.trip.legs[0].coordinates().unwrap();
    let points = points.into_iter().map(MapMatchWaypoint::from).collect();
    let request = TraceAttributesRequest::from_shape(points, walk);
    client.trace_attributes(&request).await.unwrap();
}

#[tokio::test]
#[ignore = "calls the real API"]
async fn geospatial_answers() {
    let client = client();

    let request = HeightRequest::from_shape(tallinn().into());
    let elevation = client.elevation(&request).await.unwrap();
    assert_eq!(elevation.height.unwrap().len(), 3);

    let request = TzLookupRequest::new(tallinn()[0].clone());
    let zone = client.tz_lookup(&request).await.unwrap();
    assert_eq!(zone.tz_id, "Europe/Tallinn");
    let zone = client.tz_lookup_v2(&request).await.unwrap();
    assert_eq!(zone.tz_id, "Europe/Tallinn");
}

#[tokio::test]
#[ignore = "calls the real API"]
async fn the_eu_endpoint_answers() {
    let client = Client::builder(key())
        .base_url(EU_BASE_URL)
        .build()
        .unwrap();
    let found = client.search(&SearchRequest::new("Tallinn")).await.unwrap();
    assert_found(&found.features);
}
