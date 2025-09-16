use crate::actions::request_magic_link::RequestMagicLink;
use leptos::prelude::*;

#[component]
pub fn AuthPage() -> impl IntoView {
    let action = ServerAction::<RequestMagicLink>::new();

    view! {
        <ActionForm action>
            <input
                type="email"
                placeholder="Your email"            />
            <button type="submit">"Send Magic Link"</button>
        </ActionForm>
    }
}
