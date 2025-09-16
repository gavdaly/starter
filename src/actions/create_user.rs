use crate::models::User;
use leptos::prelude::*;

#[server(CreateUser)]
pub async fn create_user(email: String) -> Result<User, ServerFnError> {
    let pool = crate::database::get_db_pool();

    sqlx::query_as!(
        User,
        "INSERT INTO users (email) VALUES (?) RETURNING id, email",
        email
    )
    .fetch_one(pool)
    .await
    .map_err(|_e| ServerFnError::ServerError(format!("Error Creating User!")))
}
