//! Every operation in the vendored spec has a method, so a spec update that adds one fails here.

mod common;

use std::collections::BTreeSet;

use common::answering;
use serde_json::{Value, json};
use stadiamaps::geocoding::{
    PlaceDetailsRequest, ReverseRequest, SearchRequest, StructuredSearchRequest,
};
use stadiamaps::geospatial::{HeightRequest, TzLookupRequest};
use stadiamaps::models::Coordinate;
use stadiamaps::routing::{
    Contour, CostingModel, IsochroneRequest, MapMatchRequest, MatrixRequest, NearestRoadsRequest,
    OptimizedRouteRequest, RouteRequest, TraceAttributesRequest,
};
use stadiamaps::{GeocodingApi, GeospatialApi, RoutingApi};

#[tokio::test]
async fn every_operation_in_the_spec_has_a_method() {
    let (server, client) = answering(500, json!({})).await;
    let point = || Coordinate::new(1.0, 2.0);
    let auto = || CostingModel::Auto;

    let search = SearchRequest::new("x");
    client.autocomplete(&search).await.unwrap_err();
    client.autocomplete_v2(&search).await.unwrap_err();
    client.search(&search).await.unwrap_err();
    client.search_v2(&search).await.unwrap_err();
    client
        .search_structured(&StructuredSearchRequest::new())
        .await
        .unwrap_err();
    client.search_bulk(&[search.into()]).await.unwrap_err();
    let reverse = ReverseRequest::new(point());
    client.reverse(&reverse).await.unwrap_err();
    client.reverse_v2(&reverse).await.unwrap_err();
    let place = PlaceDetailsRequest::new(["a:b:1"]);
    client.place_details(&place).await.unwrap_err();
    client.place_details_v2(&place).await.unwrap_err();

    let route = RouteRequest::new(vec![point().into()], auto());
    client.route(&route).await.unwrap_err();
    client.route_osrm(&route).await.unwrap_err();
    let optimized = OptimizedRouteRequest::new(vec![point()], auto());
    client.optimized_route(&optimized).await.unwrap_err();
    client.optimized_route_osrm(&optimized).await.unwrap_err();
    client
        .nearest_roads(&NearestRoadsRequest::new(vec![point()]))
        .await
        .unwrap_err();
    let matrix = MatrixRequest::new(vec![point().into()], vec![point().into()], auto());
    client.time_distance_matrix(&matrix).await.unwrap_err();
    let isochrone = IsochroneRequest::new(vec![point()], auto(), vec![Contour::minutes(5.0)]);
    client.isochrone(&isochrone).await.unwrap_err();
    let map_match = MapMatchRequest::from_polyline("", auto());
    client.map_match(&map_match).await.unwrap_err();
    client.map_match_osrm(&map_match).await.unwrap_err();
    let trace = TraceAttributesRequest::from_shape(vec![point().into()], auto());
    client.trace_attributes(&trace).await.unwrap_err();

    client
        .elevation(&HeightRequest::from_shape(vec![point()]))
        .await
        .unwrap_err();
    let tz = TzLookupRequest::new(point());
    client.tz_lookup(&tz).await.unwrap_err();
    client.tz_lookup_v2(&tz).await.unwrap_err();

    let called: BTreeSet<_> = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .map(|request| format!("{} {}", request.method, request.url.path()))
        .collect();

    let spec: Value = serde_saphyr::from_str(include_str!("../spec/openapi.yaml")).unwrap();
    let specified: BTreeSet<_> = spec["paths"]
        .as_object()
        .unwrap()
        .iter()
        .flat_map(|(path, item)| {
            item.as_object()
                .unwrap()
                .keys()
                .map(move |method| format!("{} {path}", method.to_uppercase()))
        })
        .collect();
    assert_eq!(called, specified);
}
