use entity::categories::Categories;
use rocket_db_pools::sqlx::{self, MySqlConnection};

use crate::error::Error;

/// Categories of a user for one `category_type` ("expenses" or "incomes").
pub async fn find_by_type(
    db: &mut MySqlConnection,
    user_id: i64,
    category_type: &str,
) -> Result<Vec<Categories>, sqlx::Error> {
    sqlx::query_as!(
        Categories,
        "SELECT * FROM categories WHERE user_id = ? and category_type = ?",
        user_id,
        category_type
    )
    .fetch_all(db)
    .await
}

/// Fails unless the category belongs to the user and has this type. Call it
/// before saving a `category_id` that came from a request.
pub async fn check_owner(
    db: &mut MySqlConnection,
    user_id: i64,
    category_id: i64,
    category_type: &str,
) -> Result<(), Error> {
    sqlx::query_scalar!(
        "SELECT id FROM categories WHERE id = ? and user_id = ? and category_type = ?",
        category_id,
        user_id,
        category_type
    )
    .fetch_optional(db)
    .await?
    .map(|_| ())
    .ok_or(Error::InvalidInput("category not found for this user"))
}
