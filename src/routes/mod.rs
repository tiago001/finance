pub mod expenses;
pub mod incomes;
pub mod investments;
pub mod pages;
pub mod settings;
pub mod users;

use rocket::response::Redirect;
use rocket::{Catcher, Route};

/// Every application route. A new handler only has to be added to the
/// `routes()` function of its own module.
pub fn all() -> Vec<Route> {
    [
        pages::routes(),
        users::routes(),
        expenses::routes(),
        incomes::routes(),
        investments::routes(),
        settings::routes(),
    ]
    .concat()
}

pub fn catchers() -> Vec<Catcher> {
    catchers![unauthorized]
}

#[catch(401)]
fn unauthorized() -> Redirect {
    users::redirect_to_login()
}
