use mongodb::{Client, Database, bson::doc, options::ClientOptions};
use std::time::Duration;

pub async fn create_mongo_pool(
    uri: &str,
    db_name: &str,
    max_pool_size: u32,
) -> Result<(Client, Database), String> {
    let mut options = ClientOptions::parse(uri)
        .await
        .map_err(|e| format!("Invalid MongoDB URI: {e}"))?;

    options.app_name = Some("nannai".to_string());
    options.max_pool_size = Some(max_pool_size);
    options.min_pool_size = Some(1);
    options.connect_timeout = Some(Duration::from_secs(5));

    let client = Client::with_options(options)
        .map_err(|e| format!("Failed to build MongoDB client: {e}"))?;

    client
        .database("admin")
        .run_command(doc! { "ping": 1 })
        .await
        .map_err(|e| format!("Failed to ping MongoDB: {e}"))?;

    let db = client.database(db_name);
    Ok((client, db))
}
