use entity::categories::Categories;
use rocket_db_pools::sqlx::{self, MySqlConnection};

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
