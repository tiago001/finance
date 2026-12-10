use chrono::NaiveDate;
use entity::categories::Categories;
use rocket::Route;
use rocket_db_pools::{sqlx, Connection};
use std::fs::File;

use entity::settings::Settings;
use rocket::http::Status;
use serde_json::json;
use time::{OffsetDateTime, PrimitiveDateTime};

use rocket::serde::json::Json;

use crate::guards::AuthenticatedUser;
use crate::repositories::{categories, settings};

use crate::db::Logs;
use crate::error::Error;
use crate::templating::Template;

pub fn routes() -> Vec<Route> {
    routes![
        save_settings,
        get_settings,
        save_category,
        delete_category,
        set_category_active,
        get_budget_categories,
        save_budget_categories,
        import_expenses,
    ]
}

#[post("/save_category?<id>&<name>&<category_type>")]
pub async fn save_category(
    mut db: Connection<Logs>,
    id: Option<i64>,
    name: String,
    category_type: String,
    user: AuthenticatedUser,
) -> Result<Status, Error> {
    let now = OffsetDateTime::now_utc();

    if id.is_some() {
        sqlx::query!(
            "UPDATE categories
            SET category = ?
            WHERE id= ? and user_id = ? and category_type = ?;",
            name,
            id,
            user.user_id,
            category_type
        )
        .execute(db.as_mut())
        .await?;
    } else {
        let stream = sqlx::query_scalar!(
            "SELECT id FROM categories WHERE user_id = ? and category = ? and category_type = ?",
            user.user_id,
            name,
            category_type
        )
        .fetch_all(db.as_mut())
        .await?;

        if stream.is_empty() {
            sqlx::query!(
                "INSERT INTO categories
                (user_id, category, category_type, created_date)
                VALUES(?, ?, ?, ?);",
                user.user_id,
                name,
                category_type,
                PrimitiveDateTime::new(now.date(), now.time())
            )
            .execute(db.as_mut())
            .await?;
        } else {
            return Ok(Status::Conflict);
        }
    }

    Ok(Status::Ok)
}

/// Deletes a category that was never used. If an expense or income has it, the
/// database refuses and the answer is 409; `set_category_active` is the way then.
#[post("/delete_category?<id>")]
pub async fn delete_category(
    mut db: Connection<Logs>,
    id: Option<i64>,
    user: AuthenticatedUser,
) -> Result<Status, Error> {
    let id = id.ok_or(Error::InvalidInput("missing category id"))?;

    let result = sqlx::query!(
        "DELETE FROM categories WHERE id = ? and user_id = ?",
        id,
        user.user_id
    )
    .execute(db.as_mut())
    .await?;

    if result.rows_affected() == 0 {
        return Err(Error::NotFound);
    }

    Ok(Status::Ok)
}

/// Disables or enables a category. Records that have it are not changed.
#[post("/set_category_active?<id>&<active>")]
pub async fn set_category_active(
    mut db: Connection<Logs>,
    id: i64,
    active: bool,
    user: AuthenticatedUser,
) -> Result<Status, Error> {
    let result = sqlx::query!(
        "UPDATE categories SET active = ? WHERE id = ? and user_id = ?",
        active,
        id,
        user.user_id
    )
    .execute(db.as_mut())
    .await?;

    if result.rows_affected() == 0 {
        return Err(Error::NotFound);
    }

    Ok(Status::Ok)
}

#[post("/save_settings?<budget>")]
pub async fn save_settings(
    mut db: Connection<Logs>,
    budget: Option<f64>,
    user: AuthenticatedUser,
) -> Result<String, Error> {
    let budget = budget.ok_or(Error::InvalidInput("missing or invalid budget"))?;

    let stored = settings::find_by_user(db.as_mut(), user.user_id).await?;

    if stored.is_none() {
        sqlx::query!(
            "INSERT INTO settings (user_id, budget) VALUES(?, ?)",
            user.user_id,
            budget
        )
        .execute(db.as_mut())
        .await?;
    } else {
        sqlx::query!(
            "UPDATE settings SET budget = ? WHERE user_id = ?",
            budget,
            user.user_id
        )
        .execute(db.as_mut())
        .await?;
    }

    Ok("ok".to_string())
}

