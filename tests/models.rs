//! The generated models against the spec's own example responses.

use serde::de::DeserializeOwned;
use stadiamaps::models::{
    GeocodeResponse, HeightResponse, IsochroneResponse, Layer, LocateObject, MapMatchRouteResponse,
    MatrixDistance, RouteResponse,
};

/// The `example` of a schema in the vendored spec.
fn example(schema: &str) -> serde_json::Value {
    let spec = include_str!("../spec/openapi.yaml");
    let spec: serde_json::Value = serde_saphyr::from_str(spec).unwrap();
    let example = spec["components"]["schemas"][schema]["example"].clone();
    assert!(!example.is_null(), "{schema} has no example");
    example
}

fn decode<T: DeserializeOwned>(schema: &str) -> T {
    serde_json::from_value(example(schema)).unwrap()
}

#[test]
fn the_specs_example_responses_decode() {
    let geocode: GeocodeResponse = decode("geocodeResponse");
    let properties = geocode.features[0].properties.as_ref().unwrap();
    assert_eq!(properties.layer, Some(Layer::Address));
    assert_eq!(properties.country_a.as_deref(), Some("USA"));

    let route: RouteResponse = decode("routeResponse");
    assert_eq!(route.trip.legs.len(), 1);

    let map_match: MapMatchRouteResponse = decode("mapMatchRouteResponse");
    assert_eq!(map_match.trip.status, 0);

    let roads: Vec<LocateObject> = decode("nearestRoadsResponse");
    assert_eq!(roads[0].edges.as_ref().unwrap().len(), 2);

    let isochrone: IsochroneResponse = decode("isochroneResponse");
    assert_eq!(isochrone.features.len(), 1);
}

#[test]
fn heights_without_data_decode_as_none() {
    let heights: HeightResponse =
        serde_json::from_str(r#"{"height": [12.5, null], "range_height": [[0, null]]}"#).unwrap();
    assert_eq!(heights.height, Some(vec![Some(12.5), None]));
    assert_eq!(heights.range_height, Some(vec![(0.0, None)]));
}

#[test]
fn an_unroutable_matrix_pair_decodes_as_none() {
    let pair: MatrixDistance =
        serde_json::from_str(r#"{"distance": null, "time": null, "from_index": 0, "to_index": 1}"#)
            .unwrap();
    assert_eq!((pair.distance, pair.time), (None, None));
}

#[test]
fn an_unknown_enum_value_survives_a_round_trip() {
    let layer: Layer = serde_json::from_str(r#""metro""#).unwrap();
    assert_eq!(layer, Layer::Unknown("metro".into()));
    assert_eq!(serde_json::to_string(&layer).unwrap(), r#""metro""#);
    assert_eq!(Layer::from("poi"), Layer::Poi);
}

#[test]
fn spec_version_is_the_vendored_specs() {
    let spec: serde_json::Value =
        serde_saphyr::from_str(include_str!("../spec/openapi.yaml")).unwrap();
    assert_eq!(spec["info"]["version"], stadiamaps::SPEC_VERSION);
}
