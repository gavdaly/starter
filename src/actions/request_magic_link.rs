use crate::models::User;
use leptos::prelude::*;
use rand;
use time::{Duration, OffsetDateTime};

#[server(RequestMagicLink)]
pub async fn request_magic_link(email: String) -> Result<(), ServerFnError> {
    let pool = crate::database::get_db_pool();
    let magic_link_token: i64 = rand::random();
    let expires_at = OffsetDateTime::now_utc() + Duration::hours(1);

    let Ok(user) = sqlx::query_as::<_, User>("SELECT id, email FROM users WHERE email = ?")
        .bind(email.clone())
        .fetch_one(pool)
        .await
    else {
        return Err(ServerFnError::ServerError(format!("Could not find email!")));
    };

    let Ok(_) = sqlx::query!(
        "INSERT INTO sessions (user_id, session_token, expires_at) VALUES (?, ?, ?)",
        user.id,
        magic_link_token,
        expires_at
    )
    .execute(pool)
    .await
    else {
        return Err(ServerFnError::ServerError(format!(
            "Failed to create magic link session"
        )));
    };

    println!(
        "Magic link for {}: /api/auth-verify?token={}",
        email, magic_link_token
    );
    Ok(())
}
