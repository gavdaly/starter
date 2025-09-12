//! Main library for the Leptos web application.
//! This module contains the frontend code, including the main application component
//! and the hydration function for client-side rendering.

pub(crate) mod app;
pub(crate) mod components;
pub(crate) mod screens;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    #[cfg(target_arch = "wasm32")]
    {
        tracing_wasm::set_as_global_default();
    }
    use crate::app::*;
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
}
