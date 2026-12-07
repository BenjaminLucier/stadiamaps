//! Unofficial async Rust client for the [Stadia Maps](https://stadiamaps.com) API.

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

pub use client::{Client, ClientBuilder, DEFAULT_BASE_URL, EU_BASE_URL};
pub use error::{Error, Result};
pub use geocoding::GeocodingApi;
pub use geospatial::GeospatialApi;
pub use routing::RoutingApi;

/// The `reqwest` version this crate is built on, for matching on [`Error::Http`].
pub use reqwest;
/// The `secrecy` version used for the API key.
pub use secrecy;
