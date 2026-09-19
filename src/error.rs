use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use tracing::error;

#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    Import(String),
    Mapping(String),
    NotFound { code: &'static str, message: String },
    Database(rusqlite::Error),
    Task(tokio::task::JoinError),
}

impl std::fmt::Display for AppError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BadRequest(message)
            | Self::Import(message)
            | Self::Mapping(message)
            | Self::NotFound { message, .. } => formatter.write_str(message),
            Self::Database(error) => write!(formatter, "database error: {error}"),
            Self::Task(error) => write!(formatter, "database task error: {error}"),
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Database(error) => Some(error),
            Self::Task(error) => Some(error),
            Self::BadRequest(_) | Self::Import(_) | Self::Mapping(_) | Self::NotFound { .. } => {
                None
            }
        }
    }
}

impl AppError {
    pub fn word_not_found(word: &str) -> Self {
        Self::NotFound {
            code: "word_not_found",
            message: format!("No VocabNav entry was found for “{word}”."),
        }
    }

    pub fn sense_not_found(sense_id: &str) -> Self {
        Self::NotFound {
            code: "sense_not_found",
            message: format!("No VocabNav sense was found for “{sense_id}”."),
        }
    }

    pub fn category_not_found(category_id: &str) -> Self {
        Self::NotFound {
            code: "category_not_found",
            message: format!("No VocabNav category was found for “{category_id}”."),
        }
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Database(value)
    }
}

impl From<tokio::task::JoinError> for AppError {
    fn from(value: tokio::task::JoinError) -> Self {
        Self::Task(value)
    }
}

#[derive(Serialize)]
struct ErrorEnvelope {
    error: ErrorBody,
}

#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
    message: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, "bad_request", message),
            Self::Import(message) => {
                error!(%message, "lexical import failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "import_error",
                    "VocabNav could not import the lexical data.".to_owned(),
                )
            }
            Self::Mapping(message) => {
                error!(%message, "mapping pipeline failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "mapping_error",
                    "VocabNav could not complete the mapping operation.".to_owned(),
                )
            }
            Self::NotFound { code, message } => (StatusCode::NOT_FOUND, code, message),
            Self::Database(err) => {
                error!(error = %err, "database operation failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "VocabNav could not read its data.".to_owned(),
                )
            }
            Self::Task(err) => {
                error!(error = %err, "blocking database task failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "VocabNav could not complete the request.".to_owned(),
                )
            }
        };

        (
            status,
            Json(ErrorEnvelope {
                error: ErrorBody { code, message },
            }),
        )
            .into_response()
    }
}
