use serde::{Deserialize, Serialize};

use crate::models::CurrentUser;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use leptos::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthSession(pub Option<CurrentUser>);

// auth.rs
use axum::extract::FromRef;
use axum_extra::extract::cookie::{Key, SignedCookieJar};

impl<S> FromRequestParts<S> for AuthSession
where
    S: Send + Sync,
    Key: FromRef<S>,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let jar: SignedCookieJar<Key> = SignedCookieJar::from_request_parts(parts, state)
            .await
            .unwrap();

        let user = if let Some(c) = jar.get("session_id") {
            CurrentUser::get_from_session(c.value()).await
        } else {
            None
        };

        Ok(AuthSession(user))
    }
}

pub struct AppError(pub ServerFnError);

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let msg = match self.0 {
            ServerFnError::ServerError(e) => e,
            ServerFnError::Deserialization(e) => format!("Deserialization error: {e}"),
            ServerFnError::Serialization(e) => format!("Serialization error: {e}"),
            ServerFnError::Args(e) => format!("Arguments error: {e}"),
            ServerFnError::MissingArg(e) => format!("Missing argument: {e}"),
            ServerFnError::Request(e) => format!("Request error: {e}"),
            ServerFnError::Response(e) => format!("Response error: {e}"),
            _ => "Unknown server function error".to_string(),
        };
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR, msg).into_response()
    }
}
