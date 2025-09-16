//! Main library for the Leptos web application.
//! This module contains the frontend code, including the main application component
//! and the hydration function for client-side rendering.

pub mod actions;
pub mod app;
pub mod components;
pub mod screens;

#[cfg(feature = "ssr")]
pub mod auth;

#[cfg(feature = "ssr")]
pub mod database;

#[cfg(feature = "ssr")]
pub mod models;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::app::*;

    tracing_wasm::set_as_global_default();
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
}
