//! Axum API + Event Sourcing + Two-Phase AI Harness (Stage S3).

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    println!(
        "pax-server bootstrap (contracts v{}) — implement Stage S3 server here.",
        pax_contracts::CONTRACT_VERSION
    );
    Ok(())
}
