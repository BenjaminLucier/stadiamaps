//! Routing requests and responses.

mod common;

use common::{answering, only_request};
use serde_json::{Value, json};
use stadiamaps::models::{AutoCostingOptions, Coordinate};
use stadiamaps::routing::{
    CostingModel, CostingOptions, DistanceUnit, RouteRequest, RoutingWaypoint, TimeConstraintV1,
};
use stadiamaps::{Error, RoutingApi};

fn request() -> RouteRequest {
    RouteRequest::new(
        vec![
            RoutingWaypoint::new(60.5, -149.5),
            Coordinate::new(60.6, -149.6).into(),
        ],
        CostingModel::AutoTraffic,
    )
}

#[tokio::test]
async fn a_route_request_sends_typed_valhalla_options() {
    let (server, client) = answering(400, json!({"error": "No path"})).await;
    let mut auto = AutoCostingOptions::new();
    auto.use_tolls = Some(0.0);
    let mut options = CostingOptions::new();
    options.auto = Some(auto);
    let mut request = request();
    request.costing_options = Some(options);
    request.units = Some(DistanceUnit::Mi);
    request.date_time = Some(TimeConstraintV1::depart_at("2025-07-03T08:06"));

    let err = client.route(&request).await.unwrap_err();
    assert!(matches!(err, Error::Api { status: 400, message: Some(m), .. } if m == "No path"));
    assert_eq!(
        only_request(&server).await.body_json::<Value>().unwrap(),
        json!({
            "locations": [{"lat": 60.5, "lon": -149.5}, {"lat": 60.6, "lon": -149.6}],
            "costing": "auto_traffic",
            "costing_options": {"auto": {"use_tolls": 0.0}},
            "units": "mi",
            "date_time": {"type": "depart_at", "value": "2025-07-03T08:06"},
        })
    );
}

#[tokio::test]
async fn a_route_leg_decodes_its_shape_at_six_digits() {
    let summary = json!({
        "time": 11.487, "length": 0.176, "cost": 15.508,
        "min_lat": 60.534_715, "min_lon": -149.54858, "max_lat": 60.535_008, "max_lon": -149.543_469,
        "has_time_restrictions": false, "has_toll": false, "has_highway": false,
        "has_ferry": false,
    });
    let shape = "_p~iF~ps|U_ulLnnqC";
    let (_server, client) = answering(
        200,
        json!({"trip": {
            "status": 0, "status_message": "Found route between points", "units": "kilometers",
            "language": "en-US", "locations": [], "summary": summary,
            "legs": [{"shape": shape, "summary": summary}],
        }}),
    )
    .await;

    let response = client.route(&request()).await.unwrap();
    assert_eq!(
        response.trip.legs[0].coordinates().unwrap(),
        [
            Coordinate::new(3.85, -12.02),
            Coordinate::new(4.07, -12.095)
        ]
    );
}

#[tokio::test]
async fn the_osrm_methods_ask_for_the_osrm_format() {
    let (server, client) = answering(200, json!({"code": "Ok", "routes": []})).await;
    let response = client.route_osrm(&request()).await.unwrap();
    assert_eq!(response.code.as_str(), "Ok");

    let body: Value = only_request(&server).await.body_json().unwrap();
    assert_eq!(body["format"], "osrm");
    assert_eq!(body["costing"], "auto_traffic");
}
