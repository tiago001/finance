use entity::settings::Settings;
use rocket_db_pools::sqlx::{self, MySqlConnection};

/// The settings of a user, if they were ever saved.
pub async fn find_by_user(
    db: &mut MySqlConnection,
    user_id: i64,
) -> Result<Option<Settings>, sqlx::Error> {
    sqlx::query_as!(
        Settings,
        "SELECT * FROM settings WHERE user_id = ?",
        user_id
    )
    .fetch_optional(db)
    .await
}
