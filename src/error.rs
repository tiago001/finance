use rocket::http::Status;
use rocket::response::{self, Responder};
use rocket::Request;
use rocket_db_pools::sqlx;

/// What a handler can fail with. Return `Result<_, Error>` and use `?`.
#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("the client is not authenticated")]
    Unauthenticated,
    #[error("the record does not exist or belongs to another user")]
    NotFound,
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl Error {
    fn status(&self) -> Status {
        match self {
            Error::Unauthenticated => Status::Unauthorized,
            Error::NotFound => Status::NotFound,
            Error::Database(_) => Status::InternalServerError,
        }
    }
}

impl<'r> Responder<'r, 'static> for Error {
    /// Answers with the status only; database details go to the log, never to
    /// the client.
    fn respond_to(self, req: &'r Request<'_>) -> response::Result<'static> {
        if let Error::Database(_) = self {
            error!("{} {}: {}", req.method(), req.uri().path(), self);
        }

        Err(self.status())
    }
}
