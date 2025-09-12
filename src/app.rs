use crate::components::layout::Layout;
use crate::screens::{AboutPage, ContactPage, HomePage};
use leptos::prelude::*;
use leptos_meta::MetaTags;
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};

#[component]
pub(crate) fn App() -> impl IntoView {
    view! {
        <Layout>
            <Router>
                <main>
                    <Routes fallback=|| "Page not found.".into_view()>
                        <Route path=StaticSegment("") view=HomePage />
                        <Route path=StaticSegment("about") view=AboutPage />
                        <Route path=StaticSegment("contact") view=ContactPage />
                    </Routes>
                </main>
            </Router>
        </Layout>
    }
}

pub(crate) fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}
