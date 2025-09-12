//! Main server-side entry point for the Leptos web application.
//! This module handles the server-side rendering (SSR) and API routing
//! using Axum, and initializes tracing for structured logging.

#[cfg(feature = "ssr")]
mod app;

#[cfg(feature = "ssr")]
use {
    axum::Router,
    leptos::prelude::*,
    leptos_axum::{generate_route_list, LeptosRoutes},
    starter::app::*,
    tracing::{error, info},
    tracing_subscriber::prelude::*,
};

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let Ok(conf) = get_configuration(None) else {
        error!("Failed to get configuration");
        std::process::exit(-1)
    };
    let addr = conf.leptos_options.site_addr;
    let leptos_options = conf.leptos_options;

    let routes = generate_route_list(App);

    let app = Router::new()
        .leptos_routes(&leptos_options, routes, {
            let leptos_options = leptos_options.clone();
            move || shell(leptos_options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(leptos_options);

    info!("listening on http://{addr}");
    let Ok(listener) = tokio::net::TcpListener::bind(&addr).await else {
        error!("Failed to bind to address: {addr}");
        std::process::exit(-2)
    };
    let Ok(_) = axum::serve(listener, app.into_make_service()).await else {
        error!("Failed to start Axum server");
        std::process::exit(-3)
    };
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // no client-side main function
    // unless we want this to work with e.g., Trunk for pure client-side testing
    // see lib.rs for hydration function instead
}
