use diesel_async::AsyncPgConnection;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use diesel_async::pooled_connection::deadpool::{Object, Pool};

pub type PgPool = Pool<AsyncPgConnection>;
pub type PgPooledConn = Object<AsyncPgConnection>;

pub async fn create_pg_pool(database_url: &str, max_size: usize) -> Result<PgPool, String> {
    let config = AsyncDieselConnectionManager::<AsyncPgConnection>::new(database_url);

    let pool = Pool::builder(config)
        .max_size(max_size)
        .build()
        .map_err(|e| format!("Failed to build Postgres pool: {e}"))?;

    let _conn = pool
        .get()
        .await
        .map_err(|e| format!("Failed to connect to Postgres: {e}"))?;

    Ok(pool)
}
