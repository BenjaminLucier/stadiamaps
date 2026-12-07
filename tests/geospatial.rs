//! Elevation and time zones.

mod common;

use common::{answering, only_request, query};
use serde_json::{Value, json};
use stadiamaps::GeospatialApi;
use stadiamaps::geospatial::{HeightRequest, ShapeFormat, TzLookupRequest};
use stadiamaps::models::Coordinate;

#[tokio::test]
async fn a_time_zone_is_looked_up_for_a_point_and_time() {
    let (server, client) = answering(
        200,
        json!({
            "tz_id": "Europe/Zurich",
            "utc_offset": 7200,
            "is_dst": true,
            "timestamp": 1_749_479_378,
            "local_rfc_2822_timestamp": null,
            "local_rfc_3339_timestamp": "2025-06-09T16:29:38+02:00",
        }),
    )
    .await;

    let request = TzLookupRequest::new(Coordinate::new(47.0, 8.5)).timestamp(1_749_479_378);
    let tz = client.tz_lookup_v2(&request).await.unwrap();
    assert_eq!(
        (tz.tz_id.as_str(), tz.utc_offset, tz.is_dst),
        ("Europe/Zurich", 7200, true)
    );

    let request = only_request(&server).await;
    assert_eq!(request.url.path(), "/tz/lookup/v2");
    assert_eq!(
        query(&request),
        [("lat", "47"), ("lng", "8.5"), ("timestamp", "1749479378")]
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
    );
}

#[tokio::test]
async fn elevation_takes_points_or_a_polyline() {
    let points = HeightRequest::from_shape(vec![Coordinate::new(59.4, 24.7)]);
    let polyline = HeightRequest::from_polyline("_izlhA", ShapeFormat::Polyline5);
    for (request, sent) in [
        (points, json!({"shape": [{"lat": 59.4, "lon": 24.7}]})),
        (
            polyline,
            json!({"encoded_polyline": "_izlhA", "shape_format": "polyline5"}),
        ),
    ] {
        let (server, client) = answering(200, json!({"height": [36, null]})).await;
        let response = client.elevation(&request).await.unwrap();
        assert_eq!(response.height, Some(vec![Some(36.0), None]));
        assert_eq!(
            only_request(&server).await.body_json::<Value>().unwrap(),
            sent
        );
    }
}
