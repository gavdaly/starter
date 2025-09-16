use serde::{Deserialize, Serialize};

use crate::error::{AppError, Result};
use crate::models::CurrentUser;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;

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

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self> {
        let jar: SignedCookieJar<Key> = SignedCookieJar::from_request_parts(parts, state)
            .await
            .map_err(|e| AppError::AuthError(format!("Failed to get cookie jar: {e}")))?;

        let user = if let Some(c) = jar.get("session_id") {
            CurrentUser::get_from_session(c.value()).await
        } else {
            None
        };

        Ok(AuthSession(user))
    }
}
