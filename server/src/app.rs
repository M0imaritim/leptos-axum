use axum::{Router, routing::get};
use axum::extract::FromRef;
use anyhow::Result;
use sqlx::PgPool;
use std::sync::Arc;

use app::*;
use leptos::prelude::*;
use leptos::prelude::LeptosOptions;
use leptos::config::get_configuration;
use leptos_axum::{generate_route_list, LeptosRoutes};
use tower_http::{trace::TraceLayer, compression::CompressionLayer, cors::{Any, CorsLayer}};
use tower_http::services::ServeDir;

use crate::{config::Config, routes, utils::JwtManager};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    pub jwt_manager: JwtManager,
    pub leptos: LeptosOptions,
}

pub async fn create_app(pool: PgPool, config: Config) -> Result<Router> {
    // JWT
    let jwt_manager = JwtManager::new(&config.jwt_secret, config.jwt_expiry_hours);

    // Leptos config
    let conf = get_configuration(None).unwrap();
    let leptos_options = conf.leptos_options;
    let route_list = generate_route_list(app::App);

    let state = AppState {
        pool,
        config: Arc::new(config),
        jwt_manager,
        leptos: leptos_options.clone(),
    };

    impl FromRef<AppState> for LeptosOptions {
    fn from_ref(state: &AppState) -> Self {
        state.leptos.clone()
    }
}

    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .nest("/api", api_routes())
        .nest_service("/public", ServeDir::new("public"))
        .nest_service("/pkg", ServeDir::new(&leptos_options.site_pkg_dir.as_ref()))
        .leptos_routes(
            &state,
            route_list,
            {
                let lo = leptos_options.clone();
                move || shell(lo.clone())
            }
        )
        // .fallback(leptos_axum::file_and_error_handler(shell))
        .layer(CompressionLayer::new())
        .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    Ok(app)
}

fn api_routes() -> Router<AppState> {
    Router::new()
        .nest("/auth", routes::auth::routes())
}
