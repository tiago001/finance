use entity::categories::Categories;
use rocket_db_pools::sqlx::{self, MySqlConnection};

use crate::error::Error;

/// All categories of a user for one `category_type` ("expenses" or "incomes"),
/// including the disabled ones, which come last. Use it to look through the history.
pub async fn find_by_type(
    db: &mut MySqlConnection,
    user_id: i64,
    category_type: &str,
) -> Result<Vec<Categories>, sqlx::Error> {
    sqlx::query_as!(
        Categories,
        r#"SELECT id, category_type, category, user_id, budget, created_date, active as "active: bool"
        FROM categories
        WHERE user_id = ? and category_type = ?
        ORDER BY active DESC, category"#,
        user_id,
        category_type
    )
    .fetch_all(db)
    .await
}

/// Categories that can be chosen in a form: the active ones, plus `current`,
/// the one the record being edited already has, even if it was disabled.
pub async fn find_selectable(
    db: &mut MySqlConnection,
    user_id: i64,
    category_type: &str,
    current: Option<i64>,
) -> Result<Vec<Categories>, sqlx::Error> {
    sqlx::query_as!(
        Categories,
        r#"SELECT id, category_type, category, user_id, budget, created_date, active as "active: bool"
        FROM categories
        WHERE user_id = ? and category_type = ? and (active or id = ?)
        ORDER BY active DESC, category"#,
        user_id,
        category_type,
        current
    )
    .fetch_all(db)
    .await
}

/// Fails unless the category is active, belongs to the user and has this type.
/// Call it before saving a `category_id` that came from a request.
pub async fn check_available(
    db: &mut MySqlConnection,
    user_id: i64,
    category_id: i64,
    category_type: &str,
) -> Result<(), Error> {
    sqlx::query_scalar!(
        "SELECT id FROM categories
        WHERE id = ? and user_id = ? and category_type = ? and active",
        category_id,
        user_id,
        category_type
    )
    .fetch_optional(db)
    .await?
    .map(|_| ())
    .ok_or(Error::InvalidInput("category not available for this user"))
}
