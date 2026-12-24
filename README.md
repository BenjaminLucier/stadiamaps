Unofficial Rust client for Stadia Maps. Not affiliated with Stadia Maps; happy to transfer ownership on request.

# stadiamaps

[![crates.io](https://img.shields.io/crates/v/stadiamaps.svg)](https://crates.io/crates/stadiamaps)
[![docs.rs](https://img.shields.io/docsrs/stadiamaps)](https://docs.rs/stadiamaps)
[![CI](https://github.com/BenjaminLucier/stadiamaps/actions/workflows/ci.yml/badge.svg)](https://github.com/BenjaminLucier/stadiamaps/actions/workflows/ci.yml)

- All 20 operations of the [Stadia Maps API](https://docs.stadiamaps.com): geocoding (v1 and v2),
  routing, elevation and time zones.
- Request and response types are generated from Stadia's OpenAPI spec. Enum values added to the API
  later parse as `Unknown` instead of failing. `stadiamaps::SPEC_VERSION` is the spec a release was
  built from, and each release's changelog names it.
- The API key is sent in a header and never appears in URLs, errors or `Debug` output.
- Each API is a trait, so your code can be tested without a server.

Map tiles, styles and static map images are not covered.

```toml
[dependencies]
stadiamaps = "0.2"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Geocoding

```rust no_run
use stadiamaps::geocoding::{Layer, SearchRequest};
use stadiamaps::{Client, GeocodingApi};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(std::env::var("STADIA_MAPS_API_KEY")?)?;

    let request = SearchRequest::new("Tallinn").layers([Layer::Locality]).size(5);
    for feature in client.search_v2(&request).await?.features {
        println!("{}: {:?}", feature.properties.name, feature.coordinate());
    }
    Ok(())
}
```

## Routing

```rust no_run
use stadiamaps::routing::{CostingModel, RouteRequest, RoutingWaypoint};
use stadiamaps::{Client, RoutingApi};

async fn walk(client: &Client) -> stadiamaps::Result<()> {
    let request = RouteRequest::new(
        vec![
            RoutingWaypoint::new(59.4370, 24.7536),
            RoutingWaypoint::new(59.4401, 24.7372),
        ],
        CostingModel::Pedestrian,
    );
    let trip = client.route(&request).await?.trip;
    println!("{} km in {} s", trip.summary.length, trip.summary.time);
    Ok(())
}
```

## Elevation and time zones

```rust no_run
use stadiamaps::geospatial::{HeightRequest, TzLookupRequest};
use stadiamaps::models::Coordinate;
use stadiamaps::{Client, GeospatialApi};

async fn look_up(client: &Client) -> stadiamaps::Result<()> {
    let seoul = Coordinate::new(37.5665, 126.9780);
    let zone = client.tz_lookup_v2(&TzLookupRequest::new(seoul.clone())).await?;
    let elevation = client.elevation(&HeightRequest::from_shape(vec![seoul])).await?;
    println!("{}, {:?} m", zone.tz_id, elevation.height);
    Ok(())
}
```

There is a runnable program for each of these in [`examples/`](https://github.com/BenjaminLucier/stadiamaps/tree/main/examples).

## What has been tested

Every operation is tested against a mock server. These have also been run against the real API:
search, autocomplete and place details (v1 and v2), routes (both formats), and time zones (v1 and
v2).

These haven't yet, because they need a higher Stadia Maps plan: reverse geocoding (v1 and v2),
structured and bulk search, elevation, optimized routes (both formats), matrix, isochrone, nearest
roads, map matching (both formats) and trace attributes. If a response fails to parse, please open
an issue.

## EU endpoint

To have requests processed in the EU:

```rust
use stadiamaps::{Client, EU_BASE_URL};

fn main() -> stadiamaps::Result<()> {
    let client = Client::builder("your-api-key").base_url(EU_BASE_URL).build()?;
    Ok(())
}
```

## Testing your code

Take `impl GeocodingApi` (or `RoutingApi`, `GeospatialApi`) instead of `Client`, and pass a fake in
tests. A fake only implements the methods it needs; the others return `Error::Unimplemented`.

```rust
use stadiamaps::geocoding::{GeocodeResponse, SearchRequest};
use stadiamaps::models::GeocodingObject;
use stadiamaps::{GeocodingApi, Result};

struct NoResults;

impl GeocodingApi for NoResults {
    async fn search(&self, _request: &SearchRequest) -> Result<GeocodeResponse> {
        Ok(GeocodeResponse::new(GeocodingObject::new(), vec![]))
    }
}
```

## Features

| Feature | Default | |
|---|---|---|
| `rustls-tls` | yes | TLS with rustls |
| `native-tls` | no | TLS with the platform's library |
| `geo` | no | Conversions to and from [`geo-types`](https://crates.io/crates/geo-types) |

The minimum supported Rust version is 1.88. Raising it is a minor release.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without
any additional terms or conditions.
