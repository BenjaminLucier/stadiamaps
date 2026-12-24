//! Directions, matrices, isochrones and map matching, powered by Valhalla.
//!
//! ```no_run
//! use stadiamaps::routing::{CostingModel, RouteRequest, RoutingWaypoint};
//! use stadiamaps::{Client, RoutingApi};
//!
//! # async fn run(client: Client) -> stadiamaps::Result<()> {
//! let request = RouteRequest::new(
//!     vec![
//!         RoutingWaypoint::new(40.042072, -76.306572),
//!         RoutingWaypoint::new(39.992115, -76.781559),
//!     ],
//!     CostingModel::Auto,
//! );
//! let trip = client.route(&request).await?.trip;
//! println!("{} km in {} s", trip.summary.length, trip.summary.time);
//! for leg in &trip.legs {
//!     println!("{} points", leg.coordinates()?.len());
//! }
//! # Ok(()) }
//! ```
//!
//! # Response formats
//!
//! [`route`](RoutingApi::route), [`optimized_route`](RoutingApi::optimized_route) and
//! [`map_match`](RoutingApi::map_match) return Valhalla's compact format. Their `_osrm` versions
//! return the OSRM format, which has banner and voice instructions for turn-by-turn navigation.

use std::future::Future;

use serde::Serialize;

use crate::client::Client;
use crate::error::{Result, unimplemented};
pub use crate::models::{
    Contour, CostingModel, CostingOptions, DistanceUnit, IsochroneRequest, IsochroneResponse,
    LocateObject, MapMatchRequest, MapMatchRouteResponse, MatrixRequest, MatrixResponse,
    MatrixWaypoint, NearestRoadsRequest, OptimizedRouteRequest, OsrmMapMatchResponse,
    OsrmRouteResponse, RouteLeg, RouteManeuver, RouteRequest, RouteResponse, RouteTrip,
    RoutingWaypoint, TimeConstraintV1, TraceAttributesRequest, TraceAttributesResponse,
};
use crate::models::{Coordinate, MapMatchWaypoint, TimeConstraintV1Type};
use crate::polyline;

/// The routing endpoints.
///
/// [`Client`] implements all of it. Every method has a default that returns
/// [`Error::Unimplemented`](crate::Error::Unimplemented), so a test double only writes the ones it
/// needs.
pub trait RoutingApi: Send + Sync {
    /// Gets directions between two or more locations. `POST /route/v1`
    fn route(&self, request: &RouteRequest) -> impl Future<Output = Result<RouteResponse>> + Send {
        unimplemented("route", request)
    }

    /// Gets directions between two or more locations, in the OSRM format. `POST /route/v1`
    fn route_osrm(
        &self,
        request: &RouteRequest,
    ) -> impl Future<Output = Result<OsrmRouteResponse>> + Send {
        unimplemented("route_osrm", request)
    }

    /// Gets directions from the first location to the last, visiting the others in the best order.
    /// `POST /optimized_route/v1`
    fn optimized_route(
        &self,
        request: &OptimizedRouteRequest,
    ) -> impl Future<Output = Result<RouteResponse>> + Send {
        unimplemented("optimized_route", request)
    }

    /// As [`optimized_route`](Self::optimized_route), in the OSRM format.
    /// `POST /optimized_route/v1`
    fn optimized_route_osrm(
        &self,
        request: &OptimizedRouteRequest,
    ) -> impl Future<Output = Result<OsrmRouteResponse>> + Send {
        unimplemented("optimized_route_osrm", request)
    }

    /// Finds the roads and intersections nearest to each location. `POST /nearest_roads/v1`
    fn nearest_roads(
        &self,
        request: &NearestRoadsRequest,
    ) -> impl Future<Output = Result<Vec<LocateObject>>> + Send {
        unimplemented("nearest_roads", request)
    }

    /// Gets the time and distance from every source to every target. `POST /matrix/v1`
    fn time_distance_matrix(
        &self,
        request: &MatrixRequest,
    ) -> impl Future<Output = Result<MatrixResponse>> + Send {
        unimplemented("time_distance_matrix", request)
    }

    /// Gets the areas that can be reached within a time or distance. `POST /isochrone/v1`
    fn isochrone(
        &self,
        request: &IsochroneRequest,
    ) -> impl Future<Output = Result<IsochroneResponse>> + Send {
        unimplemented("isochrone", request)
    }

    /// Matches a recorded track to roads, and gets directions along it. `POST /map_match/v1`
    fn map_match(
        &self,
        request: &MapMatchRequest,
    ) -> impl Future<Output = Result<MapMatchRouteResponse>> + Send {
        unimplemented("map_match", request)
    }

    /// As [`map_match`](Self::map_match), in the OSRM format. `POST /map_match/v1`
    ///
    /// The response has one tracepoint per input point, `None` where the point matched no road,
    /// and one matching per route found along the track.
    ///
    /// ```no_run
    /// use stadiamaps::routing::{CostingModel, MapMatchRequest};
    /// use stadiamaps::{Client, RoutingApi};
    ///
    /// # async fn run(client: Client, track: &str) -> stadiamaps::Result<()> {
    /// let request = MapMatchRequest::from_polyline(track, CostingModel::Pedestrian);
    /// let matched = client.map_match_osrm(&request).await?;
    /// for matching in &matched.matchings {
    ///     println!("{} m in {} s", matching.distance, matching.duration);
    /// }
    /// for (index, tracepoint) in matched.tracepoints.iter().enumerate() {
    ///     match tracepoint {
    ///         Some(point) => println!("{index}: moved {} m", point.distance),
    ///         None => println!("{index}: no match"),
    ///     }
    /// }
    /// # Ok(()) }
    /// ```
    fn map_match_osrm(
        &self,
        request: &MapMatchRequest,
    ) -> impl Future<Output = Result<OsrmMapMatchResponse>> + Send {
        unimplemented("map_match_osrm", request)
    }

