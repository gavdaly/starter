use crate::models::CurrentUser;
use leptos::prelude::*;

#[server]
pub async fn verify_magic_link(token: String) -> Result<CurrentUser, ServerFnError> {
    use axum::http::header::HeaderValue;
    use time::OffsetDateTime;
    use uuid::Uuid;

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
    .await
    .map_err(|e| ServerFnError::ServerError(format!("DB error: {e}")));

    let user = match row {
        Ok(Some(u)) => u,
        Ok(None) => return Err(ServerFnError::ServerError("Unauthorized".into())),
        Err(e) => return Err(e),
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

    Ok(user)
}
