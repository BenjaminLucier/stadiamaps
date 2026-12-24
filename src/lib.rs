//! Unofficial async Rust client for the [Stadia Maps](https://stadiamaps.com) API.
//!
//! ```no_run
//! use stadiamaps::geocoding::{Layer, SearchRequest};
//! use stadiamaps::{Client, GeocodingApi};
//!
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! let client = Client::new(std::env::var("STADIA_MAPS_API_KEY")?)?;
//!
//! let request = SearchRequest::new("Tallinn").layers([Layer::Locality]).size(5);
//! for feature in client.search_v2(&request).await?.features {
//!     println!("{}: {:?}", feature.properties.name, feature.coordinate());
//! }
//! # Ok(()) }
//! ```
//!
//! [`Client`] has one method per operation, grouped into three traits:
//!
//! - [`GeocodingApi`]: search, autocomplete, reverse geocoding and place details ([`geocoding`]).
//! - [`RoutingApi`]: directions, matrices, isochrones and map matching ([`routing`]).
//! - [`GeospatialApi`]: elevation and time zones ([`geospatial`]).
//!
//! Depend on the traits rather than on [`Client`] to pass a fake in tests;
//! [`GeocodingApi`] shows how.
//!
//! The types in [`models`] are generated from Stadia's `OpenAPI` spec. They are `non_exhaustive`:
//! create them with `new`, then set the optional fields. [`SPEC_VERSION`] is the version of the
//! spec this release was built from; each release's changelog names it too.
//!
//! # Features
//!
//! - `rustls-tls` (default): TLS with rustls.
//! - `native-tls`: TLS with the platform's library.
//! - `geo`: conversions to and from `geo-types`.

#![cfg_attr(docsrs, feature(doc_cfg))]

mod client;
mod error;
#[cfg(feature = "geo")]
#[cfg_attr(docsrs, doc(cfg(feature = "geo")))]
pub mod geo;
pub mod geocoding;
pub mod geospatial;
#[allow(
    missing_docs,
    unused_imports,
    rustdoc::bare_urls,
    rustdoc::broken_intra_doc_links,
    clippy::pedantic,
    clippy::new_without_default,
    clippy::too_many_arguments,
    reason = "generated from the spec, which doesn't describe every field"
)]
pub mod models;
pub mod polyline;
mod query;
pub mod routing;
mod string_enum;
mod unions;

pub use client::{Client, ClientBuilder, DEFAULT_BASE_URL, EU_BASE_URL};
pub use error::{Error, Result};
pub use geocoding::GeocodingApi;
pub use geospatial::GeospatialApi;
pub use models::SPEC_VERSION;
pub use routing::RoutingApi;

/// The `reqwest` version this crate is built on, for matching on [`Error::Http`].
pub use reqwest;
/// The `secrecy` version used for the API key.
pub use secrecy;

/// Compiles the code in the README.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
