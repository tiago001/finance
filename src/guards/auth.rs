use std::ops::Add;

use rocket::http::{Cookie, CookieJar, Status};
use rocket::request::{FromRequest, Outcome};
use rocket::Request;
use time::{Duration, OffsetDateTime};

use crate::error::Error;

pub struct AuthenticatedUser {
    pub user_id: i64,
    pub name: String,
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for AuthenticatedUser {
    type Error = anyhow::Error;

    async fn from_request(req: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        let cookies = req.cookies();
        let user_id_cookie = match get_user_id_cookie(cookies) {
            Some(result) => result,
            None => {
                return Outcome::Error((Status::Unauthorized, Error::UnauthenticatedError.into()))
            }
        };

        let logged_in_user_id = match user_id_cookie.value().parse::<i64>() {
            Ok(result) => result,
            Err(err) => return Outcome::Error((Status::Unauthorized, err.into())),
        };

        let logged_in_username = match get_user_name_cookie(cookies) {
            Some(result) => result,
            None => {
                return Outcome::Error((Status::Unauthorized, Error::UnauthenticatedError.into()))
            }
        };

        return Outcome::Success(AuthenticatedUser {
            user_id: logged_in_user_id,
            name: logged_in_username.value().to_string(),
        });
    }
}

pub struct UnauthenticatedUser {}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for UnauthenticatedUser {
    type Error = anyhow::Error;

    async fn from_request(req: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        let cookies = req.cookies();
        match get_user_id_cookie(cookies) {
            Some(..) => return Outcome::Forward(Status::PermanentRedirect),
            None => return Outcome::Success(UnauthenticatedUser {}),
        };
    }
}

fn get_user_id_cookie<'a>(cookies: &'a CookieJar) -> Option<Cookie<'a>> {
    cookies.get_private("user_id")
}

pub(crate) fn set_user_id_cookie(cookies: &CookieJar, user_id: i64) {
    let now = OffsetDateTime::now_utc().add(Duration::hours(48));
    if cfg!(not(debug_assertions)) {
        cookies.add_private(
            Cookie::build(("user_id", user_id.to_string()))
                .expires(now)
                .secure(true)
                .build(),
        );
    } else {
        cookies.add_private(
            Cookie::build(("user_id", user_id.to_string()))
                .expires(now)
                .build(),
        ); // For testing
    }
}

pub(crate) fn remove_user_id_cookie(cookies: &CookieJar) {
    cookies.remove_private(Cookie::from("user_id"));
}

fn get_user_name_cookie<'a>(cookies: &'a CookieJar) -> Option<Cookie<'a>> {
    cookies.get_private("name")
}

pub(crate) fn set_user_name_cookie(cookies: &CookieJar, name: String) {
    let now = OffsetDateTime::now_utc().add(Duration::hours(48));
    if cfg!(not(debug_assertions)) {
        cookies.add_private(
            Cookie::build(("name", name.to_string()))
                .expires(now)
                .secure(true)
                .build(),
        );
    } else {
        cookies.add_private(
            Cookie::build(("name", name.to_string()))
                .expires(now)
                .build(),
        ); // For testing
    }
}

pub(crate) fn remove_user_name_cookie(cookies: &CookieJar) {
    cookies.remove_private(Cookie::from("name"));
}
