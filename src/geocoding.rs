//! Search, autocomplete, reverse geocoding and place details.
//!
//! ```no_run
//! use stadiamaps::geocoding::{Layer, SearchRequest};
//! use stadiamaps::models::Coordinate;
//! use stadiamaps::{Client, GeocodingApi};
//!
//! # async fn run(client: Client) -> stadiamaps::Result<()> {
//! let request = SearchRequest::new("Springfield")
//!     .layers([Layer::Locality, Layer::County])
//!     .focus(Coordinate::new(39.8, -89.6))
//!     .size(5);
//! for feature in client.search_v2(&request).await?.features {
//!     println!("{}: {:?}", feature.properties.name, feature.coordinate());
//! }
//! # Ok(()) }
//! ```
//!
//! # v1 and v2
//!
//! Both take the same requests. v2 returns a place's hierarchy as a nested
//! [`Context`](crate::models::Context) and calls points of interest [`Layer::Poi`] where v1 says
//! [`Layer::Venue`]. `autocomplete_v2` returns no coordinates: look up the chosen place with
//! [`place_details_v2`](GeocodingApi::place_details_v2). Structured and bulk search are v1 only.

use std::future::Future;

use reqwest::StatusCode;
use serde::{Serialize, Serializer};

use crate::client::Client;
use crate::error::{Error, Result, unimplemented};
pub use crate::models::{
    BulkSearchResponse, FeaturePropertiesV2, GeocodeResponse, GeocodeResponseEnvelopePropertiesV2,
    GeocodingGeoJsonFeature, GeocodingGeoJsonProperties, Layer, PropertiesV2, Source,
};
use crate::models::{Coordinate, GeoJsonPoint};
use crate::query::Query;

/// The geocoding endpoints.
///
/// [`Client`] implements all of it. Every method has a default that returns
/// [`Error::Unimplemented`], so a test double only writes the ones it needs:
///
/// ```
/// use stadiamaps::geocoding::{GeocodeResponse, SearchRequest};
/// use stadiamaps::models::GeocodingObject;
/// use stadiamaps::{GeocodingApi, Result};
///
/// struct NoResults;
///
/// impl GeocodingApi for NoResults {
///     async fn search(&self, _request: &SearchRequest) -> Result<GeocodeResponse> {
///         Ok(GeocodeResponse::new(GeocodingObject::new(), vec![]))
///     }
/// }
/// ```
pub trait GeocodingApi: Send + Sync {
    /// Finds places from partial input, for search as you type. `GET /geocoding/v1/autocomplete`
    fn autocomplete(
        &self,
        request: &SearchRequest,
    ) -> impl Future<Output = Result<GeocodeResponse>> + Send {
        unimplemented("autocomplete", request)
    }

    /// Finds places from partial input, without their coordinates.
    /// `GET /geocoding/v2/autocomplete`
    fn autocomplete_v2(
        &self,
        request: &SearchRequest,
    ) -> impl Future<Output = Result<GeocodeResponseEnvelopePropertiesV2>> + Send {
        unimplemented("autocomplete_v2", request)
    }

    /// Finds places by name or address. `GET /geocoding/v1/search`
    fn search(
        &self,
        request: &SearchRequest,
    ) -> impl Future<Output = Result<GeocodeResponse>> + Send {
        unimplemented("search", request)
    }

    /// Finds places by name or address. `GET /geocoding/v2/search`
    fn search_v2(
        &self,
        request: &SearchRequest,
    ) -> impl Future<Output = Result<GeocodeResponseEnvelopePropertiesV2>> + Send {
        unimplemented("search_v2", request)
    }

    /// Finds places by the parts of their address. `GET /geocoding/v1/search/structured`
    fn search_structured(
        &self,
        request: &StructuredSearchRequest,
    ) -> impl Future<Output = Result<GeocodeResponse>> + Send {
        unimplemented("search_structured", request)
    }

