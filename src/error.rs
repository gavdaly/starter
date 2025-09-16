#[cfg(feature = "ssr")]
use axum::response::IntoResponse;

#[cfg(feature = "ssr")]
use leptos::config::errors::LeptosConfigError;

use leptos::prelude::*;

use leptos::server_fn::error::ServerFnError;
use serde::{Deserialize, Serialize};
#[cfg(feature = "ssr")]
use sqlx::migrate::MigrateError;
use std::fmt;

#[derive(Debug, Deserialize, Serialize)]
pub enum AppError {
    ServerFnError(ServerFnError),
    SqlxError(String),
    IoError(String),
    VarError(String),
    ConfigError(String),
    AuthError(String),
    ValidationError(String),
    NotFound,
    Unauthorized,
    Forbidden,
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AppError::ServerFnError(e) => write!(f, "Server Function Error: {e}"),
            AppError::SqlxError(e) => write!(f, "Database Error: {e}"),
            AppError::IoError(e) => write!(f, "I/O Error: {e}"),
            AppError::VarError(e) => write!(f, "Environment Variable Error: {e}"),
            AppError::ConfigError(e) => write!(f, "Configuration Error: {e}"),
            AppError::AuthError(e) => write!(f, "Authentication Error: {e}"),
            AppError::ValidationError(e) => write!(f, "Validation Error: {e}"),
            AppError::NotFound => write!(f, "Not Found"),
            AppError::Unauthorized => write!(f, "Unauthorized"),
            AppError::Forbidden => write!(f, "Forbidden"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<ServerFnError> for AppError {
    fn from(value: ServerFnError) -> Self {
        AppError::ServerFnError(value)
    }
}

#[cfg(feature = "ssr")]
impl From<sqlx::Error> for AppError {
    fn from(value: sqlx::Error) -> Self {
        AppError::SqlxError(value.to_string())
    }
}

#[cfg(feature = "ssr")]
impl From<MigrateError> for AppError {
    fn from(value: MigrateError) -> Self {
        AppError::SqlxError(value.to_string())
    }
}

#[cfg(feature = "ssr")]
impl From<LeptosConfigError> for AppError {
    fn from(value: LeptosConfigError) -> Self {
        AppError::ConfigError(value.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(value: std::io::Error) -> Self {
        AppError::IoError(value.to_string())
    }
}

impl From<std::env::VarError> for AppError {
    fn from(value: std::env::VarError) -> Self {
        AppError::VarError(value.to_string())
    }
}

// Implement conversion from ServerFnError to your AppError
impl FromServerFnError for AppError {
    type Encoder = leptos::server_fn::codec::JsonEncoding;

    fn from_server_fn_error(value: ServerFnErrorErr) -> Self {
        AppError::ServerFnError(value.into())
    }
}

#[cfg(feature = "ssr")]
impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        use axum::Json;
        use http::StatusCode;

        let (status, error_message) = match self {
            AppError::ServerFnError(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
            AppError::SqlxError(e) => (StatusCode::INTERNAL_SERVER_ERROR, e),
            AppError::IoError(e) => (StatusCode::INTERNAL_SERVER_ERROR, e),
            AppError::VarError(e) => (StatusCode::INTERNAL_SERVER_ERROR, e),
            AppError::ConfigError(e) => (StatusCode::INTERNAL_SERVER_ERROR, e),
            AppError::AuthError(e) => (StatusCode::UNAUTHORIZED, e),
            AppError::ValidationError(e) => (StatusCode::BAD_REQUEST, e),
            AppError::NotFound => (StatusCode::NOT_FOUND, "Not Found".to_string()),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized".to_string()),
            AppError::Forbidden => (StatusCode::FORBIDDEN, "Forbidden".to_string()),
        };

        let body = Json(serde_json::json!({
            "error": error_message,
        }));

        (status, body).into_response()
    }
}

pub type Result<T> = core::result::Result<T, AppError>;
