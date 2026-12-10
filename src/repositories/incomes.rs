use entity::income_view::IncomeView;
use rocket_db_pools::sqlx::{self, MySqlConnection};

/// An income, only if it belongs to the user.
pub async fn find_by_id(
    db: &mut MySqlConnection,
    user_id: i64,
    id: i64,
) -> Result<Option<IncomeView>, sqlx::Error> {
    sqlx::query_as!(
        IncomeView,
        "SELECT * FROM incomes_view WHERE user_id = ? AND id = ?",
        user_id,
        id
    )
    .fetch_optional(db)
    .await
}
