use crate::models::User;
use leptos::prelude::*;

#[server(CreateUser)]
pub async fn create_user(username: String) -> Result<User, ServerFnError> {
    let pool = crate::database::get_db_pool();

    match sqlx::query_as::<_, User>(
        "INSERT INTO users (username) VALUES (?) RETURNING id, username",
    )
    .bind(username)
    .fetch_one(pool)
    .await
    {
        Ok(user) => Ok(user),
        Err(e) => {
            eprintln!("Failed to create user: {}", e);
            Err(ServerFnError::ServerError(
                "Failed to create user".to_string(),
            ))
        }
    }
}
