use reqwest::StatusCode;

#[derive(Debug)]
pub enum PeteError {
    Connection,
    ModelNotFound,
    Timeout,
    Database,
    Initialization,
}

impl From<reqwest::Error> for PeteError {
    fn from(err: reqwest::Error) -> Self {
        if err.is_timeout() {
            Self::Timeout
        } else if err.status() == Some(StatusCode::NOT_FOUND) {
            Self::ModelNotFound
        } else {
            Self::Connection
        }
    }
}

impl From<rusqlite::Error> for PeteError {
    fn from(_: rusqlite::Error) -> Self {
        Self::Database
    }
}
