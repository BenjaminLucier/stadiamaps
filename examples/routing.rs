//! Prints walking directions, and how far you can walk in 15 minutes.
//!
//! ```sh
//! STADIA_MAPS_API_KEY=... cargo run --example routing
//! ```

use stadiamaps::models::Coordinate;
use stadiamaps::routing::{Contour, CostingModel, IsochroneRequest, RouteRequest};
use stadiamaps::{Client, RoutingApi};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(std::env::var("STADIA_MAPS_API_KEY")?)?;
    let start = Coordinate::new(59.4370, 24.7536);
    let end = Coordinate::new(59.4401, 24.7372);

    let request = RouteRequest::new(
        vec![start.clone().into(), end.into()],
        CostingModel::Pedestrian,
    );
    let trip = client.route(&request).await?.trip;
    println!("{} km in {} s", trip.summary.length, trip.summary.time);
    for maneuver in trip
        .legs
        .iter()
        .filter_map(|leg| leg.maneuvers.as_ref())
        .flatten()
    {
        println!("- {}", maneuver.instruction);
    }

    let mut request = IsochroneRequest::new(
        vec![start],
        CostingModel::Pedestrian,
        vec![Contour::minutes(15.0)],
    );
    request.polygons = Some(true);
    let area = client.isochrone(&request).await?;
    println!("{}", serde_json::to_string(&area)?);
    Ok(())
}