    /// Runs many queries in one request. `POST /geocoding/v1/search/bulk`
    ///
    /// The responses are in the order of the queries. One query can fail while the rest succeed,
    /// so check each response's `status`.
    fn search_bulk(
        &self,
        queries: &[BulkQuery],
    ) -> impl Future<Output = Result<Vec<BulkSearchResponse>>> + Send {
        unimplemented("search_bulk", queries)
    }

    /// Finds what is at or near a point. `GET /geocoding/v1/reverse`
    fn reverse(
        &self,
        request: &ReverseRequest,
    ) -> impl Future<Output = Result<GeocodeResponse>> + Send {
        unimplemented("reverse", request)
    }

    /// Finds what is at or near a point. `GET /geocoding/v2/reverse`
    fn reverse_v2(
        &self,
        request: &ReverseRequest,
    ) -> impl Future<Output = Result<GeocodeResponseEnvelopePropertiesV2>> + Send {
        unimplemented("reverse_v2", request)
    }

    /// Gets places by their GIDs. `GET /geocoding/v1/place`
    fn place_details(
        &self,
        request: &PlaceDetailsRequest,
    ) -> impl Future<Output = Result<GeocodeResponse>> + Send {
        unimplemented("place_details", request)
    }

    /// Gets places by their GIDs. `GET /geocoding/v2/place_details`
    fn place_details_v2(
        &self,
        request: &PlaceDetailsRequest,
    ) -> impl Future<Output = Result<GeocodeResponseEnvelopePropertiesV2>> + Send {
        unimplemented("place_details_v2", request)
    }
}

impl GeocodingApi for Client {
    async fn autocomplete(&self, request: &SearchRequest) -> Result<GeocodeResponse> {
        self.geocode("geocoding/v1/autocomplete", &request.query())
            .await
    }

    async fn autocomplete_v2(
        &self,
        request: &SearchRequest,
    ) -> Result<GeocodeResponseEnvelopePropertiesV2> {
        self.geocode_v2("geocoding/v2/autocomplete", &request.query())
            .await
    }

    async fn search(&self, request: &SearchRequest) -> Result<GeocodeResponse> {
        self.geocode("geocoding/v1/search", &request.query()).await
    }

    async fn search_v2(
        &self,
        request: &SearchRequest,
    ) -> Result<GeocodeResponseEnvelopePropertiesV2> {
        self.geocode_v2("geocoding/v2/search", &request.query())
            .await
    }

    async fn search_structured(
        &self,
        request: &StructuredSearchRequest,
    ) -> Result<GeocodeResponse> {
        self.geocode("geocoding/v1/search/structured", &request.query())
            .await
    }

    async fn search_bulk(&self, queries: &[BulkQuery]) -> Result<Vec<BulkSearchResponse>> {
        self.post("geocoding/v1/search/bulk", queries).await
    }

    async fn reverse(&self, request: &ReverseRequest) -> Result<GeocodeResponse> {
        self.geocode("geocoding/v1/reverse", &request.query()).await
    }

    async fn reverse_v2(
        &self,
        request: &ReverseRequest,
    ) -> Result<GeocodeResponseEnvelopePropertiesV2> {
        self.geocode_v2("geocoding/v2/reverse", &request.query())
            .await
    }

    async fn place_details(&self, request: &PlaceDetailsRequest) -> Result<GeocodeResponse> {
        self.geocode("geocoding/v1/place", &request.query()).await
    }

    async fn place_details_v2(
        &self,
        request: &PlaceDetailsRequest,
    ) -> Result<GeocodeResponseEnvelopePropertiesV2> {
        self.geocode_v2("geocoding/v2/place_details", &request.query())
            .await
    }
}

impl Client {
    async fn geocode(&self, endpoint: &'static str, query: &Query) -> Result<GeocodeResponse> {
        let response: GeocodeResponse = self.get(endpoint, query).await?;
        match &response.geocoding.errors {
            Some(errors) if !errors.is_empty() => Err(listed_error(endpoint, errors.join(", "))),
            _ => Ok(response),
        }
    }

