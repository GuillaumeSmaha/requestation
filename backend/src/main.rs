mod auth;
mod config;
mod db;
mod handlers;
mod middleware;
mod models;
mod services;

use axum::http::Request;
use axum::{
    Router, middleware as axum_middleware,
    routing::{any, delete, get, post, put},
};
use config::Config;
use sqlx::PgPool;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{RwLock, broadcast};
use tower_http::{
    cors::CorsLayer,
    trace::{DefaultOnResponse, TraceLayer},
};
use tracing::Level;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Clone)]
pub struct AppState {
    db: PgPool,
    config: Arc<Config>,
    request_tx: broadcast::Sender<String>,
    // Cache for OIDC/SAML state validation (state -> timestamp)
    auth_state_cache: Arc<RwLock<HashMap<String, std::time::Instant>>>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load .env file if it exists (for environment variable overrides)
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "backend=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::load()?;
    tracing::info!("Configuration loaded");

    let db = db::create_pool(&config.database.url, config.database.max_connections).await?;
    tracing::info!("Database connection established");

    db::run_migrations(&db).await?;
    tracing::info!("Database migrations completed");

    let (request_tx, _) = broadcast::channel::<String>(100);

    let state = AppState {
        db: db.clone(),
        config: Arc::new(config.clone()),
        request_tx,
        auth_state_cache: Arc::new(RwLock::new(HashMap::new())),
    };

    let public_routes = Router::new()
        .route("/api/auth/register", post(handlers::auth::register))
        .route("/api/auth/login", post(handlers::auth::login))
        .route("/api/auth/logout", post(handlers::auth::logout))
        .route(
            "/api/auth/providers",
            get(handlers::auth::get_auth_providers),
        )
        .route(
            "/api/auth/oidc/{provider}/authorize",
            get(handlers::auth::oidc_authorize),
        )
        .route(
            "/api/auth/oidc/{provider}/callback",
            get(handlers::auth::oidc_callback),
        )
        .route(
            "/api/auth/saml/{provider}/authorize",
            get(handlers::auth::saml_authorize),
        )
        .route(
            "/api/auth/saml/{provider}/callback",
            post(handlers::auth::saml_callback),
        )
        .route("/api/auth/csrf-token", get(handlers::auth::get_csrf_token));

    let protected_routes = Router::new()
        .route(
            "/api/auth/me",
            get(|state, middleware::AuthUser(user_id)| handlers::auth::get_me(state, user_id)),
        )
        .route("/api/auth/refresh", post(handlers::auth::refresh))
        .route(
            "/api/auth/delete",
            delete(|state, middleware::AuthUser(user_id)| {
                handlers::auth::delete_account(state, user_id)
            }),
        )
        .route(
            "/api/subdomains",
            get(|state, middleware::AuthUser(user_id)| {
                handlers::subdomains::list_subdomains(state, user_id)
            }),
        )
        .route(
            "/api/subdomains",
            post(|state, middleware::AuthUser(user_id)| {
                handlers::subdomains::create_subdomain(state, user_id)
            }),
        )
        .route(
            "/api/subdomains/{id}",
            delete(|state, middleware::AuthUser(user_id), path| {
                handlers::subdomains::delete_subdomain(state, user_id, path)
            }),
        )
        .route(
            "/api/subdomains/{id}/response",
            put(|state, middleware::AuthUser(user_id), path, json| {
                handlers::subdomains::update_subdomain_response(state, user_id, path, json)
            }),
        )
        .route(
            "/api/subdomains/{id}/requests",
            delete(|state, middleware::AuthUser(user_id), path| {
                handlers::requests::delete_subdomain_all_requests(state, user_id, path)
            }),
        )
        .route(
            "/api/subdomains/all",
            delete(|state, middleware::AuthUser(user_id)| {
                handlers::subdomains::delete_all_subdomains(state, user_id)
            }),
        )
        .route(
            "/api/requests",
            get(|state, middleware::AuthUser(user_id), query| {
                handlers::requests::list_requests(state, user_id, query)
            }),
        )
        .route(
            "/api/requests/{id}",
            delete(|state, middleware::AuthUser(user_id), path| {
                handlers::requests::delete_request(state, user_id, path)
            }),
        )
        .route(
            "/api/requests/all",
            delete(|state, middleware::AuthUser(user_id)| {
                handlers::requests::delete_all_requests(state, user_id)
            }),
        )
        .route(
            "/api/requests/subdomain/{id}",
            delete(|state, middleware::AuthUser(user_id), path| {
                handlers::requests::delete_subdomain_all_requests(state, user_id, path)
            }),
        )
        .route("/api/config", get(handlers::auth::get_config))
        .route("/api/ws", get(handlers::websocket::ws_handler))
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            middleware::auth_middleware,
        ))
        .layer(axum_middleware::from_fn_with_state(
            Arc::new(config.clone()),
            middleware::csrf_middleware,
        ));

    // Combine public and protected routes
    let api_router = Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        // Apply security headers to API routes only
        .layer(axum_middleware::from_fn_with_state(
            Arc::new(config.clone()),
            middleware::security_headers_middleware,
        ))
        // CORS middleware
        .layer({
            let cors = CorsLayer::new()
                .allow_methods([
                    axum::http::Method::GET,
                    axum::http::Method::POST,
                    axum::http::Method::PUT,
                    axum::http::Method::DELETE,
                    axum::http::Method::OPTIONS,
                ])
                .allow_headers([
                    axum::http::header::AUTHORIZATION,
                    axum::http::header::CONTENT_TYPE,
                    axum::http::header::COOKIE,
                ])
                .expose_headers([axum::http::header::SET_COOKIE]);

            use axum::http::HeaderValue;
            let origins: Vec<HeaderValue> = config
                .security
                .cors_allow_origins
                .iter()
                .filter_map(|o| o.parse().ok())
                .collect();

            cors.allow_origin(origins).allow_credentials(true)
        })
        // Ensure API routes only work on main domain (no subdomain)
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            middleware::subdomain::api_main_domain_only_middleware,
        ));

    let mut app = Router::new().merge(api_router);

    if config.server.capture_mode.allows_subdomains() {
        tracing::info!("Subdomain-based capture enabled");
        let subdomain_router = Router::new()
            .route("/", any(handlers::requests::capture_request_subdomain))
            .route(
                "/{*path}",
                any(handlers::requests::capture_request_subdomain),
            )
            .layer(axum_middleware::from_fn_with_state(
                state.clone(),
                middleware::subdomain::subdomain_only_middleware,
            ));

        app = app.merge(subdomain_router);
    }

    if config.server.capture_mode.allows_paths() {
        tracing::info!("Path-based capture enabled");
        let path_router = Router::new().route(
            "/capture/{*rest}",
            any(handlers::requests::capture_request_path),
        );

        app = app.merge(path_router);
    }

    let app = app
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            middleware::subdomain::extract_subdomain_middleware,
        ))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &Request<_>| {
                    let host = request
                        .headers()
                        .get("host")
                        .and_then(|h| h.to_str().ok())
                        .unwrap_or("unknown");

                    tracing::info_span!(
                        "request",
                        method = %request.method(),
                        uri = %request.uri(),
                        version = ?request.version(),
                        host = %host,
                    )
                })
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .with_state(state);

    let cleanup_db = db.clone();
    let cleanup_config = Arc::new(config.clone());
    tokio::spawn(async move {
        services::cleanup::start_cleanup_task(cleanup_db, cleanup_config).await;
    });

    let addr = format!("{}:{}", config.server.address, config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("Server listening on {}", addr);

    axum::serve(listener, app).await?;

    Ok(())
}
