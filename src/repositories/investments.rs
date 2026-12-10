use entity::investments::Investment;
use rocket_db_pools::sqlx::{self, MySqlConnection};

/// An investment, only if it belongs to the user.
pub async fn find_by_id(
    db: &mut MySqlConnection,
    user_id: i64,
    id: i64,
) -> Result<Option<Investment>, sqlx::Error> {
    sqlx::query_as!(
        Investment,
        "SELECT id, stock, name, quantity, user_id
        FROM investments WHERE user_id = ? AND id = ?",
        user_id,
        id
    )
    .fetch_optional(db)
    .await
}