    async fn geocode_v2(
        &self,
        endpoint: &'static str,
        query: &Query,
    ) -> Result<GeocodeResponseEnvelopePropertiesV2> {
        let mut response: GeocodeResponseEnvelopePropertiesV2 = self.get(endpoint, query).await?;
        match response.geocoding.error.take() {
            Some(error) => Err(listed_error(endpoint, error)),
            None => Ok(response),
        }
    }
}

/// The error for a 200 response that says the query failed.
fn listed_error(endpoint: &'static str, message: String) -> Error {
    Error::Api {
        endpoint,
        status: StatusCode::OK.as_u16(),
        message: Some(message),
        retry_after: None,
    }
}

/// What to search for, and where. Used by search and autocomplete, v1 and v2.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct SearchRequest {
    /// The place name or address to search for.
    pub text: String,
    /// Where to search and what to return.
    pub options: SearchOptions,
}

impl SearchRequest {
    /// Searches for a place name or address.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            options: SearchOptions::default(),
        }
    }

    fn query(&self) -> Query {
        let mut query = Query::default();
        query.set("text", self.text.as_str());
        self.options.add_to(&mut query);
        query
    }
}

/// An address in parts, and where to search for it.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct StructuredSearchRequest {
    /// A house number and street together, such as `11 Wall St`. Use either this or
    /// `house_number`, `street` and `unit`.
    pub address: Option<String>,
    /// A house or building number. Needs `street`.
    pub house_number: Option<String>,
    /// A street name.
    pub street: Option<String>,
    /// An apartment, suite or unit number. Needs `house_number` and `street`.
    pub unit: Option<String>,
    /// An area within a locality, such as `Financial District`.
    pub neighbourhood: Option<String>,
    /// A unit within a city, such as `Manhattan`.
    pub borough: Option<String>,
    /// The city, town or village.
    pub locality: Option<String>,
    /// The division between locality and region.
    pub county: Option<String>,
    /// The first division within a country, such as a state or province.
    pub region: Option<String>,
    /// A postal code.
    pub postalcode: Option<String>,
    /// An ISO 3166-1 alpha-2 or alpha-3 country code.
    pub country: Option<String>,
    /// Where to search and what to return.
    pub options: SearchOptions,
}

impl StructuredSearchRequest {
    /// Creates an empty request; set the parts of the address you have.
    ///
    /// ```
    /// let mut request = stadiamaps::geocoding::StructuredSearchRequest::new();
    /// request.address = Some("11 Wall St".into());
    /// request.postalcode = Some("10005".into());
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    fn query(&self) -> Query {
        let mut query = Query::default();
        for (name, value) in [
            ("address", &self.address),
            ("house_number", &self.house_number),
            ("street", &self.street),
            ("unit", &self.unit),
            ("neighbourhood", &self.neighbourhood),
            ("borough", &self.borough),
            ("locality", &self.locality),
            ("county", &self.county),
            ("region", &self.region),
            ("postalcode", &self.postalcode),
            ("country", &self.country),
        ] {
            query.set(name, value.as_deref());
        }
        self.options.add_to(&mut query);
        query
    }
}

/// Where to search and what to return.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct SearchOptions {
    /// Ranks places near this point higher, without excluding others.
    pub focus: Option<Coordinate>,
    /// Only returns places inside this area.
    pub boundary: Option<Boundary>,
    /// Filters and limits that reverse geocoding has too.
    pub results: ResultOptions,
}

impl SearchOptions {
    fn add_to(&self, query: &mut Query) {
        if let Some(focus) = &self.focus {
            query.set_point("focus.point.", "lon", focus);
        }
        match &self.boundary {
            Some(Boundary::Rect { min, max }) => {
                query.set_point("boundary.rect.min_", "lon", min).set_point(
                    "boundary.rect.max_",
                    "lon",
                    max,
                );
            }
            Some(Boundary::Circle { center, radius_km }) => {
                query
                    .set_point("boundary.circle.", "lon", center)
                    .set("boundary.circle.radius", *radius_km);
            }
            None => {}
        }
        self.results.add_to(query);
    }
}

