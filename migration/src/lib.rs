//! Database migrations, from the `migrations` folder at the root of the project.
//!
//! This is a separate package because the main one only compiles when the
//! database is already up to date: sqlx checks its queries against the tables.

use sqlx::migrate::{MigrateError, Migrator};
use sqlx::MySqlPool;

static MIGRATOR: Migrator = sqlx::migrate!("../migrations");

/// Applies the migrations that this database doesn't have yet, in order.
pub async fn run(pool: &MySqlPool) -> Result<(), MigrateError> {
    MIGRATOR.run(pool).await
}
