use crate::error::Result;
use crate::models::CurrentUser;
use leptos::prelude::*;

#[server]
pub async fn get_user() -> Result<Option<CurrentUser>> {
    Ok(None)
}