/// An area to search in.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Boundary {
    /// A bounding box.
    Rect {
        /// The southwest corner.
        min: Coordinate,
        /// The northeast corner.
        max: Coordinate,
    },
    /// A circle.
    Circle {
        /// The centre.
        center: Coordinate,
        /// The radius in kilometres. v2 needs a whole number from 1 to 5000.
        radius_km: f64,
    },
}

/// Which places to return, how many, and in which language.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ResultOptions {
    /// Only returns places in these layers.
    pub layers: Vec<Layer>,
    /// Only returns places from these data sources.
    pub sources: Vec<Source>,
    /// Only returns places in these countries: ISO 3166-1 alpha-2 or alpha-3 codes.
    pub countries: Vec<String>,
    /// Only returns places inside the area with this GID.
    pub within_gid: Option<String>,
    /// The most results to return.
    pub size: Option<u32>,
    /// The preferred language of the results, as a BCP 47 tag.
    pub lang: Option<String>,
}

impl ResultOptions {
    fn add_to(&self, query: &mut Query) {
        let layers: Vec<_> = self.layers.iter().map(Layer::as_str).collect();
        let sources: Vec<_> = self.sources.iter().map(Source::as_str).collect();
        query
            .set("layers", layers)
            .set("sources", sources)
            .set("boundary.country", self.countries.as_slice())
            .set("boundary.gid", self.within_gid.as_deref())
            .set("size", self.size)
            .set("lang", self.lang.as_deref());
    }
}

/// A point to find places at.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ReverseRequest {
    /// The point.
    pub point: Coordinate,
    /// How far to look, in kilometres. v2 needs a whole number from 1 to 25.
    pub radius_km: Option<f64>,
    /// Which places to return, how many, and in which language.
    pub results: ResultOptions,
}

impl ReverseRequest {
    /// Finds places at or near a point.
    pub fn new(point: Coordinate) -> Self {
        Self {
            point,
            radius_km: None,
            results: ResultOptions::default(),
        }
    }

    /// Sets how far to look, in kilometres.
    #[must_use]
    pub fn radius_km(mut self, radius_km: f64) -> Self {
        self.radius_km = Some(radius_km);
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::default();
        query
            .set_point("point.", "lon", &self.point)
            .set("boundary.circle.radius", self.radius_km);
        self.results.add_to(&mut query);
        query
    }
}

macro_rules! result_setters {
    ($request:ty, $($results:ident).+) => {
        impl $request {
            /// Only returns places in these layers.
            #[must_use]
            pub fn layers(mut self, layers: impl IntoIterator<Item = Layer>) -> Self {
                self.$($results).+.layers = layers.into_iter().collect();
                self
            }

            /// Only returns places from these data sources.
            #[must_use]
            pub fn sources(mut self, sources: impl IntoIterator<Item = Source>) -> Self {
                self.$($results).+.sources = sources.into_iter().collect();
                self
            }

            /// Only returns places in these countries: ISO 3166-1 alpha-2 or alpha-3 codes.
            #[must_use]
            pub fn countries<C: Into<String>>(
                mut self,
                countries: impl IntoIterator<Item = C>,
            ) -> Self {
                self.$($results).+.countries = countries.into_iter().map(Into::into).collect();
                self
            }

            /// Only returns places inside the area with this GID.
            #[must_use]
            pub fn within_gid(mut self, gid: impl Into<String>) -> Self {
                self.$($results).+.within_gid = Some(gid.into());
                self
            }

            /// Sets the most results to return.
            #[must_use]
            pub fn size(mut self, size: u32) -> Self {
                self.$($results).+.size = Some(size);
                self
            }

            /// Sets the preferred language of the results, as a BCP 47 tag.
            #[must_use]
            pub fn lang(mut self, lang: impl Into<String>) -> Self {
                self.$($results).+.lang = Some(lang.into());
                self
            }
        }
    };
}

