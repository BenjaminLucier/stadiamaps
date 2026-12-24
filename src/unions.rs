//! Values the spec gives as a `oneOf` that the generator can't model, written by hand.
//!
//! They are re-exported from [`models`](crate::models), where the generated fields name them.

use serde::{Deserialize, Serialize};

use crate::models::{GeoJsonGeometryBaseType, GeocodingGeoJsonFeatureType};

/// A speed limit: kilometers per hour, or `"unlimited"` where there is no posted limit.
///
/// `Kph(0)` means the limit is unknown.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SpeedLimit {
    /// A limit in kilometers per hour.
    Kph(i64),
    /// `"unlimited"`: no posted limit.
    Unlimited,
    /// A string this version of the crate doesn't know. It is sent as is.
    Unknown(String),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SpeedLimitRepr {
    Kph(i64),
    Text(String),
}

impl Serialize for SpeedLimit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Kph(kph) => serializer.serialize_i64(*kph),
            Self::Unlimited => serializer.serialize_str("unlimited"),
            Self::Unknown(text) => serializer.serialize_str(text),
        }
    }
}

impl<'de> Deserialize<'de> for SpeedLimit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match SpeedLimitRepr::deserialize(deserializer)? {
            SpeedLimitRepr::Kph(kph) => Self::Kph(kph),
            SpeedLimitRepr::Text(text) if text == "unlimited" => Self::Unlimited,
            SpeedLimitRepr::Text(text) => Self::Unknown(text),
        })
    }
}

/// The schedule of a timed restriction.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TimeDomain {
    /// An opaque integer encoding the schedule in local time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_domain: Option<i64>,
}

impl TimeDomain {
    /// Creates a value with no schedule set.
    pub fn new() -> Self {
        Self::default()
    }
}

/// The limit or access rule of a
/// [`LocateAccessRestriction`](crate::models::LocateAccessRestriction).
///
/// What it means depends on the restriction's `type`: a boolean for `hazmat`, a number for the
/// `max_*` types, and a [`TimeDomain`] for the timed and destination types.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum RestrictionValue {
    /// A yes or no rule.
    Bool(bool),
    /// A dimension, a weight or a count.
    Number(f64),
    /// A schedule.
    TimeDomain(TimeDomain),
}

/// A line to adjust the cost of, as an encoded polyline.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LinearCostShape {
    /// An encoded polyline with six digits of precision and at least two coordinates.
    pub shape: String,
    /// Above 1 discourages traversal and below 1 favors it. Omitted means 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub factor: Option<f64>,
}

impl LinearCostShape {
    /// Creates a value with no factor.
    pub fn new(shape: impl Into<String>) -> Self {
        Self {
            shape: shape.into(),
            factor: None,
        }
    }
}

/// The line of a [`LinearCostFeature`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LinearCostLineString {
    /// Always `LineString`.
    pub r#type: GeoJsonGeometryBaseType,
    /// At least two positions, each longitude then latitude in decimal degrees.
    pub coordinates: Vec<[f64; 2]>,
}

impl LinearCostLineString {
    /// Creates a line from its positions, longitude first.
    pub fn new(coordinates: Vec<[f64; 2]>) -> Self {
        Self {
            r#type: GeoJsonGeometryBaseType::LineString,
            coordinates,
        }
    }
}

/// The properties of a [`LinearCostFeature`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LinearCostProperties {
    /// Above 1 discourages traversal and below 1 favors it. Omitted means 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub factor: Option<f64>,
}

/// A line to adjust the cost of, as a `GeoJSON` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LinearCostFeature {
    /// Always `Feature`.
    pub r#type: GeocodingGeoJsonFeatureType,
    /// The line.
    pub geometry: LinearCostLineString,
    /// Carries the factor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub properties: Option<LinearCostProperties>,
}

impl LinearCostFeature {
    /// Creates a feature with no properties.
    pub fn new(geometry: LinearCostLineString) -> Self {
        Self {
            r#type: GeocodingGeoJsonFeatureType::Feature,
            geometry,
            properties: None,
        }
    }
}

/// One road line whose traversal cost a route, matrix or optimized route request adjusts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum LinearCostFactor {
    /// An encoded polyline and its factor.
    Shape(LinearCostShape),
    /// A `GeoJSON` line feature, with its factor in `properties`.
    Feature(LinearCostFeature),
}

/// A floor level, or an inclusive range of levels.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum LevelOrRange {
    /// One level.
    Level(f64),
    /// The first and last level of a range.
    Range([f64; 2]),
}
