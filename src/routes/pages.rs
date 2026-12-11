use entity::{investments::Investment, settings::Settings};
use rocket::Route;
use rocket_db_pools::{sqlx, Connection};
use serde::Serialize;
use serde_json::json;

use crate::db::Logs;
use crate::error::Error;
use crate::guards::{AuthenticatedUser, FetchMode};
use crate::repositories::{categories, expenses, incomes, settings as settings_repo};
use crate::templating::Template;

pub fn routes() -> Vec<Route> {
    routes![
        index,
        index_pwa,
        settings,
        searchexpenses,
        addexpenses,
        dashboard,
        editexpense,
        editincome,
        income,
        investment,
    ]
}

#[get("/")]
pub async fn index(mode: FetchMode, user: AuthenticatedUser) -> Template {
    mode.render(
        "pages/extended/home",
        "pages/home",
        json!({"username": user.name}),
    )
}

#[get("/index")]
pub async fn index_pwa(mode: FetchMode, user: AuthenticatedUser) -> Template {
    index(mode, user).await
}

#[derive(Serialize)]
struct SettingsCategory {
    id: i64,
    category: String,
    category_type: String,
    active: bool,
    /// Has expenses or incomes, so it can only be disabled, not deleted.
    in_use: bool,
}

#[get("/settings")]
pub async fn settings(
    mode: FetchMode,
    mut db: Connection<Logs>,
    user: AuthenticatedUser,
) -> Result<Template, Error> {
    let settings = settings_repo::find_by_user(db.as_mut(), user.user_id)
        .await?
        .unwrap_or(Settings {
            user_id: 0,
            budget: None,
        });

    let categories = sqlx::query_as!(
        SettingsCategory,
        r#"SELECT c.id, c.category, c.category_type, c.active as "active: bool",
            (EXISTS(SELECT 1 FROM expenses e WHERE e.category_id = c.id)
            OR EXISTS(SELECT 1 FROM incomes i WHERE i.category_id = c.id)) as "in_use!: bool"
        FROM categories c
        WHERE c.user_id = ?
        ORDER BY c.active DESC, c.category"#,
        user.user_id
    )
    .fetch_all(db.as_mut())
    .await?;

    Ok(mode.render(
        "pages/extended/settings",
        "pages/settings",
        json!({"username": user.name, "settings": settings, "categories": categories}),
    ))
}

#[get("/searchexpenses")]
pub async fn searchexpenses(
    mut db: Connection<Logs>,
    mode: FetchMode,
    user: AuthenticatedUser,
) -> Result<Template, Error> {
    let categories = categories::find_by_type(db.as_mut(), user.user_id, "expenses").await?;

    Ok(mode.render(
        "pages/extended/search_expenses",
        "pages/expense/search_expenses",
        json!({"username": user.name, "categories": categories}),
    ))
}

#[get("/addexpenses")]
pub async fn addexpenses(
    mut db: Connection<Logs>,
    mode: FetchMode,
    user: AuthenticatedUser,
) -> Result<Template, Error> {
    let categories = categories::find_selectable(db.as_mut(), user.user_id, "expenses", None).await?;

    Ok(mode.render(
        "pages/extended/add_expense",
        "pages/expense/add_expense",
        json!({"username": user.name, "categories": categories}),
    ))
}

#[get("/dashboard")]
pub async fn dashboard(mode: FetchMode, user: AuthenticatedUser) -> Template {
    mode.render(
        "pages/extended/dashboard",
        "pages/dashboard",
        json!({"username": user.name}),
    )
}

#[get("/editexpense?<id>")]
pub async fn editexpense(
    mut db: Connection<Logs>,
    user: AuthenticatedUser,
    id: i64,
) -> Result<Template, Error> {
    let expense = expenses::find_by_id(db.as_mut(), user.user_id, id)
        .await?
        .ok_or(Error::NotFound)?;

    let categories = categories::find_selectable(
        db.as_mut(),
        user.user_id,
        "expenses",
        expense.category_id,
    )
    .await?;

    Ok(Template::render(
        "pages/expense/edit_expense",
        json!({"username": user.name, "categories": categories, "expense": expense}),
    ))
}

#[get("/editincome?<id>")]
pub async fn editincome(
    mut db: Connection<Logs>,
    user: AuthenticatedUser,
    id: i64,
) -> Result<Template, Error> {
    let income = incomes::find_by_id(db.as_mut(), user.user_id, id)
        .await?
        .ok_or(Error::NotFound)?;

    let categories = categories::find_selectable(
        db.as_mut(),
        user.user_id,
        "incomes",
        income.category_id,
    )
    .await?;

    Ok(Template::render(
        "pages/income/edit_income",
        json!({"username": user.name, "categories": categories, "income": income}),
    ))
}

#[get("/income")]
pub async fn income(mut db: Connection<Logs>, mode: FetchMode, user: AuthenticatedUser) -> Result<Template, Error> {
    let categories = categories::find_selectable(db.as_mut(), user.user_id, "incomes", None).await?;

    Ok(mode.render(
        "pages/extended/income",
        "pages/income/income",
        json!({"username": user.name, "categories": categories}),
    ))
}

#[get("/investment")]
pub async fn investment(
    mut db: Connection<Logs>,
    mode: FetchMode,
    user: AuthenticatedUser,
) -> Result<Template, Error> {
    let investments: Vec<Investment> = sqlx::query_as!(
        Investment,
        "SELECT id, stock, name, quantity, user_id
                FROM investments where user_id = ?",
        user.user_id
    )
    .fetch_all(db.as_mut())
    .await?;

    Ok(mode.render(
        "pages/extended/investment",
        "pages/investment/investment",
        json!({"username": user.name, "investments": investments}),
    ))
}
