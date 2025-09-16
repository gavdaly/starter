//! Main server-side entry point for the Leptos web application.
//! This module handles the server-side rendering (SSR) and API routing
//! using Axum, and initializes tracing for structured logging.

mod auth;
#[cfg(feature = "ssr")]
mod database;
#[cfg(feature = "ssr")]
mod handlers;
#[cfg(feature = "ssr")]
mod models;

#[cfg(feature = "ssr")]
use {
    crate::database::init_db_pool,
    axum::{
        body::Body, extract::FromRef, extract::State, http::Request, response::IntoResponse,
        routing::post, Router,
    },
    axum_extra::extract::cookie::{Key, SignedCookieJar},
    leptos::prelude::*,
    leptos_axum::{handle_server_fns_with_context, LeptosRoutes},
    rand::Rng,
    starter::app::{shell, App},
    tracing::{error, info},
    tracing_subscriber::prelude::*,
};

#[cfg(feature = "ssr")]
#[derive(Clone, Debug)]
pub struct AppState {
    pub leptos_options: LeptosOptions,
    pub session_key: Key,
}

#[cfg(feature = "ssr")]
impl FromRef<AppState> for LeptosOptions {
    fn from_ref(app_state: &AppState) -> LeptosOptions {
        app_state.leptos_options.clone()
    }
}

#[cfg(feature = "ssr")]
impl FromRef<AppState> for Key {
    fn from_ref(app_state: &AppState) -> Key {
        app_state.session_key.clone()
    }
}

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

    let _ = init_db_pool().await;

    let session_key = std::env::var("SESSION_SECRET")
        .map(|secret| Key::from(secret.as_bytes()))
        .unwrap_or_else(|_| {
            let mut rng = rand::thread_rng();
            let secret: [u8; 64] = rng.gen();
            Key::from(secret)
        });

    let app_state = AppState {
        leptos_options: leptos_options.clone(),
        session_key: session_key.clone(),
    };

    // Inside main.rs, within the #[cfg(feature = "ssr")] block
    async fn server_fn_handler(
        State(app_state): State<AppState>,
        req: Request<Body>,
    ) -> impl IntoResponse {
        handle_server_fns_with_context(
            move || {
                provide_context(app_state.leptos_options.clone());
            },
            req,
        )
        .await
    }

    // build our application with a route
    let app = Router::new()
        .route("/api/{*fn_name}", post(server_fn_handler))
        .leptos_routes(
            &app_state,
            leptos_axum::generate_route_list(App),
            move || shell(leptos_options.clone()),
        )
        .fallback(leptos_axum::file_and_error_handler::<AppState, _>(
            move |leptos_options| shell(leptos_options),
        ))
        .with_state(app_state)
        .layer(SignedCookieJar::middleware(session_key));

    info!("listening on http://{addr}");
    let Ok(listener) = tokio::net::TcpListener::bind(&addr).await else {
        error!("Failed to bind to address: {addr}");
        std::process::exit(-2)
    };
    let Ok(_) = axum::serve(listener, app).await else {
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
