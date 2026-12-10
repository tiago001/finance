use serde::{Serialize, Deserialize};
use rocket::FromForm;

#[derive(Debug, Deserialize, Serialize, FromForm)]
pub struct Users {
    pub id: i64,
    pub email: String,
    /// Argon2 hash. Never serialized, so it cannot reach a response.
    #[serde(skip_serializing)]
    pub password: String,
    pub name: String,
}

impl Default for Users {
    fn default() -> Users {
        Users {
            id: 0,
            email: "".to_string(),
            password: "".to_string(),
            name: "".to_string()
        }
    }
}