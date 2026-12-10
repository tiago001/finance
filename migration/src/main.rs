//! `cargo run -p migration`: updates the database in DATABASE_URL.

use std::error::Error;

use sqlx::MySqlPool;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenv::dotenv().ok();

    let url = std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is not set, see .env.example")?;
    let pool = MySqlPool::connect(&url).await?;
    migration::run(&pool).await?;

    println!("database is up to date");
    Ok(())
}
