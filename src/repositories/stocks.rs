use entity::stocks::Stocks;
use rocket_db_pools::sqlx::{self, MySqlConnection};

/// A stock by its exact ticker.
pub async fn find_by_ticker(
    db: &mut MySqlConnection,
    ticker: &str,
) -> Result<Option<Stocks>, sqlx::Error> {
    sqlx::query_as!(
        Stocks,
        "SELECT id, stock, name, `close`, `change`, volume, market_cap, logo, sector, `type`
        FROM stocks WHERE stock = ?",
        ticker
    )
    .fetch_optional(db)
    .await
}
