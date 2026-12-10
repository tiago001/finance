use rocket::http::{Cookie, CookieJar, Status};
use rocket::request::{FromRequest, Outcome};
use rocket::Request;
use time::{Duration, OffsetDateTime};

use crate::error::Error;

const USER_ID_COOKIE: &str = "user_id";
const USER_NAME_COOKIE: &str = "name";
const SESSION_DURATION: Duration = Duration::hours(48);

pub struct AuthenticatedUser {
    pub user_id: i64,
    pub name: String,
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for AuthenticatedUser {
    type Error = anyhow::Error;

    async fn from_request(req: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        let cookies = req.cookies();
        let user_id_cookie = match cookies.get_private(USER_ID_COOKIE) {
            Some(result) => result,
            None => {
                return Outcome::Error((Status::Unauthorized, Error::Unauthenticated.into()))
            }
        };

        let logged_in_user_id = match user_id_cookie.value().parse::<i64>() {
            Ok(result) => result,
            Err(err) => return Outcome::Error((Status::Unauthorized, err.into())),
        };

        let logged_in_username = match cookies.get_private(USER_NAME_COOKIE) {
            Some(result) => result,
            None => {
                return Outcome::Error((Status::Unauthorized, Error::Unauthenticated.into()))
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
        match cookies.get_private(USER_ID_COOKIE) {
            Some(..) => return Outcome::Forward(Status::PermanentRedirect),
            None => return Outcome::Success(UnauthenticatedUser {}),
        };
    }
}

/// Logs the user in by setting the encrypted session cookies.
pub(crate) fn start_session(cookies: &CookieJar, user_id: i64, name: String) {
    cookies.add_private(session_cookie(USER_ID_COOKIE, user_id.to_string()));
    cookies.add_private(session_cookie(USER_NAME_COOKIE, name));
}

pub(crate) fn end_session(cookies: &CookieJar) {
    cookies.remove_private(USER_ID_COOKIE);
    cookies.remove_private(USER_NAME_COOKIE);
}

fn session_cookie(name: &'static str, value: String) -> Cookie<'static> {
    let mut cookie = Cookie::build((name, value))
        .expires(OffsetDateTime::now_utc() + SESSION_DURATION)
        .build();

    // Debug builds run on plain http, where a secure cookie would not be sent
    if cfg!(not(debug_assertions)) {
        cookie.set_secure(true);
    }

    cookie
}
