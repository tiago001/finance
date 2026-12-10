use rocket::http::Status;
use rocket::request::{self, FromRequest, Outcome};
use rocket::Request;
use serde::Serialize;

use crate::templating::Template;

/// How the page was requested, taken from the `load-mode` header: "navigate"
/// (the default) renders the full page, anything else only the page fragment.
#[derive(Debug)]
pub struct FetchMode(pub String);

impl FetchMode {
    /// Renders `full_page` on a normal navigation, or only `fragment` when the
    /// page is being loaded into the current one.
    pub fn render<C: Serialize>(
        &self,
        full_page: &'static str,
        fragment: &'static str,
        context: C,
    ) -> Template {
        let name = if self.0 == "navigate" {
            full_page
        } else {
            fragment
        };

        Template::render(name, context)
    }
}

#[derive(Debug)]
pub enum FetchModeError {
    Invalid,
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for FetchMode {
    type Error = FetchModeError;

    async fn from_request(req: &'r Request<'_>) -> request::Outcome<Self, Self::Error> {
        let keys: Vec<_> = req.headers().get("load-mode").collect();
        match keys.len() {
            0 => Outcome::Success(FetchMode("navigate".to_string())),
            1 => Outcome::Success(FetchMode(keys[0].to_string())),
            _ => Outcome::Error((Status::BadRequest, FetchModeError::Invalid)),
        }
    }
}
