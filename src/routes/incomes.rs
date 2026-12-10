
use entity::income_view::IncomeView;
use rocket::Route;
use rocket_db_pools::{sqlx, Connection};
use time::{PrimitiveDateTime, OffsetDateTime};

use crate::guards::AuthenticatedUser;
use crate::repositories::{categories, incomes};
use crate::db::Logs;
use crate::error::Error;

pub fn routes() -> Vec<Route> {
    routes![
        save_income,
        search_income,
        delete_income,
        edit_income,
        get_income,
    ]
}

#[post("/save_income?<obs>&<category_id>&<value>&<date>")]
pub async fn save_income(mut db: Connection<Logs>, category_id: Option<i64>, obs: Option<&str>, value: f64, date: &str, user: AuthenticatedUser) -> Result<String, Error> {
    if let Some(category_id) = category_id {
        categories::check_available(db.as_mut(), user.user_id, category_id, "incomes").await?;
    }

    let now = OffsetDateTime::now_utc(); //.to_offset(offset!(-3))

    sqlx::query!("INSERT INTO incomes
        (obs, category_id, value, `date`, user_id, created_date)
        VALUES(?, ?, ?, ?, ?, ?)",
        obs, category_id, value, date, user.user_id, PrimitiveDateTime::new(now.date(), now.time()))
        .execute(db.as_mut()).await?;

    Ok("ok".to_string())
}

#[get("/search_income")]
pub async fn search_income(mut db: Connection<Logs>, user: AuthenticatedUser) -> Result<String, Error> {

    let stream: Vec<IncomeView> = sqlx::query_as!(IncomeView,
            "SELECT * FROM incomes_view WHERE user_id = ? ORDER BY date desc, id desc",
            user.user_id
        )
        .fetch_all(db.as_mut())
        .await?;

    Ok(serde_json::to_string(&stream).unwrap())
}

/// Updates only the fields that were sent; missing ones keep their current value.
#[post("/edit_income?<id>&<obs>&<value>&<category_id>&<date>")]
pub async fn edit_income(
    mut db: Connection<Logs>,
    id: i64,
    obs: Option<&str>,
    value: Option<f64>,
    category_id: Option<i64>,
    date: Option<&str>,
    user: AuthenticatedUser,
) -> Result<String, Error> {
    if let Some(category_id) = category_id {
        let income = incomes::find_by_id(db.as_mut(), user.user_id, id)
            .await?
            .ok_or(Error::NotFound)?;

        // Keeping the same category is fine even if it was disabled
        if income.category_id != Some(category_id) {
            categories::check_available(db.as_mut(), user.user_id, category_id, "incomes").await?;
        }
    }

    sqlx::query!(
        "UPDATE incomes
        SET obs = COALESCE(?, obs),
            value = COALESCE(?, value),
            category_id = COALESCE(?, category_id),
            `date` = COALESCE(?, `date`)
        WHERE id = ? and user_id = ?",
        obs,
        value,
        category_id,
        date,
        id,
        user.user_id
    )
    .execute(db.as_mut())
    .await?;

    Ok("ok".to_string())
}

#[get("/get_income?<id>")]
pub async fn get_income(
    mut db: Connection<Logs>,
    id: i64,
    user: AuthenticatedUser,
) -> Result<String, Error> {
    let income = incomes::find_by_id(db.as_mut(), user.user_id, id)
        .await?
        .ok_or(Error::NotFound)?;

    Ok(serde_json::to_string(&income).unwrap())
}

#[post("/delete_income?<id>")]
pub async fn delete_income(mut db: Connection<Logs>,id: i64, user: AuthenticatedUser) -> Result<String, Error> {

    sqlx::query!("DELETE from incomes WHERE id = ? and user_id = ?",
        id, user.user_id).execute(db.as_mut()).await?;

    Ok("ok".to_string())
}
