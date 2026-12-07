//! Elevation and time zones.
//!
//! ```no_run
//! use stadiamaps::geospatial::{HeightRequest, TzLookupRequest};
//! use stadiamaps::models::Coordinate;
//! use stadiamaps::{Client, GeospatialApi};
//!
//! # async fn run(client: Client) -> stadiamaps::Result<()> {
//! let seoul = Coordinate::new(37.56, 126.99);
//!
//! let tz = client.tz_lookup_v2(&TzLookupRequest::new(seoul.clone())).await?;
//! assert_eq!(tz.tz_id, "Asia/Seoul");
//!
//! let elevation = client.elevation(&HeightRequest::from_shape(vec![seoul])).await?;
//! println!("{:?} m", elevation.height);
//! # Ok(()) }
//! ```

use std::future::Future;

use crate::client::Client;
use crate::error::{Result, unimplemented};
use crate::models::Coordinate;
pub use crate::models::{HeightRequest, HeightResponse, ShapeFormat, TzResponse, TzResponseV2};
use crate::query::Query;

/// The elevation and time zone endpoints.
///
/// [`Client`] implements all of it. Every method has a default that returns
/// [`Error::Unimplemented`](crate::Error::Unimplemented), so a test double only writes the ones it
/// needs.
pub trait GeospatialApi: Send + Sync {
    /// Gets the elevation at a point or along a line. `POST /elevation/v1`
    fn elevation(
        &self,
        request: &HeightRequest,
    ) -> impl Future<Output = Result<HeightResponse>> + Send {
        unimplemented("elevation", request)
    }

    /// Gets the time zone at a point, with the standard and DST offsets apart.
    /// `GET /tz/lookup/v1`
    ///
    /// Stadia Maps recommends [`tz_lookup_v2`](Self::tz_lookup_v2).
    fn tz_lookup(
        &self,
        request: &TzLookupRequest,
    ) -> impl Future<Output = Result<TzResponse>> + Send {
        unimplemented("tz_lookup", request)
    }

    /// Gets the time zone at a point, with its total UTC offset. `GET /tz/lookup/v2`
    fn tz_lookup_v2(
        &self,
        request: &TzLookupRequest,
    ) -> impl Future<Output = Result<TzResponseV2>> + Send {
        unimplemented("tz_lookup_v2", request)
    }
}

impl GeospatialApi for Client {
    async fn elevation(&self, request: &HeightRequest) -> Result<HeightResponse> {
        self.post("elevation/v1", request).await
    }

    async fn tz_lookup(&self, request: &TzLookupRequest) -> Result<TzResponse> {
        self.get("tz/lookup/v1", &request.query()).await
    }

    async fn tz_lookup_v2(&self, request: &TzLookupRequest) -> Result<TzResponseV2> {
        self.get("tz/lookup/v2", &request.query()).await
    }
}

/// Where, and optionally when, to look up the time zone.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TzLookupRequest {
    /// The point to look up.
    pub point: Coordinate,
    /// The UNIX timestamp, in seconds, to calculate the offsets for. Defaults to now.
    pub timestamp: Option<i64>,
}

impl TzLookupRequest {
    /// Looks up the time zone at a point, as of now.
    pub fn new(point: Coordinate) -> Self {
        Self {
            point,
            timestamp: None,
        }
    }

    /// Calculates the offsets for this UNIX timestamp, in seconds.
    #[must_use]
    pub fn timestamp(mut self, timestamp: i64) -> Self {
        self.timestamp = Some(timestamp);
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::default();
        query
            .set_point("", "lng", &self.point)
            .set("timestamp", self.timestamp);
        query
    }
}

impl HeightRequest {
    /// Asks for the elevation at each of these points.
    pub fn from_shape(shape: Vec<Coordinate>) -> Self {
        Self {
            shape: Some(shape),
            ..Self::default()
        }
    }

    /// Asks for the elevation along an encoded polyline.
    pub fn from_polyline(polyline: impl Into<String>, format: ShapeFormat) -> Self {
        Self {
            encoded_polyline: Some(polyline.into()),
            shape_format: Some(format),
            ..Self::default()
        }
    }
}
