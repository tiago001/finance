use std::collections::HashMap;
use std::ops::{Add, Sub};

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use entity::expense_view::ExpenseView;
use rocket::serde::json::Json;
use rocket::Route;
use rocket_db_pools::{sqlx, Connection};
use serde::Serialize;
use serde_json::json;
use time::{OffsetDateTime, PrimitiveDateTime};

use crate::db::Logs;
use crate::error::Error;
use crate::guards::AuthenticatedUser;
use crate::repositories::{categories, expenses};
use crate::templating::Template;

/// 100 years, so a huge number cannot exhaust the memory.
const MAX_BALANCE_MONTHS: u32 = 1200;

pub fn routes() -> Vec<Route> {
    routes![
        save_expense,
        get_expense,
        search_expenses,
        search_expenses_category,
        edit_expense,
        delete_expense,
        get_balance,
        predict_category,
        report_expenses,
    ]
}

/// Parses a `YYYY-MM-DD` date, within the years MySQL supports.
fn parse_date(value: &str) -> Result<NaiveDate, Error> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .ok()
        .filter(|date| (1000..=9999).contains(&date.year()))
        .ok_or(Error::InvalidInput("invalid date"))
}

#[post("/save_expense?<name>&<value>&<category_id>&<date>")]
pub async fn save_expense(
    mut db: Connection<Logs>,
    name: &str,
    value: f64,
    category_id: Option<i64>,
    date: &str,
    user: AuthenticatedUser,
) -> Result<String, Error> {
    let category_id = category_id.ok_or(Error::InvalidInput("missing or invalid category"))?;
    categories::check_available(db.as_mut(), user.user_id, category_id, "expenses").await?;

    let now = OffsetDateTime::now_utc(); //.to_offset(offset!(-3))

    sqlx::query!(
        "INSERT INTO expenses
        (name, value, category_id, date, user_id, created_date)
        VALUES(?, ?, ?, ?, ?, ?)",
        name,
        value,
        category_id,
        date,
        user.user_id,
        PrimitiveDateTime::new(now.date(), now.time())
    )
    .execute(db.as_mut())
    .await?;

    Ok("ok".to_string())
}

