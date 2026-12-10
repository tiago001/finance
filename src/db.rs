use rocket::fairing::{AdHoc, Fairing};
use rocket_db_pools::Database;

#[derive(Database)]
#[database("mysql_logs")]
pub struct Logs(sqlx::MySqlPool);

/// Updates the database when the app starts. If it fails the app doesn't start,
/// because it would run on tables it doesn't know. Attach it after `Logs::init()`.
pub fn migrations() -> impl Fairing {
    AdHoc::try_on_ignite("Database migrations", |rocket| async {
        let Some(db) = Logs::fetch(&rocket) else {
            error!("migrations need the database: attach Logs::init() first");
            return Err(rocket);
        };

        match migration::run(&db.0).await {
            Ok(()) => Ok(rocket),
            Err(e) => {
                error!("database migration failed: {}", e);
                Err(rocket)
            }
        }
    })
}
