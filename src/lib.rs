#[macro_use]
extern crate rocket;

pub mod db;
pub mod error;
pub mod guards;
pub mod jobs;
pub mod password;
pub mod repositories;
pub mod routes;
pub mod templating;
