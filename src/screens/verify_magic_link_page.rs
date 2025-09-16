use crate::actions::verify_magic_link::*;
use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn VerifyMagicLinkPage() -> impl IntoView {
    let (message, _set_message) = signal("Verifying magic link...".to_string());
    let action = ServerAction::<VerifyMagicLink>::new();

    view! {
        <Title text="Verify Magic Link" />
        <h1>"Magic Link Verification"</h1>
        <ActionForm action>
            <input type="text" />
        </ActionForm>
        <p>{message}</p>
    }
}
