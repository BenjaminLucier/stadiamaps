//! Encoding and decoding polylines.

use proptest::prelude::*;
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

proptest! {
    #[test]
    fn points_survive_encoding_to_within_rounding(
        points in prop::collection::vec((-90.0..=90.0, -180.0..=180.0), 0..20),
        precision in 5..=6_u8,
    ) {
        let points: Vec<_> = points.into_iter().map(|(lat, lon)| Coordinate::new(lat, lon)).collect();
        let decoded = polyline::decode(&polyline::encode(&points, precision), precision).unwrap();

        prop_assert_eq!(decoded.len(), points.len());
        let tolerance = 0.500_001 * 10_f64.powi(-i32::from(precision));
        for (decoded, point) in decoded.iter().zip(&points) {
            prop_assert!((decoded.lat - point.lat).abs() <= tolerance);
            prop_assert!((decoded.lon - point.lon).abs() <= tolerance);
        }
    }

    #[test]
    fn decoding_never_panics(text in "[?-~]{0,200}|.{0,50}", precision: u8) {
        let _ = polyline::decode(&text, precision);
    }
}
