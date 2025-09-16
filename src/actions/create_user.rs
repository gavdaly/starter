use crate::error::{AppError, Result};
use crate::models::User;
use leptos::prelude::*;

#[server]
pub async fn create_user(email: String) -> Result<User> {
    let pool = crate::database::get_db_pool();

    sqlx::query_as!(
        User,
        "INSERT INTO users (email) VALUES (?) RETURNING id, email",
        email
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::SqlxError(e.to_string()))
}
