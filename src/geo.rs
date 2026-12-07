//! Conversions to and from [`geo_types`]. Needs the `geo` feature.
//!
//! `geo_types` puts longitude first (`x`), and [`Coordinate::new`] takes latitude first. Converting
//! keeps them straight:
//!
//! ```
//! use stadiamaps::models::Coordinate;
//!
//! let seoul = geo_types::Point::new(126.9780, 37.5665);
//! assert_eq!(Coordinate::from(seoul), Coordinate::new(37.5665, 126.9780));
//! ```

use serde::Deserialize;
use serde_json::Value;

use crate::error::{Error, Result};
use crate::models::{Coordinate, IsochroneFeature, RouteLeg};

impl From<geo_types::Coord> for Coordinate {
    fn from(coord: geo_types::Coord) -> Self {
        Self::new(coord.y, coord.x)
    }
}

impl From<geo_types::Point> for Coordinate {
    fn from(point: geo_types::Point) -> Self {
        point.0.into()
    }
}

impl From<Coordinate> for geo_types::Coord {
    fn from(point: Coordinate) -> Self {
        Self {
            x: point.lon,
            y: point.lat,
        }
    }
}

impl From<Coordinate> for geo_types::Point {
    fn from(point: Coordinate) -> Self {
        Self(point.into())
    }
}

impl RouteLeg {
    /// Decodes [`shape`](Self::shape) into a line.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] if it isn't a polyline.
    pub fn line_string(&self) -> Result<geo_types::LineString> {
        Ok(self.coordinates()?.into_iter().collect())
    }
}

impl IsochroneFeature {
    /// Converts [`geometry`](Self::geometry): a `Polygon` or a `LineString` for a contour, depending
    /// on [`polygons`](crate::models::IsochroneRequest::polygons), and a `Point` or a `MultiPoint`
    /// for the locations that `show_locations` adds.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] if there is no geometry, or it's not one of these types.
    pub fn to_geometry(&self) -> Result<geo_types::Geometry> {
        let geometry = self
            .geometry
            .clone()
            .ok_or_else(|| Error::InvalidInput("the feature has no geometry".to_owned()))?;
        GeoJson::deserialize(Value::Object(geometry.into_iter().collect()))
            .map(Into::into)
            .map_err(|err| Error::InvalidInput(format!("unsupported geometry: {err}")))
    }
}

type Position = (f64, f64);

#[derive(Deserialize)]
#[serde(tag = "type", content = "coordinates")]
enum GeoJson {
    Point(Position),
    MultiPoint(Vec<Position>),
    LineString(Vec<Position>),
    Polygon(Vec<Vec<Position>>),
}

impl From<GeoJson> for geo_types::Geometry {
    fn from(geometry: GeoJson) -> Self {
        match geometry {
            GeoJson::Point(point) => Self::Point(point.into()),
            GeoJson::MultiPoint(points) => Self::MultiPoint(points.into()),
            GeoJson::LineString(line) => Self::LineString(line.into()),
            GeoJson::Polygon(rings) => {
                let mut rings = rings.into_iter().map(geo_types::LineString::from);
                let exterior = rings
                    .next()
                    .unwrap_or_else(|| geo_types::LineString(vec![]));
                Self::Polygon(geo_types::Polygon::new(exterior, rings.collect()))
            }
        }
    }
}
