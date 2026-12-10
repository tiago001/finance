use rocket::form::Form;
use rocket::http::{Cookie, CookieJar};
use rocket::request::FlashMessage;
use rocket::response::{Flash, Redirect};
use rocket::Route;
use rocket_db_pools::{sqlx, Connection};
use serde_json::json;
use time::{OffsetDateTime, PrimitiveDateTime};

use crate::db::Logs;
use crate::guards::auth::{end_session, start_session};
use crate::guards::{AuthenticatedUser, UnauthenticatedUser};
use crate::error::Error;
use crate::password;
use crate::repositories::users;
use crate::templating::Template;

pub fn routes() -> Vec<Route> {
    routes![
        create_account,
        verify_account,
        logout,
        login,
        login_logged_user,
        register,
        register_logged_user,
    ]
}

pub fn redirect_to_login() -> Redirect {
    Redirect::to("/login")
}

#[post("/logout")]
pub async fn logout(cookies: &CookieJar<'_>) -> Flash<Redirect> {
    end_session(cookies);
    Flash::success(Redirect::to("/login"), "Logged out succesfully!")
}

fn login_error(cookies: &CookieJar<'_>, email: Option<String>) -> Flash<Redirect> {
    if let Some(e) = email {
        cookies.add(Cookie::build(("login_email", e)).build());
    }
    Flash::error(Redirect::to("/login"), "Incorrect email or password")
}

fn register_error(cookies: &CookieJar<'_>, email: Option<&str>, name: Option<&str>, msg: &str) -> Flash<Redirect> {
    if let Some(e) = email {
        cookies.add(Cookie::build(("register_email", e.to_string())).build());
    }
    if let Some(n) = name {
        cookies.add(Cookie::build(("register_name", n.to_string())).build());
    }
    Flash::error(Redirect::to("/register"), msg.to_string())
}

/// Reads a form value saved by `login_error`/`register_error` and removes it,
/// so it refills the form only once.
fn take_cookie(cookies: &CookieJar<'_>, name: &'static str) -> String {
    let value = cookies
        .get(name)
        .map(|c| c.value().to_string())
        .unwrap_or_default();
    cookies.remove(name);

    value
}

#[derive(FromForm)]
pub struct InfoLogin {
    pub email: String,
    pub password: String,
    pub name: Option<String>,
}

#[post("/createaccount", data = "<user_form>")]
pub async fn create_account(
    mut db: Connection<Logs>,
    cookies: &CookieJar<'_>,
    user_form: Form<InfoLogin>,
) -> Result<Flash<Redirect>, Error> {
    let user = user_form.into_inner();

    if user.email.is_empty() || user.password.is_empty() || user.name.is_none() {
        return Ok(register_error(cookies, Some(&user.email), user.name.as_deref(), "Please enter a valid email and password"));
    }

    let stored_user = users::find_by_email(db.as_mut(), &user.email).await?;

    if stored_user.is_some() {
        return Ok(register_error(cookies, Some(&user.email), user.name.as_deref(), "User already registered"));
    }

    let hash = match password::hash(&user.password) {
        Ok(result) => result,
        Err(_) => {
            return Ok(register_error(cookies, Some(&user.email), user.name.as_deref(), "Issue creating account"));
        }
    };

    sqlx::query!(
        "INSERT INTO users (email, password, name) VALUES(?, ?, ?)",
        user.email,
        hash,
        user.name
    )
    .execute(db.as_mut())
    .await?;

    Ok(Flash::success(Redirect::to("/login"), "Account created succesfully!"))
}

#[post("/verifyaccount", data = "<user_form>")]
pub async fn verify_account(
    mut db: Connection<Logs>,
    cookies: &CookieJar<'_>,
    user_form: Form<InfoLogin>,
) -> Result<Flash<Redirect>, Error> {
    let user = user_form.into_inner();

    let stored_user = users::find_by_email(db.as_mut(), &user.email).await?;

    let stored_hash = stored_user.as_ref().map(|u| u.password.as_str());
    let is_password_correct = password::verify(stored_hash, &user.password);

    let stored_user = match stored_user {
        Some(stored_user) if is_password_correct => stored_user,
        _ => return Ok(login_error(cookies, Some(user.email))),
    };

    let now = OffsetDateTime::now_utc();

    sqlx::query!(
        "INSERT INTO login_history (user_id, `date`) VALUES(?, ?);",
        stored_user.id,
        PrimitiveDateTime::new(now.date(), now.time())
    )
    .execute(db.as_mut())
    .await?;

    start_session(cookies, stored_user.id, stored_user.name);
    Ok(Flash::success(Redirect::to("/"), "Logged in succesfully!"))
}

#[get("/login")]
pub async fn login(flash: Option<FlashMessage<'_>>, _user: UnauthenticatedUser, cookies: &CookieJar<'_>) -> Template {
    let email = take_cookie(cookies, "login_email");

    Template::render(
        "login",
        json!({"message": flash.map(FlashMessage::into_inner), "email": email}),
    )
}

#[get("/login", rank = 2)]
pub async fn login_logged_user(_user: AuthenticatedUser) -> Redirect {
    Redirect::to("/")
}

#[get("/register")]
pub async fn register(flash: Option<FlashMessage<'_>>, _user: UnauthenticatedUser, cookies: &CookieJar<'_>) -> Template {
    let email = take_cookie(cookies, "register_email");

    let name = take_cookie(cookies, "register_name");

    Template::render(
        "register",
        json!({
            "message": flash.map(FlashMessage::into_inner),
            "email": email,
            "name": name
        }),
    )
}

#[get("/register", rank = 2)]
pub async fn register_logged_user(_user: AuthenticatedUser) -> Redirect {
    Redirect::to("/")
}
