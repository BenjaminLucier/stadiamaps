//! Encoded polylines.
//!
//! The routing endpoints use 6 digits of precision, where most polyline tools assume 5.

use crate::error::{Error, Result};
use crate::models::Coordinate;

/// The precision of the shapes the routing endpoints return.
pub const ROUTING_PRECISION: u8 = 6;

/// Decodes a polyline with this many digits of precision.
///
/// ```
/// let points = stadiamaps::polyline::decode("_p~iF~ps|U_ulLnnqC", 5)?;
/// assert_eq!((points[0].lat, points[0].lon), (38.5, -120.2));
/// assert_eq!((points[1].lat, points[1].lon), (40.7, -120.95));
/// # Ok::<(), stadiamaps::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] if the text isn't a polyline.
pub fn decode(encoded: &str, precision: u8) -> Result<Vec<Coordinate>> {
    let invalid = || Error::InvalidInput("not an encoded polyline".into());
    let factor = 10_f64.powi(i32::from(precision));
    let mut bytes = encoded.bytes().peekable();
    let (mut lat, mut lon) = (0_i64, 0_i64);
    let mut points = Vec::new();
    while bytes.peek().is_some() {
        for value in [&mut lat, &mut lon] {
            let delta = decode_delta(&mut bytes).ok_or_else(invalid)?;
            *value = value.checked_add(delta).ok_or_else(invalid)?;
        }
        points.push(Coordinate::new(degrees(lat, factor), degrees(lon, factor)));
    }
    Ok(points)
}

/// Encodes points as a polyline with this many digits of precision.
///
/// ```
/// use stadiamaps::{models::Coordinate, polyline};
///
/// let points = [Coordinate::new(38.5, -120.2), Coordinate::new(40.7, -120.95)];
/// assert_eq!(polyline::encode(&points, 5), "_p~iF~ps|U_ulLnnqC");
/// ```
pub fn encode(points: &[Coordinate], precision: u8) -> String {
    let factor = 10_f64.powi(i32::from(precision));
    let mut encoded = String::new();
    let (mut lat, mut lon) = (0, 0);
    for point in points {
        for (previous, degrees) in [(&mut lat, point.lat), (&mut lon, point.lon)] {
            let value = units(degrees, factor);
            encode_delta(value.saturating_sub(*previous), &mut encoded);
            *previous = value;
        }
    }
    encoded
}

/// Reads one number: groups of 5 bits, lowest first, with the sign in the lowest bit.
fn decode_delta(bytes: &mut impl Iterator<Item = u8>) -> Option<i64> {
    let mut bits = 0_i64;
    for shift in (0..60).step_by(5) {
        let group = bytes.next()?.checked_sub(63).filter(|group| *group < 64)?;
        bits |= i64::from(group & 0x1f) << shift;
        if group < 0x20 {
            return Some(if bits & 1 == 0 {
                bits >> 1
            } else {
                !(bits >> 1)
            });
        }
    }
    None
}

fn encode_delta(delta: i64, encoded: &mut String) {
    let mut bits = ((delta << 1) ^ (delta >> 63)).cast_unsigned();
    loop {
        // The last group is below 0x20; the others have that bit set.
        let more = if bits >= 0x20 { 0x20 } else { 0 };
        let group = u8::try_from(bits & 0x1f).expect("5 bits fit in a u8");
        encoded.push(char::from((group | more) + 63));
        bits >>= 5;
        if more == 0 {
            break;
        }
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a coordinate is at most 180e6 units, exact in an f64"
)]
fn degrees(units: i64, factor: f64) -> f64 {
    units as f64 / factor
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "rounding to whole units is the encoding"
)]
fn units(degrees: f64, factor: f64) -> i64 {
    (degrees * factor).round() as i64
}
