use crate::actions::verify_magic_link::*;
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_query;
use leptos_router::params::Params;
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone, PartialEq, Params)]
pub struct VerifyParams {
    token: Option<String>,
}

#[component]
pub fn VerifyMagicLinkPage() -> impl IntoView {
    let query = use_query::<VerifyParams>();
    let (message, set_message) = signal("Verifying magic link...".to_string());
    let action = ServerAction::<VerifyMagicLink>::new();

    Effect::new(move |_| {
        if let Ok(params) = query.get() {
            if let Some(token) = params.token {
                action.dispatch(VerifyMagicLink { token });
            } else {
                set_message.set("Magic link is missing the token.".to_string());
            }
        } else {
            set_message.set("Magic link is missing the token.".to_string());
        }
    });

    view! {
        <Title text="Verify Magic Link" />
        <h1>"Magic Link Verification"</h1>
        <p>{message}</p>
        <p>{move || action.value().with(|v| v.as_ref().map(|_| "Successfully verified!"))}</p>
    }
}