    /// Gets the attributes of the roads along a track. `POST /trace_attributes/v1`
    fn trace_attributes(
        &self,
        request: &TraceAttributesRequest,
    ) -> impl Future<Output = Result<TraceAttributesResponse>> + Send {
        unimplemented("trace_attributes", request)
    }
}

impl RoutingApi for Client {
    async fn route(&self, request: &RouteRequest) -> Result<RouteResponse> {
        self.post("route/v1", request).await
    }

    async fn route_osrm(&self, request: &RouteRequest) -> Result<OsrmRouteResponse> {
        self.post("route/v1", &Osrm::new(request)).await
    }

    async fn optimized_route(&self, request: &OptimizedRouteRequest) -> Result<RouteResponse> {
        self.post("optimized_route/v1", request).await
    }

    async fn optimized_route_osrm(
        &self,
        request: &OptimizedRouteRequest,
    ) -> Result<OsrmRouteResponse> {
        self.post("optimized_route/v1", &Osrm::new(request)).await
    }

    async fn nearest_roads(&self, request: &NearestRoadsRequest) -> Result<Vec<LocateObject>> {
        self.post("nearest_roads/v1", request).await
    }

    async fn time_distance_matrix(&self, request: &MatrixRequest) -> Result<MatrixResponse> {
        self.post("matrix/v1", request).await
    }

    async fn isochrone(&self, request: &IsochroneRequest) -> Result<IsochroneResponse> {
        self.post("isochrone/v1", request).await
    }

    async fn map_match(&self, request: &MapMatchRequest) -> Result<MapMatchRouteResponse> {
        self.post("map_match/v1", request).await
    }

    async fn map_match_osrm(&self, request: &MapMatchRequest) -> Result<OsrmMapMatchResponse> {
        self.post("map_match/v1", &Osrm::new(request)).await
    }

    async fn trace_attributes(
        &self,
        request: &TraceAttributesRequest,
    ) -> Result<TraceAttributesResponse> {
        self.post("trace_attributes/v1", request).await
    }
}

/// A request that asks for the OSRM format.
#[derive(Serialize)]
struct Osrm<'a, T> {
    #[serde(flatten)]
    request: &'a T,
    format: &'static str,
}

impl<'a, T> Osrm<'a, T> {
    fn new(request: &'a T) -> Self {
        Self {
            request,
            format: "osrm",
        }
    }
}

impl From<Coordinate> for RoutingWaypoint {
    fn from(point: Coordinate) -> Self {
        Self::new(point.lat, point.lon)
    }
}

impl From<Coordinate> for MatrixWaypoint {
    fn from(point: Coordinate) -> Self {
        Self::new(point.lat, point.lon)
    }
}

impl From<Coordinate> for MapMatchWaypoint {
    fn from(point: Coordinate) -> Self {
        Self::new(point.lat, point.lon)
    }
}

impl TimeConstraintV1 {
    /// Departs now.
    pub fn depart_now() -> Self {
        Self::new(TimeConstraintV1Type::DepartNow)
    }

    /// Departs at a local time, as `YYYY-MM-DDTHH:MM`.
    pub fn depart_at(local_time: impl Into<String>) -> Self {
        Self {
            r#type: TimeConstraintV1Type::DepartAt,
            value: Some(local_time.into()),
        }
    }

    /// Arrives by a local time, as `YYYY-MM-DDTHH:MM`.
    pub fn arrive_at(local_time: impl Into<String>) -> Self {
        Self {
            r#type: TimeConstraintV1Type::ArriveAt,
            value: Some(local_time.into()),
        }
    }
}

impl Contour {
    /// The area within this many minutes.
    pub fn minutes(minutes: f64) -> Self {
        Self {
            time: Some(minutes),
            ..Self::default()
        }
    }

    /// The area within this many kilometres.
    pub fn kilometers(kilometers: f64) -> Self {
        Self {
            distance: Some(kilometers),
            ..Self::default()
        }
    }
}

macro_rules! trace_constructors {
    ($request:ty) => {
        impl $request {
            /// Traces these points.
            pub fn from_shape(shape: Vec<MapMatchWaypoint>, costing: CostingModel) -> Self {
                let mut request = Self::new(costing);
                request.shape = Some(shape);
                request
            }

            /// Traces a polyline encoded with 6 digits of precision.
            pub fn from_polyline(polyline: impl Into<String>, costing: CostingModel) -> Self {
                let mut request = Self::new(costing);
                request.encoded_polyline = Some(polyline.into());
                request
            }
        }
    };
}

trace_constructors!(MapMatchRequest);
trace_constructors!(TraceAttributesRequest);

impl RouteLeg {
    /// Decodes [`shape`](Self::shape).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`](crate::Error::InvalidInput) if it isn't a polyline.
    pub fn coordinates(&self) -> Result<Vec<Coordinate>> {
        polyline::decode(&self.shape, polyline::ROUTING_PRECISION)
    }
}
