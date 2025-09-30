use anyhow::Result;
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};
use std::process::{Command, Stdio};
use std::time::Duration;
use time::OffsetDateTime;
use tokio::time::sleep;

async fn setup_test_db() -> Result<SqlitePool> {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

#[tokio::test]
async fn magic_link_flow_works() -> Result<()> {
    let _ = tracing_subscriber::fmt().with_test_writer().try_init();

    // 1. Setup the database
    let pool = setup_test_db().await?;
    let email = "test@example.com";
    let user = sqlx::query!("INSERT INTO users (email) VALUES (?) RETURNING id", email)
        .fetch_one(&pool)
        .await?;

    // 2. Generate a magic link token
    let magic_token: i64 = rand::random();
    let magic_token_string = magic_token.to_string();
    let expires_at = OffsetDateTime::now_utc() + Duration::from_secs(300);
    sqlx::query!(
        "INSERT INTO sessions (user_id, session_token, expires_at) VALUES (?, ?, ?)",
        user.id,
        magic_token_string,
        expires_at
    )
    .execute(&pool)
    .await?;

    // 3. Start the server
    // let mut server_process = Command::new("target/debug/starter")
    //     .env("RUST_LOG", "info")
    //     .spawn()?;
    // sleep(Duration::from_secs(10)).await; // Wait for the server to start

    sleep(Duration::from_secs(5)).await;

    // 4. Use reqwest to verify the magic link
    let client = reqwest::Client::new();
    let url = format!("http://localhost:3000/verify?token={}", magic_token_string);
    let response = client.get(&url).send().await?;

    // 5. Check for the session cookie
    let session_cookie_header = response
        .headers()
        .get("set-cookie")
        .expect("set-cookie header not found")
        .to_str()?;

    let session_cookie = session_cookie_header
        .split(';')
        .find(|s| s.trim().starts_with("session_id="))
        .expect("session_id cookie not found");

    let session_id = session_cookie
        .split('=')
        .nth(1)
        .expect("session_id value not found");

    assert!(!session_id.is_empty());

    // 6. Verify the session token was rotated in the database
    let old_session = sqlx::query("SELECT 1 FROM sessions WHERE session_token = ?")
        .bind(&magic_token_string)
        .fetch_optional(&pool)
        .await?;
    assert!(old_session.is_none());

    let new_session = sqlx::query("SELECT 1 FROM sessions WHERE session_token = ?")
        .bind(session_id)
        .fetch_optional(&pool)
        .await?;
    assert!(new_session.is_some());

    // 7. Cleanup
    // server_process.kill()?;
    // pool.close().await;

    Ok(())
}
