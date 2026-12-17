# Changelog

All notable changes to this crate are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/BenjaminLucier/stadiamaps/compare/v0.1.0...v0.2.0) - 2026-12-17

### Added

- [**breaking**] update to Stadia Maps spec 12.0.0 ([#8](https://github.com/BenjaminLucier/stadiamaps/pull/8))
- expose the spec version a release was built from ([#6](https://github.com/BenjaminLucier/stadiamaps/pull/6))

### Other

- *(deps)* update yanked serde to 1.0.230 ([#4](https://github.com/BenjaminLucier/stadiamaps/pull/4))

## [0.1.0](https://github.com/BenjaminLucier/stadiamaps/releases/tag/v0.1.0) - 2026-12-07

### Added

- `Client`, with the API key in a header, a configurable base URL and the EU endpoint.
- The geocoding (v1 and v2), routing and geospatial APIs of the Stadia Maps spec 11.1.0, each as a
  trait that fakes can implement.
- Polyline encoding and decoding.
- `geo-types` conversions behind the `geo` feature.
