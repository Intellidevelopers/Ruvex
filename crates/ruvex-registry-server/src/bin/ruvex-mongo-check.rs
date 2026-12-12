//! Verify MongoDB connectivity and provision the indexes needed by the migration.
use ruvex_registry_server::mongo;

use anyhow::{Context, Result};
use clap::Parser;

#[derive(Parser)]
struct Options {
    /// Verify connectivity without creating indexes or modifying data.
    #[arg(long)]
    ping_only: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let options = Options::parse();
    let uri = std::env::var("MONGODB_URI").context("MONGODB_URI must be set")?;
    let database = std::env::var("MONGODB_DATABASE").unwrap_or_else(|_| "ruvex".into());
    let store = mongo::MongoStore::connect(&uri, &database).await?;
    if options.ping_only {
        println!("MongoDB ping succeeded.");
        return Ok(());
    }
    store.ensure_indexes().await?;
    println!("MongoDB connection and registry indexes are ready for database {database}.");
    Ok(())
}
