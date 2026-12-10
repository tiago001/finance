use entity::users::Users;
use rocket_db_pools::sqlx::{self, MySqlConnection};

pub async fn find_by_email(
    db: &mut MySqlConnection,
    email: &str,
) -> Result<Option<Users>, sqlx::Error> {
    sqlx::query_as!(
        Users,
        "SELECT id, email, password, name FROM users WHERE email = ?",
        email
    )
    .fetch_optional(db)
    .await
}
