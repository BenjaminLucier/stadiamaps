//! Conversions to and from `geo_types`.
#![cfg(feature = "geo")]

use geo_types::{Geometry, LineString, Point, line_string, polygon};
use serde_json::{Value, json};
use stadiamaps::Error;
use stadiamaps::models::{Coordinate, IsochroneFeature};

fn feature(geometry: &Value) -> IsochroneFeature {
    serde_json::from_value(json!({ "type": "Feature", "geometry": geometry })).unwrap()
}

#[test]
fn a_coordinate_becomes_a_point_with_longitude_first() {
    let point = Point::from(Coordinate::new(37.5, 127.0));
    assert_eq!((point.x(), point.y()), (127.0, 37.5));
}

#[test]
fn an_isochrone_polygon_keeps_its_holes() {
    let geometry = feature(&json!({
        "type": "Polygon",
        "coordinates": [
            [[0.0, 0.0], [4.0, 0.0], [4.0, 5.0], [0.0, 0.0]],
            [[2.0, 1.0], [3.0, 1.0], [3.0, 2.0], [2.0, 1.0]],
        ],
    }))
    .to_geometry()
    .unwrap();
    let expected = polygon![
        exterior: [(x: 0.0, y: 0.0), (x: 4.0, y: 0.0), (x: 4.0, y: 5.0)],
        interiors: [[(x: 2.0, y: 1.0), (x: 3.0, y: 1.0), (x: 3.0, y: 2.0)]],
    ];
    assert_eq!(geometry, Geometry::Polygon(expected));
}

#[test]
fn an_isochrone_line_becomes_a_line_string() {
    let geometry = feature(&json!({
        "type": "LineString",
        "coordinates": [[127.0, 37.5], [127.1, 37.6]],
    }))
    .to_geometry()
    .unwrap();
    let expected: LineString = line_string![(x: 127.0, y: 37.5), (x: 127.1, y: 37.6)];
    assert_eq!(geometry, Geometry::LineString(expected));
}

#[test]
fn an_unknown_or_missing_geometry_is_an_error() {
    let unknown = feature(&json!({ "type": "Blob", "coordinates": [] })).to_geometry();
    assert!(matches!(unknown, Err(Error::InvalidInput(_))));
    let missing = IsochroneFeature::new().to_geometry();
    assert!(matches!(missing, Err(Error::InvalidInput(_))));
}
