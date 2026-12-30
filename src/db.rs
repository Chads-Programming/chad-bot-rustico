use sqlx::{Pool, Postgres, postgres::PgPoolOptions};

pub type ConnectionPool = Pool<Postgres>;

pub async fn get_pool(connection_uri: &str) -> Result<ConnectionPool, sqlx::Error> {
    PgPoolOptions::new().connect(connection_uri).await
}
