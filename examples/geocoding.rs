//! Searches for a place.
//!
//! ```sh
//! STADIA_MAPS_API_KEY=... cargo run --example geocoding -- "Põhjala Factory"
//! ```

use stadiamaps::geocoding::SearchRequest;
use stadiamaps::{Client, GeocodingApi};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(std::env::var("STADIA_MAPS_API_KEY")?)?;
    let text = std::env::args().nth(1).unwrap_or("Tallinn".to_owned());

    let found = client.search_v2(&SearchRequest::new(text).size(5)).await?;
    for feature in found.features {
        let place = &feature.properties;
        let area = place.coarse_location.as_deref().unwrap_or_default();
        println!("{} ({:?}), {area}", place.name, place.layer);
        if let Some(point) = feature.coordinate() {
            println!("  {}, {}", point.lat, point.lon);
        }
    }
    Ok(())
}
