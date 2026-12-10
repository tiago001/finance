//! Database queries shared by more than one handler.

pub mod categories;
pub mod expenses;
pub mod incomes;
pub mod investments;
pub mod settings;
pub mod stocks;

use rocket::http::Status;
use rocket_db_pools::sqlx;

/// Unwraps a single-row lookup for a handler: 404 when there is no row, 500
/// (logging the cause) when the query itself failed.
pub fn found_or_404<T>(result: Result<Option<T>, sqlx::Error>) -> Result<T, Status> {
    match result {
        Ok(Some(row)) => Ok(row),
        Ok(None) => Err(Status::NotFound),
        Err(e) => {
            error!("database error: {}", e);
            Err(Status::InternalServerError)
        }
    }
}
