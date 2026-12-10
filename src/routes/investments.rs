use entity::stocks::Stocks;
use rocket::http::Status;
use rocket::Route;
use rocket_db_pools::{sqlx, Connection};

use serde_json::json;

use crate::db::Logs;
use crate::guards::AuthenticatedUser;
use crate::repositories::{found_or_404, investments, stocks};
use crate::templating::Template;

pub fn routes() -> Vec<Route> {
    routes![
        add_investment,
        search_investment,
        save_investment,
    ]
}

#[get("/add_investment?<id>&<stock>")]
pub async fn add_investment(
    mut db: Connection<Logs>,
    user: AuthenticatedUser,
    id: Option<i64>,
    stock: Option<String>,
) -> Result<Template, Status> {
    if let Some(id) = id {
        let investment =
            found_or_404(investments::find_by_id(db.as_mut(), user.user_id, id).await)?;

        return Ok(Template::render(
            "pages/investment/save_investment",
            json!({"investment": investment}),
        ));
    } else if let Some(stock) = stock {
        let stock = found_or_404(stocks::find_by_ticker(db.as_mut(), &stock).await)?;

        return Ok(Template::render(
            "pages/investment/save_investment",
            json!({"investment": stock}),
        ));
    }

    Ok(Template::render(
        "pages/investment/search_investment",
        json!({}),
    ))
}

#[get("/search_investment?<stock>")]
pub async fn search_investment(
    mut db: Connection<Logs>,
    _user: AuthenticatedUser,
    stock: String,
) -> Template {
    let stocks = sqlx::query_as!(
        Stocks,
        "SELECT id, stock, name, `close`, `change`, volume, market_cap, logo, sector, `type`
                FROM stocks
                where stock like ? or name like ?
                LIMIT 15",
        format!("%{}%", stock),
        format!("%{}%", stock)
    )
    .fetch_all(db.as_mut())
    .await
    .unwrap();

    Template::render("pages/investment/list_stocks", json!({"stocks": stocks}))
}

#[get("/get_investment?<id>&<stock>")]
pub async fn get_investment(
    mut db: Connection<Logs>,
    user: AuthenticatedUser,
    id: Option<i64>,
    stock: String,
) -> Result<Template, Status> {
    if let Some(id) = id {
        let investment =
            found_or_404(investments::find_by_id(db.as_mut(), user.user_id, id).await)?;

        return Ok(Template::render(
            "pages/investment/save_investment.html",
            json!({"investment": investment}),
        ));
    }

    let stock = found_or_404(stocks::find_by_ticker(db.as_mut(), &stock).await)?;

    Ok(Template::render(
        "pages/investment/save_investment.html",
        json!({"investment": stock}),
    ))
}

#[post("/save_investment?<id>&<stock>&<quantity>")]
pub async fn save_investment(
    mut db: Connection<Logs>,
    id: Option<i64>,
    user: AuthenticatedUser,
    stock: String,
    quantity: i64,
) -> Result<String, Status> {
    let stock = found_or_404(stocks::find_by_ticker(db.as_mut(), &stock).await)?;

    if id.is_some() {
        println!("TODO update investment {}", id.unwrap());
        // TODO update investment
    } else {
        sqlx::query!(
            "INSERT INTO investments
            (stock, name, quantity, user_id)
            VALUES(?, ?, ?, ?)",
            stock.stock,
            stock.name,
            quantity,
            user.user_id
        )
        .execute(db.as_mut())
        .await
        .unwrap();
    }

    Ok("ok".to_string())
}