/// Updates only the fields that were sent; missing ones keep their current value.
#[post("/edit_expense?<id>&<name>&<value>&<category_id>&<date>")]
pub async fn edit_expense(
    mut db: Connection<Logs>,
    id: i64,
    name: Option<&str>,
    value: Option<f64>,
    category_id: Option<i64>,
    date: Option<&str>,
    user: AuthenticatedUser,
) -> Result<String, Error> {
    if let Some(category_id) = category_id {
        let expense = expenses::find_by_id(db.as_mut(), user.user_id, id)
            .await?
            .ok_or(Error::NotFound)?;

        // Keeping the same category is fine even if it was disabled
        if expense.category_id != Some(category_id) {
            categories::check_available(db.as_mut(), user.user_id, category_id, "expenses").await?;
        }
    }

    sqlx::query!(
        "UPDATE expenses
        SET name = COALESCE(?, name),
            value = COALESCE(?, value),
            category_id = COALESCE(?, category_id),
            `date` = COALESCE(?, `date`)
        WHERE id = ? and user_id = ?",
        name,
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

#[get("/get_expense?<id>")]
pub async fn get_expense(
    mut db: Connection<Logs>,
    id: i64,
    user: AuthenticatedUser,
) -> Result<String, Error> {
    let expense = expenses::find_by_id(db.as_mut(), user.user_id, id)
        .await?
        .ok_or(Error::NotFound)?;

    Ok(serde_json::to_string(&expense).unwrap())
}

#[get("/search_expenses?<name>&<value1>&<value2>&<category>")]
pub async fn search_expenses(
    mut db: Connection<Logs>,
    name: &str,
    category: Option<&str>,
    value1: &str,
    value2: Option<&str>,
    user: AuthenticatedUser,
) -> Result<String, Error> {
    let mut stream: Vec<ExpenseView> = vec![];
    if name == "category" {
        if category == Some("Indefinido") {
            stream = sqlx::query_as!(ExpenseView,
                "SELECT * FROM expenses_view WHERE `date` between ? and ? and user_id = ? ORDER BY date DESC, id DESC",
                value1,
                value2,
                user.user_id
            )
            .fetch_all(db.as_mut())
            .await?;
        } else {
            stream = sqlx::query_as!(ExpenseView,
                "SELECT * FROM expenses_view WHERE `date` between ? and ? and category = ? and user_id = ? ORDER BY date DESC, id DESC",
                value1,
                value2,
                category,
                user.user_id
            )
            .fetch_all(db.as_mut())
            .await?;
        }
    } else if name == "currentMonth" {
        let date = parse_date(value1)?;

        stream = sqlx::query_as!(ExpenseView, "SELECT * FROM expenses_view WHERE user_id = ? AND MONTH(`date`) = ? AND YEAR(`date`) = ? ORDER BY date DESC, id DESC", 
        user.user_id, date.month(), date.year())
        .fetch_all(db.as_mut())
        .await?;
    } else if name == "lastExpenses" {
        stream = sqlx::query_as!(ExpenseView, "SELECT * FROM expenses_view WHERE user_id = ? ORDER BY date desc,created_date desc LIMIT 100", user.user_id)
        .fetch_all(db.as_mut())
        .await?;
    } else if name == "lastAddedExpenses" {
        stream = sqlx::query_as!(
            ExpenseView,
            "SELECT * FROM expenses_view WHERE user_id = ? ORDER BY created_date desc LIMIT 100",
            user.user_id
        )
        .fetch_all(db.as_mut())
        .await?;
    }

    Ok(serde_json::to_string(&stream).unwrap())
}

#[get("/search_expenses_category?<value1>&<value2>")]
pub async fn search_expenses_category(
    mut db: Connection<Logs>,
    user: AuthenticatedUser,
    value1: &str,
    value2: &str,
) -> Result<String, Error> {
    #[derive(Serialize, Debug, Clone)]
    struct Record {
        category: Option<String>,
        sum: Option<f64>,
        month: Option<i64>,
    }

    #[derive(Serialize, Debug, Clone)]
    struct ExpensesCategory {
        category: Option<String>,
        months: Vec<MonthExpenses>,
    }
    #[derive(Serialize, Debug, Clone)]
    struct MonthExpenses {
        sum: Option<f64>,
        month: Option<i64>,
        year: i64,
    }
    #[derive(Serialize, Debug, Clone)]
    struct Return {
        categories: Vec<ExpensesCategory>,
        months: Vec<Months>,
    }
    #[derive(Serialize, Debug, Clone)]
    struct Months {
        month: i64,
        year: i64,
        sum: f64,
    }

    let last_date = parse_date(value2)?;

    let stream = sqlx::query_as!(Record, "SELECT sum(value) as sum, category, month(`date`) as month
        FROM expenses_view WHERE `date` between ? and ? and user_id = ? group by category,month(`date`) order by category, month",
        value1, value2, user.user_id)
        .fetch_all(db.as_mut())
        .await?;

    let mut expenses: Vec<ExpensesCategory> = vec![];
    let mut months: Vec<Months> = vec![];

    for s in stream.clone().into_iter() {
        let mut month_date = last_date.sub(chrono::Months::new(3));

        let expense = expenses.iter_mut().find(|e| e.category == s.category);
        if expense.is_none() {
            let mut e = ExpensesCategory {
                category: s.category,
                months: Vec::new(),
            };
            for _ in 0..3 {
                month_date = month_date.add(chrono::Months::new(1));
                e.months.push(MonthExpenses {
                    sum: Some(0.0),
                    month: Some(month_date.month() as i64),
                    year: month_date.year() as i64,
                });
                if months.len() < 3 {
                    months.push(Months {
                        month: month_date.month() as i64,
                        year: month_date.year() as i64,
                        sum: 0.0,
                    });
                }
            }

            expenses.push(e);
        }
    }

    for s in stream.into_iter() {
        // Only the three months ending at `value2` are shown; a longer range
        // brings months that have no place in the result.
        let expense_month = expenses
            .iter_mut()
            .find(|e| e.category == s.category)
            .and_then(|e| e.months.iter_mut().find(|m| m.month == s.month));
        if let Some(expense_month) = expense_month {
            expense_month.sum = s.sum;
        }

        if let Some(month) = months.iter_mut().find(|m| Some(m.month) == s.month) {
            month.sum += s.sum.unwrap_or(0.0);
        }
    }

    let retorno = Return {
        categories: expenses,
        months,
    };

    Ok(serde_json::to_string(&retorno).unwrap())
}

#[post("/delete_expense?<id>")]
pub async fn delete_expense(mut db: Connection<Logs>, id: i64, user: AuthenticatedUser) -> Result<String, Error> {
    sqlx::query!(
        "DELETE from expenses WHERE id = ? and user_id = ?",
        id,
        user.user_id
    )
    .execute(db.as_mut())
    .await?;

    Ok("ok".to_string())
}

#[derive(Serialize, Debug, Clone)]
struct Balance {
    value: f64,
    month: i64,
    year: i64,
    balance_type: String,
}

#[derive(Serialize, Debug)]
pub struct BalanceResponse {
    expenses: Vec<Balance>,
    incomes: Vec<Balance>,
    balance_month: Vec<Balance>,
    balance: Vec<Balance>,
    labels: Vec<String>,
}

#[get("/get_balance?<months>")]
pub async fn get_balance(
    mut db: Connection<Logs>,
    months: u32,
    user: AuthenticatedUser,
) -> Result<Json<BalanceResponse>, Error> {
    if !(1..=MAX_BALANCE_MONTHS).contains(&months) {
        return Err(Error::InvalidInput("months out of range"));
    }

    let records = sqlx::query!(
        "SELECT sum(value) as value, month(`date`) as month, year(`date`) as year, 'incomes' as balance_type
        FROM incomes 
        where user_id = ?
        group by 2,3
        UNION all
        SELECT sum(value) as value, month(`date`) as month, year(`date`) as year, 'expenses' as balance_type
        FROM expenses 
        where user_id = ?
        group by 2,3
        order by 3 desc, 2 desc;",
        user.user_id, user.user_id
    )
    .fetch_all(db.as_mut())
    .await?;

    let mut data_map: HashMap<(i64, i64, String), f64> = HashMap::new();
    for rec in records {
        if rec.year.is_some() && rec.month.is_some() {
            let key = (rec.year.unwrap(), rec.month.unwrap(), rec.balance_type);
            data_map.insert(key, rec.value.unwrap_or(0.0));
        }
    }

    let mut expenses = Vec::with_capacity(months as usize);
    let mut incomes = Vec::with_capacity(months as usize);
    let mut balance_month = Vec::with_capacity(months as usize);
    let mut balance = Vec::with_capacity(months as usize);
    let mut labels = Vec::with_capacity(months as usize);

    let mut current_date: DateTime<Utc> = Utc::now().sub(chrono::Months::new(months - 1));
    let mut cumulative_balance = 0.0;

    for _ in 0..months {
        let y = current_date.year() as i64;
        let m = current_date.month() as i64;

        let incomes_value = *data_map.get(&(y, m, "incomes".to_string())).unwrap_or(&0.0);
        let expenses_value = *data_map
            .get(&(y, m, "expenses".to_string()))
            .unwrap_or(&0.0);
        let month_diff = incomes_value - expenses_value;
        cumulative_balance += month_diff;

        let label = format!("{}-{}", m, y);

        incomes.push(Balance {
            value: incomes_value,
            month: m,
            year: y,
            balance_type: "incomes".into(),
        });
        expenses.push(Balance {
            value: expenses_value,
            month: m,
            year: y,
            balance_type: "expenses".into(),
        });
        balance_month.push(Balance {
            value: month_diff,
            month: m,
            year: y,
            balance_type: "balance_month".into(),
        });
        balance.push(Balance {
            value: cumulative_balance,
            month: m,
            year: y,
            balance_type: "balance".into(),
        });
        labels.push(label);

        current_date = current_date.add(chrono::Months::new(1));
    }

    Ok(Json(BalanceResponse {
        expenses,
        incomes,
        balance_month,
        balance,
        labels,
    }))
}

#[get("/predict_category?<name>")]
pub async fn predict_category(
    mut db: Connection<Logs>,
    name: &str,
    user: AuthenticatedUser,
) -> Result<Json<i64>, Error> {
    let category_id = sqlx::query_scalar!(
        "SELECT c.id
        FROM expenses e
        JOIN categories c ON c.id = e.category_id
        WHERE e.user_id = ? AND e.name = ? AND c.active
        ORDER BY e.id DESC
        LIMIT 1",
        user.user_id, name
    )
    .fetch_optional(db.as_mut())
    .await?
    .unwrap_or(0);

    Ok(Json(category_id))
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ReportExpenses {
    pub name: Option<String>,
    pub total: Option<f64>,
    pub category: Option<String>,
    pub count: i64,
    pub min_date: Option<time::Date>,
    pub max_date: Option<time::Date>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ReportCategoryExpenses {
    pub category: Option<String>,
    pub total: Option<f64>,
    pub count: i64,
    pub min_date: Option<time::Date>,
    pub max_date: Option<time::Date>,
}

#[get("/report_expenses?<name>&<value1>&<value2>&<category>")]
pub async fn report_expenses(
    mut db: Connection<Logs>,
    name: &str,
    category: Option<&str>,
    value1: &str,
    value2: Option<&str>,
    user: AuthenticatedUser,
) -> Result<Template, Error> {
    let expenses = if category == Some("Indefinido") || category.is_none() {
        sqlx::query_as!(
            ReportExpenses,
            r#"SELECT 
                trim(name) as "name", 
                sum(value) as "total: f64", 
                category as "category", 
                count(id) as "count!", 
                min(date) as "min_date", 
                max(date) as "max_date"
            FROM expenses_view ev
            where user_id = ?
            and `date` between ? and ?
            group by trim(name), category
            order by sum(value) desc
            limit 100;"#,
            user.user_id,
            value1,
            value2,
        )
        .fetch_all(db.as_mut())
        .await?
    } else {
        sqlx::query_as!(
            ReportExpenses,
            r#"SELECT 
                trim(name) as "name", 
                sum(value) as "total: f64", 
                category as "category", 
                count(id) as "count!", 
                min(date) as "min_date", 
                max(date) as "max_date"
            FROM expenses_view ev
            where user_id = ?
            and `date` between ? and ?
            and category = ? 
            group by trim(name), category
            order by sum(value) desc
            limit 100;"#,
            user.user_id,
            value1,
            value2,
            category,
        )
        .fetch_all(db.as_mut())
        .await?
    };

    let categories = if category == Some("Indefinido") || category.is_none() {
        sqlx::query_as!(
            ReportCategoryExpenses,
            r#"SELECT 
                category as "category", 
                round(sum(value), 2) as "total: f64", 
                count(id) as "count!", 
                min(date) as "min_date", 
                max(date) as "max_date"
            FROM expenses_view ev
            where user_id = ?
            and `date` between ? and ?
            group by category
            order by sum(value) desc
            limit 100;"#,
            user.user_id,
            value1,
            value2,
        )
        .fetch_all(db.as_mut())
        .await?
    } else {
        sqlx::query_as!(
            ReportCategoryExpenses,
            r#"SELECT 
                category as "category", 
                round(sum(value), 2) as "total: f64", 
                count(id) as "count!", 
                min(date) as "min_date", 
                max(date) as "max_date"
            FROM expenses_view ev
            where user_id = ?
            and `date` between ? and ?
            and category = ?
            group by category
            order by sum(value) desc
            limit 100;"#,
            user.user_id,
            value1,
            value2,
            category,
        )
        .fetch_all(db.as_mut())
        .await?
    };

    Ok(Template::render(
        "pages/expense/report_expenses",
        json!({
            "expenses": expenses,
            "categories": categories
        }),
    ))
}
