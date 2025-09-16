use super::components::layout::Layout;
use super::screens::AboutPage;
use super::screens::ContactPage;
use super::screens::HallOfFame;
use super::screens::HomePage;
use super::screens::PrivacyPolicy;
use super::screens::SecurityPolicy;
use super::screens::TermsOfService;
use crate::screens::VerifyMagicLinkPage;
use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};

#[cfg(feature = "ssr")]
use leptos_meta::MetaTags;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Layout>
            <Router>
                <main>
                    <Routes fallback=|| "Page not found.".into_view()>
                        <Route path=StaticSegment("verify") view=VerifyMagicLinkPage />
                        <Route path=StaticSegment("") view=HomePage />
                        <Route path=StaticSegment("about") view=AboutPage />
                        <Route path=StaticSegment("contact") view=ContactPage />
                        <Route path=StaticSegment("privacy-policy") view=PrivacyPolicy />
                        <Route path=StaticSegment("terms-of-service") view=TermsOfService />
                        <Route path=StaticSegment("security/hall-of-fame") view=HallOfFame />
                        <Route path=StaticSegment("security/policy") view=SecurityPolicy />
                    </Routes>
                </main>
            </Router>
        </Layout>
    }
}

#[cfg(feature = "ssr")]
pub fn shell(options: LeptosOptions) -> impl IntoView {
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
