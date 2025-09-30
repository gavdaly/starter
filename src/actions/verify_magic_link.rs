use crate::error::{AppError, Result};
use crate::models::CurrentUser;
use leptos::prelude::*;
use tracing::info;

#[server]
pub async fn verify_magic_link(token: String) -> Result<CurrentUser> {
    use axum::http::header::HeaderValue;
    use time::OffsetDateTime;
    use uuid::Uuid;

    info!("Verifying magic link with token: {}", token);

    let pool = crate::database::get_db_pool();
    let new_session_token = Uuid::new_v4().to_string();
    let new_expires_at = OffsetDateTime::now_utc() + time::Duration::days(30);
    let now = OffsetDateTime::now_utc();

    // Rotate the session *in place* and return the CurrentUser in one round-trip.
    let row = sqlx::query_as!(
        CurrentUser,
        r#"
        UPDATE sessions
        SET
            session_token = ?1,
            expires_at    = ?2,
            created_at    = CURRENT_TIMESTAMP
        WHERE session_token = ?3
          AND expires_at   > ?4
          AND EXISTS (SELECT 1 FROM users u WHERE u.id = sessions.user_id)
        RETURNING
            -- Pull user fields via scalar subqueries
            (SELECT u.id    FROM users u WHERE u.id = sessions.user_id) AS "id!: i64",
            (SELECT u.email FROM users u WHERE u.id = sessions.user_id) AS "email!: String",
            session_token   AS "session_token!: String",
            expires_at      AS "session_expires_at!: OffsetDateTime"
        "#,
        new_session_token,
        new_expires_at,
        token,
        now,
    )
    .fetch_optional(pool)
    .await?;

    let user = match row {
        Some(u) => {
            info!("Found user: {:?}", u);
            u
        }
        None => {
            info!("User not found for token: {}", token);
            return Err(AppError::Unauthorized);
        }
    };

    // Set cookie for the rotated session
    let cookie = HeaderValue::from_str(&format!(
        "session_id={}; Path=/; HttpOnly; SameSite=Lax",
        user.session_token
    ))
    .unwrap();

    use_context::<leptos_axum::ResponseOptions>()
        .unwrap()
        .insert_header(axum::http::header::SET_COOKIE, cookie);

    info!("Successfully verified magic link and set cookie.");

    Ok(user)
}