#[get("/get_settings")]
pub async fn get_settings(
    mut db: Connection<Logs>,
    user: AuthenticatedUser,
) -> Result<String, Error> {
    let settings = settings::find_by_user(db.as_mut(), user.user_id)
        .await?
        .unwrap_or(Settings {
            user_id: user.user_id,
            budget: Some(0.0),
        });

    // let categories: Vec<Categories> = match sqlx::query_as! {Categories,
    //     "SELECT * FROM categories WHERE user_id = ?",
    //     user.user_id}
    //     .fetch_all(db.as_mut())
    //     .await{
    //         Ok(result) => result,
    //         Err(..) => Vec::new()
    //     };

    // let json = json!({
    //     "settings": settings,
    //     "categories": categories,
    // });

    Ok(serde_json::to_string(&settings).unwrap())
}

#[get("/get_budget_categories")]
pub async fn get_budget_categories(
    mut db: Connection<Logs>,
    user: AuthenticatedUser,
) -> Result<Template, Error> {
    let categories = categories::find_selectable(db.as_mut(), user.user_id, "expenses", None).await?;

    Ok(Template::render(
        "pages/settings/budget_categories",
        json!({"categories": categories}),
    ))
}

#[post("/save_budget_categories", format = "json", data = "<categories>")]
pub async fn save_budget_categories(
    mut _db: Connection<Logs>,
    categories: Json<Vec<Categories>>,
) -> Status {
    println!("{:?}", categories);

    Status::Ok
}

#[post("/import_expenses")]
pub async fn import_expenses(mut db: Connection<Logs>, user: AuthenticatedUser) -> Result<Status, Error> {
    #[derive(Debug, serde::Deserialize)]
    struct Record {
        #[serde(alias = "Id")]
        id: Option<i64>,
        #[serde(alias = "Descrição")]
        description: String,
        #[serde(alias = "Categoria")]
        category: String,
        #[serde(alias = "Valor")]
        value: f64,
        #[serde(alias = "Data")]
        date: String, // Option<PrimitiveDateTime>
    }

    let file = File::open(r"C:\Users\Tiago\Documents\expenses.csv").expect("File not found");
    let mut rdr = csv::Reader::from_reader(file);
    for result in rdr.deserialize() {
        // Notice that we need to provide a type hint for automatic
        // deserialization.
        let record: Record = result.unwrap();
        println!("{:?}", record);

        // let stream = sqlx::query_as!(ExpenseView,
        //     "SELECT id, name, value, `date`, user_id, created_date, category, category_id
        //         FROM expenses_view
        //         where name = ?
        //         and `date` = ?
        //         and value = ?
        //         and category = ?",
        //     record.description, NaiveDate::parse_from_str(&record.date, "%d/%m/%Y").unwrap().to_string(), record.value, record.category
        // )
        // .fetch_optional(db.as_mut())
        // .await.unwrap();

        // if stream.is_none() {
        let category_id = sqlx::query_scalar!(
                "SELECT id FROM categories WHERE user_id = ? and category_type = 'expenses' and category = ?",
                user.user_id, record.category
            )
            .fetch_optional(db.as_mut())
            .await?;

        let now = OffsetDateTime::now_utc();

        // println!("{:?}", stream);
        sqlx::query!(
            "INSERT INTO expenses
                (name, value, category_id, date, user_id, created_date)
                VALUES(?, ?, ?, ?, ?, ?)",
            record.description,
            record.value,
            category_id,
            NaiveDate::parse_from_str(&record.date, "%d/%m/%Y")
                .unwrap()
                .to_string(),
            user.user_id,
            PrimitiveDateTime::new(now.date(), now.time())
        )
        .execute(db.as_mut())
        .await?;
        // }
    }

    Ok(Status::Ok)
}
