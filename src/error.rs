use rocket::http::Status;
use rocket::response::{self, Responder};
use rocket::Request;
use rocket_db_pools::sqlx::{self, mysql::MySqlDatabaseError};

/// MySQL errors caused by the value that was sent, not by the server.
const INVALID_VALUE_CODES: [u16; 6] = [
    1264, // number out of range
    1292, // invalid date, number...
    1366, // value of the wrong type
    1406, // text too long
    1452, // points to a record that does not exist
    1525, // invalid date in a comparison
];

/// What a handler can fail with. Return `Result<_, Error>` and use `?`.
#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("the client is not authenticated")]
    Unauthenticated,
    #[error("the record does not exist or belongs to another user")]
    NotFound,
    #[error("invalid input: {0}")]
    InvalidInput(&'static str),
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl Error {
    fn status(&self) -> Status {
        match self {
            Error::Unauthenticated => Status::Unauthorized,
            Error::NotFound => Status::NotFound,
            Error::InvalidInput(_) => Status::BadRequest,
            Error::Database(e) if is_invalid_value(e) => Status::BadRequest,
            Error::Database(_) => Status::InternalServerError,
        }
    }
}

fn is_invalid_value(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|e| e.try_downcast_ref::<MySqlDatabaseError>())
        .is_some_and(|e| INVALID_VALUE_CODES.contains(&e.number()))
}

impl<'r> Responder<'r, 'static> for Error {
    /// Answers with the status only; database details go to the log, never to
    /// the client.
    fn respond_to(self, req: &'r Request<'_>) -> response::Result<'static> {
        let status = self.status();

        if let Error::Database(_) | Error::InvalidInput(_) = self {
            let (method, path) = (req.method(), req.uri().path());
            if status == Status::BadRequest {
                warn!("{} {}: {}", method, path, self);
            } else {
                error!("{} {}: {}", method, path, self);
            }
        }

        Err(status)
    }
}
