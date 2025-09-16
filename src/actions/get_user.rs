use crate::auth::AuthSession;
use crate::models::User;
use leptos::prelude::*;

#[server(GetUser)]
pub async fn get_user(auth_session: AuthSession) -> Result<Option<User>, ServerFnError> {
    Ok(auth_session.0)
}
