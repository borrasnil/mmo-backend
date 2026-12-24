use std::str::FromStr;
use sqlx::sqlite::{
    SqlitePool, 
    SqlitePoolOptions,
    SqliteConnectOptions,
    SqliteJournalMode,
};
use anyhow::{Result, Context};

pub type DbPool = SqlitePool;

pub async fn init_db(url: &str) -> Result<DbPool> {
    let options = SqliteConnectOptions::from_str(url)
        .context("invalid database URL")?
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(std::time::Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .context("could not open the database")?;

    sqlx::migrate!("src/db/migrations")
        .run(&pool)
        .await
        .context("could not run migrations")?;

    Ok(pool)
}
