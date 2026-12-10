use entity::{categories::Categories, investments::Investment, settings::Settings};
use rocket::http::Status;
use rocket::Route;
use rocket_db_pools::{sqlx, Connection};
use serde_json::json;

use crate::db::Logs;
use crate::guards::{AuthenticatedUser, FetchMode};
use crate::repositories::{
    categories, expenses, found_or_404, incomes, settings as settings_repo,
};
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

#[get("/settings")]
pub async fn settings(mode: FetchMode, mut db: Connection<Logs>, user: AuthenticatedUser) -> Template {
    let stream = settings_repo::find_by_user(db.as_mut(), user.user_id)
        .await
        .ok()
        .flatten()
        .unwrap_or(Settings {
            user_id: 0,
            budget: None,
        });

    let categories: Vec<Categories> = (sqlx::query_as! {Categories,
    "SELECT * FROM categories WHERE user_id = ?",
    user.user_id}
    .fetch_all(db.as_mut())
    .await)
        .unwrap_or_default();

    mode.render(
        "pages/extended/settings",
        "pages/settings",
        json!({"username": user.name,"settings": stream, "categories": categories}),
    )
}

#[get("/searchexpenses")]
pub async fn searchexpenses(
    mut db: Connection<Logs>,
    mode: FetchMode,
    user: AuthenticatedUser,
) -> Template {
    let categories = categories::find_by_type(db.as_mut(), user.user_id, "expenses")
        .await
        .unwrap();

    mode.render(
        "pages/extended/search_expenses",
        "pages/expense/search_expenses",
        json!({"username": user.name, "categories": categories}),
    )
}

#[get("/addexpenses")]
pub async fn addexpenses(
    mut db: Connection<Logs>,
    mode: FetchMode,
    user: AuthenticatedUser,
) -> Template {
    let categories = categories::find_by_type(db.as_mut(), user.user_id, "expenses")
        .await
        .unwrap();

    mode.render(
        "pages/extended/add_expense",
        "pages/expense/add_expense",
        json!({"username": user.name, "categories": categories}),
    )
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
) -> Result<Template, Status> {
    let categories = categories::find_by_type(db.as_mut(), user.user_id, "expenses")
        .await
        .unwrap();

    let expense = found_or_404(expenses::find_by_id(db.as_mut(), user.user_id, id).await)?;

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
) -> Result<Template, Status> {
    let categories = categories::find_by_type(db.as_mut(), user.user_id, "incomes")
        .await
        .unwrap();

    let income = found_or_404(incomes::find_by_id(db.as_mut(), user.user_id, id).await)?;

    Ok(Template::render(
        "pages/income/edit_income",
        json!({"username": user.name, "categories": categories, "income": income}),
    ))
}

#[get("/income")]
pub async fn income(mut db: Connection<Logs>, mode: FetchMode, user: AuthenticatedUser) -> Template {
    let categories = categories::find_by_type(db.as_mut(), user.user_id, "incomes")
        .await
        .unwrap();

    mode.render(
        "pages/extended/income",
        "pages/income/income",
        json!({"username": user.name, "categories": categories}),
    )
}

#[get("/investment")]
pub async fn investment(
    mut db: Connection<Logs>,
    mode: FetchMode,
    user: AuthenticatedUser,
) -> Template {
    let investments: Vec<Investment> = sqlx::query_as!(
        Investment,
        "SELECT id, stock, name, quantity, user_id
                FROM investments where user_id = ?",
        user.user_id
    )
    .fetch_all(db.as_mut())
    .await
    .unwrap();

    mode.render(
        "pages/extended/investment",
        "pages/investment/investment",
        json!({"username": user.name, "investments": investments}),
    )
}