macro_rules! search_setters {
    ($request:ty) => {
        impl $request {
            /// Ranks places near this point higher, without excluding others.
            #[must_use]
            pub fn focus(mut self, point: Coordinate) -> Self {
                self.options.focus = Some(point);
                self
            }

            /// Only returns places inside this area.
            #[must_use]
            pub fn boundary(mut self, boundary: Boundary) -> Self {
                self.options.boundary = Some(boundary);
                self
            }
        }

        result_setters!($request, options.results);
    };
}

search_setters!(SearchRequest);
search_setters!(StructuredSearchRequest);
result_setters!(ReverseRequest, results);

/// The places to get details for.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PlaceDetailsRequest {
    /// The GIDs of the places, from earlier results.
    pub ids: Vec<String>,
    /// The preferred language of the results, as a BCP 47 tag.
    pub lang: Option<String>,
}

impl PlaceDetailsRequest {
    /// Gets the places with these GIDs.
    pub fn new<I: Into<String>>(ids: impl IntoIterator<Item = I>) -> Self {
        Self {
            ids: ids.into_iter().map(Into::into).collect(),
            lang: None,
        }
    }

    /// Sets the preferred language of the results, as a BCP 47 tag.
    #[must_use]
    pub fn lang(mut self, lang: impl Into<String>) -> Self {
        self.lang = Some(lang.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::default();
        query
            .set("ids", self.ids.as_slice())
            .set("lang", self.lang.as_deref());
        query
    }
}

/// One query of a [bulk search](GeocodingApi::search_bulk).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[expect(
    clippy::large_enum_variant,
    reason = "a full request of 5000 queries is about 2 MB, not worth a box in the public API"
)]
pub enum BulkQuery {
    /// As [`GeocodingApi::search`].
    Search(SearchRequest),
    /// As [`GeocodingApi::search_structured`].
    Structured(StructuredSearchRequest),
    /// As [`GeocodingApi::reverse`].
    Reverse(ReverseRequest),
}

impl Serialize for BulkQuery {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Entry {
            endpoint: &'static str,
            query: Query,
        }

        let (endpoint, query) = match self {
            Self::Search(request) => ("/v1/search", request.query()),
            Self::Structured(request) => ("/v1/search/structured", request.query()),
            Self::Reverse(request) => ("/v1/reverse", request.query()),
        };
        Entry { endpoint, query }.serialize(serializer)
    }
}

impl From<SearchRequest> for BulkQuery {
    fn from(request: SearchRequest) -> Self {
        Self::Search(request)
    }
}

impl From<StructuredSearchRequest> for BulkQuery {
    fn from(request: StructuredSearchRequest) -> Self {
        Self::Structured(request)
    }
}

impl From<ReverseRequest> for BulkQuery {
    fn from(request: ReverseRequest) -> Self {
        Self::Reverse(request)
    }
}

impl GeoJsonPoint {
    /// The point's position, or `None` if it has fewer than two coordinates.
    pub fn coordinate(&self) -> Option<Coordinate> {
        match self.coordinates[..] {
            [lon, lat, ..] => Some(Coordinate::new(lat, lon)),
            _ => None,
        }
    }
}

impl GeocodingGeoJsonFeature {
    /// Where the place is.
    pub fn coordinate(&self) -> Option<Coordinate> {
        self.geometry.coordinate()
    }
}

impl FeaturePropertiesV2 {
    /// Where the place is. Autocomplete results don't say.
    pub fn coordinate(&self) -> Option<Coordinate> {
        let [lon, lat] = self.geometry.as_ref()?.coordinates;
        Some(Coordinate::new(lat, lon))
    }
}
