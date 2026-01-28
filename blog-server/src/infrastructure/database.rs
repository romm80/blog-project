use super::config::AppConfig;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;
use tracing::info;

pub async fn connect(cfg: &AppConfig) -> anyhow::Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(cfg.db_max_conn)
        .min_connections(cfg.db_min_conn)
        .acquire_timeout(Duration::from_secs(cfg.db_timeout))
        .connect(cfg.db_url().as_str())
        .await?;
    info!("connected to db");
    Ok(pool)
}

pub async fn run_migrations(pool: &PgPool) -> anyhow::Result<()> {
    info!("running migrations");
    sqlx::migrate!().run(pool).await?;
    info!("database migrations complete");
    Ok(())
}
