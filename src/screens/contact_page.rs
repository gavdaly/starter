use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn ContactPage() -> impl IntoView {
    view! {
        <Title text="Contact Us" />
        <h1>"Contact Us"</h1>
        <p>"This is the contact page."</p>
    }
}
