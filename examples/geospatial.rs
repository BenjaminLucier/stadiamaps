//! Looks up the time zone and elevation of a point.
//!
//! ```sh
//! STADIA_MAPS_API_KEY=... cargo run --example geospatial
//! ```

use stadiamaps::geospatial::{HeightRequest, TzLookupRequest};
use stadiamaps::models::Coordinate;
use stadiamaps::{Client, GeospatialApi};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(std::env::var("STADIA_MAPS_API_KEY")?)?;
    let seoul = Coordinate::new(37.5665, 126.9780);

    let zone = client
        .tz_lookup_v2(&TzLookupRequest::new(seoul.clone()))
        .await?;
    println!("{}: {}", zone.tz_id, zone.local_rfc_3339_timestamp);

    let elevation = client
        .elevation(&HeightRequest::from_shape(vec![seoul]))
        .await?;
    println!("{:?} m", elevation.height.unwrap_or_default());
    Ok(())
}
