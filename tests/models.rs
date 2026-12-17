//! The generated models against the spec's own example responses.

use serde::de::DeserializeOwned;
use serde_json::json;
use stadiamaps::models::{
    GeocodeResponse, HeightResponse, IsochroneResponse, Layer, LevelOrRange, LinearCostFactor,
    LinearCostFeature, LinearCostLineString, LinearCostShape, LocateAccessRestriction,
    LocateObject, MapMatchRouteResponse, MatrixDistance, MatrixResponse, RestrictionValue,
    RouteResponse, SpeedLimit, TimeDomain,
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

    let matrix: MatrixResponse = decode("matrixResponse");
    assert_eq!(matrix.sources_to_targets.len(), 1);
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

/// Decodes `json`, checks it, and checks that encoding gives the same JSON back.
fn round_trips<T: DeserializeOwned + serde::Serialize + PartialEq + std::fmt::Debug>(
    json: &serde_json::Value,
    expected: &T,
) {
    let value: T = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(&value, expected);
    assert_eq!(&serde_json::to_value(&value).unwrap(), json);
}

#[test]
fn a_speed_limit_is_a_number_or_unlimited() {
    round_trips(&json!(50), &SpeedLimit::Kph(50));
    round_trips(&json!(0), &SpeedLimit::Kph(0));
    round_trips(&json!("unlimited"), &SpeedLimit::Unlimited);
    round_trips(&json!("walk"), &SpeedLimit::Unknown("walk".into()));
    serde_json::from_value::<SpeedLimit>(json!(true)).unwrap_err();
}

#[test]
fn a_restriction_value_is_a_bool_a_number_or_a_time_domain() {
    round_trips(&json!(true), &RestrictionValue::Bool(true));
    round_trips(&json!(3.8), &RestrictionValue::Number(3.8));
    let mut time = TimeDomain::new();
    time.time_domain = Some(1_234_567);
    round_trips(
        &json!({"time_domain": 1_234_567}),
        &RestrictionValue::TimeDomain(time),
    );

    let restriction: LocateAccessRestriction = serde_json::from_value(json!({
        "type": "timed_denied", "except_destination": false, "value": {"time_domain": 7},
        "truck": true,
    }))
    .unwrap();
    assert_eq!(restriction.truck, Some(true));
    assert!(matches!(restriction.value, RestrictionValue::TimeDomain(_)));
}

#[test]
fn a_linear_cost_factor_is_a_polyline_or_a_geojson_feature() {
    let mut shape = LinearCostShape::new("_p~iF~ps|U_ulLnnqC");
    shape.factor = Some(2.0);
    round_trips(
        &json!({"shape": "_p~iF~ps|U_ulLnnqC", "factor": 2.0}),
        &LinearCostFactor::Shape(shape),
    );

    let feature = LinearCostFeature::new(LinearCostLineString::new(vec![
        [-12.02, 3.85],
        [-12.1, 4.0],
    ]));
    round_trips(
        &json!({"type": "Feature", "geometry": {
            "type": "LineString", "coordinates": [[-12.02, 3.85], [-12.1, 4.0]],
        }}),
        &LinearCostFactor::Feature(feature),
    );
}

#[test]
fn a_level_is_a_number_or_a_range() {
    round_trips(&json!(-1.0), &LevelOrRange::Level(-1.0));
    round_trips(&json!([0.0, 2.0]), &LevelOrRange::Range([0.0, 2.0]));
}
