use leptos::prelude::*;

#[component]
pub fn SecurityPolicy() -> impl IntoView {
    view! {
        <h1>"Security Policy"</h1>
        <p>"Our commitment to security and how we handle vulnerabilities."</p>
        <h2>"Reporting a Vulnerability"</h2>
        <p>
            "If you believe you have found a security vulnerability, please report it to us via [your-security-email@example.com]."
        </p>
        <h2>"Our Policy"</h2>
        <p>"We take security seriously and will investigate all reported vulnerabilities."</p>
    }
}
