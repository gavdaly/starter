use crate::actions::verify_magic_link::*;
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_navigate;

#[component]
pub fn VerifyMagicLinkPage() -> impl IntoView {
    let navigate = use_navigate();
    let (message, set_message) = signal("Verifying magic link...".to_string());
    let action = ServerAction::<VerifyMagicLink>::new();

    view! {
        <Title text="Verify Magic Link" />
        <h1>"Magic Link Verification"</h1>
        <p>{message}</p>
    }
}
