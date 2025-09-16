use crate::models::CurrentUser;
use leptos::prelude::*;

#[server(GetUser)]
pub async fn get_user() -> Result<Option<CurrentUser>, ServerFnError> {
    Ok(None)
}
