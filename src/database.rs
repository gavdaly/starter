use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};
use std::env;
use std::sync::OnceLock;

static DB_POOL: OnceLock<SqlitePool> = OnceLock::new();

async fn establish_connection() -> SqlitePool {
    dotenvy::dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool.");
    run_migrations(&pool).await;
    pool
}

async fn run_migrations(pool: &SqlitePool) {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .expect("Failed to run migrations");
}

pub fn get_db_pool() -> &'static SqlitePool {
    DB_POOL.get().expect("Pool not initialized")
}

pub async fn init_db_pool() -> &'static SqlitePool {
    let pool = establish_connection().await;
    DB_POOL.set(pool).expect("Failed to set pool");
    get_db_pool()
}
