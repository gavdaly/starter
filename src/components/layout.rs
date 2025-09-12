use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Stylesheet};

#[component]
pub fn Layout(children: Children) -> impl IntoView {
    provide_meta_context();
    view! {
        <Stylesheet id="leptos" href="/pkg/starter.css" />

        <header>
            <nav>
                <a href="/">"Home"</a>
                <a href="/about">"About"</a>
                <a href="/contact">"Contact"</a>
            </nav>
        </header>
        <main>{children()}</main>
        <footer>
            <p>"© 2023 My Leptos App"</p>
            <nav>
                <a href="/privacy-policy">"Privacy Policy"</a>
                <a href="/terms-of-service">"Terms of Service"</a>
            </nav>
        </footer>
    }
}
