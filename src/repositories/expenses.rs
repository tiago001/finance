use entity::expense_view::ExpenseView;
use rocket_db_pools::sqlx::{self, MySqlConnection};

/// An expense, only if it belongs to the user.
pub async fn find_by_id(
    db: &mut MySqlConnection,
    user_id: i64,
    id: i64,
) -> Result<Option<ExpenseView>, sqlx::Error> {
    sqlx::query_as!(
        ExpenseView,
        "SELECT * FROM expenses_view WHERE user_id = ? AND id = ?",
        user_id,
        id
    )
    .fetch_optional(db)
    .await
}
