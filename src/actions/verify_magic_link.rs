use crate::models::{Session, User};
use leptos::prelude::*;
use time::OffsetDateTime;
use uuid::Uuid;

#[server(VerifyMagicLink)]
pub async fn verify_magic_link(token: String) -> Result<User, ServerFnError> {
    let pool = crate::database::get_db_pool();
    let new_session_token = Uuid::new_v4().to_string();
    let new_expires_at = OffsetDateTime::now_utc() + time::Duration::days(30);

    let Ok(session) = sqlx::query_as::<_, Session>(
        "SELECT id, user_id, session_token, expires_at, created_at FROM sessions WHERE session_token = $1 AND expires_at > $2")
    .bind(token.clone()).bind( OffsetDateTime::now_utc())
    .fetch_one(pool)
    .await else {
        return Err(ServerFnError::ServerError(format!("Unauthorized")));
    };

    let Ok(user) = sqlx::query_as::<_, User>("SELECT id, username FROM users WHERE id = $1")
        .bind(session.user_id)
        .fetch_one(pool)
        .await
    else {
        return Err(ServerFnError::ServerError(format!("Could not find User")));
    };

    // Invalidate the magic link token by setting its expiration to now
    sqlx::query!("DELETE FROM sessions WHERE id = $1", session.id)
        .execute(pool)
        .await?;

    sqlx::query!(
        "INSERT INTO sessions (user_id, session_token, expires_at) VALUES ($1, $2, $3)",
        user.id,
        new_session_token,
        new_expires_at
    )
    .execute(pool)
    .await;

    let cookie = axum::http::header::HeaderValue::from_str(&format!(
        "session_id={}; Path=/; HttpOnly",
        new_session_token
    ))
    .unwrap();

    use_context::<leptos_axum::ResponseOptions>()
        .unwrap()
        .insert_header(axum::http::header::SET_COOKIE, cookie);

    Ok(user)
}
