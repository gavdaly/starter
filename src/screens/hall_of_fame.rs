use leptos::prelude::*;

#[component]
pub fn HallOfFame() -> impl IntoView {
    view! {
        <h1>"Security Hall of Fame"</h1>
        <p>
            "We appreciate the efforts of security researchers who help us keep our systems safe."
        </p>
        <ul>
            <li>"[Researcher Name 1] - [Vulnerability Found]"</li>
            <li>"[Researcher Name 2] - [Vulnerability Found]"</li>
        </ul>
    }
}
