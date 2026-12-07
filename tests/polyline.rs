//! Encoding and decoding polylines.

use stadiamaps::models::Coordinate;
use stadiamaps::{Error, polyline};

#[test]
fn a_polyline_round_trips() {
    let points = [
        Coordinate::new(90.0, -180.0),
        Coordinate::new(-90.0, 180.0),
        Coordinate::new(0.0, 0.000_001),
    ];
    let encoded = polyline::encode(&points, 6);
    assert_eq!(polyline::decode(&encoded, 6).unwrap(), points);
    assert_eq!(polyline::decode("", 6).unwrap(), []);
}

#[test]
fn a_malformed_polyline_is_an_error() {
    let endless = "~".repeat(100);
    // Cut off in a number, cut off after a latitude, bytes outside the alphabet, and a number that
    // never ends.
    for malformed in ["_p~", "_p~iF", "\n\n", "é", &endless] {
        let result = polyline::decode(malformed, 6);
        assert!(
            matches!(result, Err(Error::InvalidInput(_))),
            "{malformed:?}"
        );
    }
}
