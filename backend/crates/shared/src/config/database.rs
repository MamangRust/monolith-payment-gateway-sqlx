use std::time::Duration;

use sqlx::{Pool, Postgres, postgres::PgPoolOptions};

pub type ConnectionPool = Pool<Postgres>;

pub struct ConnectionManager;

impl ConnectionManager {
    pub async fn new_pool(
        connection_string: &str,
        run_migrations: bool,
        min_conn: u32,
        max_conn: u32,
    ) -> anyhow::Result<ConnectionPool> {
        let pool = PgPoolOptions::new()
            .min_connections(min_conn)
            .max_connections(max_conn)
            .acquire_timeout(Duration::from_secs(2))
            .idle_timeout(Duration::from_secs(300))
            .max_lifetime(Duration::from_secs(1800))
            .test_before_acquire(false)
            .connect(connection_string)
            .await
            .map_err(|err| anyhow::anyhow!("Failed to create database connection pool: {}", err))?;

        if run_migrations {
            sqlx::migrate!("../../migrations")
                .run(&pool)
                .await
                .map_err(|err| anyhow::anyhow!("Failed to run database migrations: {}", err))?;
        }

        // Run seeder if ENABLE_SEED is enabled
        let enable_seed = std::env::var("ENABLE_SEED")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);

        if enable_seed {
            tracing::info!("🌱 ENABLE_SEED is true, executing seeder...");
            let seeder_sql = include_str!("../../../../migrations/seeder.sql");
            sqlx::query(seeder_sql)
                .execute(&pool)
                .await
                .map_err(|err| anyhow::anyhow!("Failed to execute seeder: {}", err))?;
            tracing::info!("✅ Seeder executed successfully!");
        }

        Ok(pool)
    }
}
