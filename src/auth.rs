use serde::{Deserialize, Serialize};

#[cfg(feature = "ssr")]
use {
    crate::database::get_db_pool,
    crate::models::{Session, User},
    axum::extract::FromRequestParts,
    axum::http::request::Parts,
    axum_extra::extract::cookie::CookieJar,
    leptos::prelude::*,
    time::OffsetDateTime,
};

#[cfg(feature = "ssr")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthSession(pub Option<User>);

#[cfg(feature = "ssr")]
impl<S> FromRequestParts<S> for AuthSession
where
    S: Send + Sync,
{
    type Rejection = ServerFnError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let pool = get_db_pool();
        let Some(session_token) = CookieJar::get("session_id") else {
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
