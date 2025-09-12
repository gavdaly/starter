use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn AboutPage() -> impl IntoView {
    view! {
        <Title text="About Us" />
        <h1>"About Us"</h1>
        <p>"This is the about page."</p>
    }
}
