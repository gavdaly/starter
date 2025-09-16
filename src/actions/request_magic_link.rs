use crate::models::Session;
use leptos::prelude::*;

#[server]
pub async fn request_magic_link(email: String) -> Result<Session, ServerFnError> {
    use rand;
    use time::{Duration, OffsetDateTime};

    let pool = crate::database::get_db_pool();
    let magic_link_token: i64 = rand::random();
    let expires_at = OffsetDateTime::now_utc() + Duration::hours(1);

    let inserted = sqlx::query_as!(
        Session,
        r#"
            INSERT INTO sessions (user_id, session_token, expires_at)
            SELECT u.id, ?, ?
            FROM users u
            WHERE u.email = ?
            RETURNING
                id            AS "id!: i64",
                user_id       AS "user_id!: i64",
                session_token AS "session_token!: String",
                expires_at    AS "expires_at!: OffsetDateTime",
                created_at    AS "created_at!: OffsetDateTime"
            "#,
        // bind order matches the ? placeholders above
        magic_link_token,
        expires_at,
        email,
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| ServerFnError::ServerError(format!("DB error: {e}")));

    match inserted {
        Ok(Some(session)) => Ok(session),
        Ok(None) => Err(ServerFnError::ServerError("Could not find email!".into())),
        Err(e) => Err(e),
    }
}
