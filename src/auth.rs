use serde::{Deserialize, Serialize};

use {
    crate::database::get_db_pool,
    crate::models::{Session, User},
    axum::extract::FromRequestParts,
    axum::http::request::Parts,
    axum_extra::extract::cookie::CookieJar,
    leptos::prelude::*,
    time::OffsetDateTime,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthSession(pub Option<User>);

impl<S> FromRequestParts<S> for AuthSession
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
        cookie_jar: CookieJar,
    ) -> Result<Self, Self::Rejection> {
        let pool = get_db_pool();
        let Some(session_token) = cookie_jar.get("session_id") else {
            return Ok(AuthSession(None));
        };

        let session_token = session_token.value();

        let Ok(session) = sqlx::query_as::<_, Session>(
            "SELECT id, user_id, session_token, expires_at, created_at FROM sessions WHERE session_token = ? AND expires_at > ?",
        )
        .bind(session_token)
        .bind(OffsetDateTime::now_utc())
        .fetch_one(pool)
        .await else {
            return Ok(AuthSession(None))
        };

        let Ok(user) = sqlx::query_as::<_, User>("SELECT id, username FROM users WHERE id = ?")
            .bind(session.user_id)
            .fetch_optional(pool)
            .await
        else {
            return Ok(AuthSession(None));
        };

        Ok(AuthSession(user))
    }
}

#[cfg(feature = "ssr")]
pub struct AppError(pub ServerFnError);

#[cfg(feature = "ssr")]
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
