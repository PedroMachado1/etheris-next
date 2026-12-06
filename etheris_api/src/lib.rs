pub mod auth;
pub mod config;
pub mod error;
pub mod routes;
pub mod state;

use std::path::PathBuf;

use axum::{
    http::{header, HeaderValue, Method},
    routing::{get, post},
    Router,
};
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

use crate::state::AppState;

pub fn build_router(state: AppState) -> Router {
    let api_router = Router::new()
        .route("/health", get(routes::api_health))
        .route("/auth/me", get(auth::auth_me))
        .route("/auth/login", get(auth::auth_login))
        .route("/auth/callback", get(auth::auth_callback))
        .route("/auth/logout", post(auth::auth_logout))
        .route("/auth/dev-login", post(auth::auth_dev_login))
        .route("/rankings", get(routes::rankings::get_rankings))
        .route("/me/overview", get(routes::overview::get_overview))
        .route("/me/avatar.png", get(routes::overview::get_avatar))
        .route(
            "/lineage/upgrade",
            post(routes::overview::post_lineage_upgrade),
        )
        .route(
            "/relics/deposit",
            post(routes::overview::post_relic_deposit),
        )
        .route(
            "/relics/withdraw",
            post(routes::overview::post_relic_withdraw),
        )
        .route("/idle", get(routes::idle::get_idle))
        .route("/idle/start", post(routes::idle::post_idle_start))
        .route("/idle/claim", post(routes::idle::post_idle_claim))
        .route("/idle/stop", post(routes::idle::post_idle_stop))
        .route("/mastery/spend", post(routes::idle::post_mastery_spend))
        .route("/equipment", get(routes::equipment::get_equipment))
        .route("/equipment/equip", post(routes::equipment::post_equip))
        .route("/equipment/unequip", post(routes::equipment::post_unequip))
        .route("/equipment/forge", post(routes::equipment::post_forge))
        .route("/equipment/refine", post(routes::equipment::post_refine))
        .route("/equipment/enchant", post(routes::equipment::post_enchant))
        .route("/autofarm", get(routes::autofarm::get_autofarm))
        .route(
            "/autofarm/start",
            post(routes::autofarm::post_autofarm_start),
        )
        .route(
            "/autofarm/claim",
            post(routes::autofarm::post_autofarm_claim),
        )
        .route("/autofarm/stop", post(routes::autofarm::post_autofarm_stop))
        .route("/bestiary", get(routes::bestiary::get_bestiary))
        .fallback(routes::api_not_found);

    let index_html = PathBuf::from(&state.config.web_dist_dir).join("index.html");
    let spa_service =
        ServeDir::new(&state.config.web_dist_dir).not_found_service(ServeFile::new(index_html));

    let mut app = Router::new()
        .nest("/api", api_router)
        .fallback_service(spa_service)
        .layer(TraceLayer::new_for_http())
        .with_state(state.clone());

    if let Some(origin) = &state.config.cors_origin {
        if let Ok(origin_header) = origin.parse::<HeaderValue>() {
            let cors = CorsLayer::new()
                .allow_origin(origin_header)
                .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
                .allow_headers([header::CONTENT_TYPE, header::COOKIE])
                .allow_credentials(true);
            app = app.layer(cors);
        } else {
            tracing::warn!(origin = %origin, "Ignoring invalid API_CORS_ORIGIN header value");
        }
    }

    app
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::{
        body::{to_bytes, Body},
        http::{Request, StatusCode},
        Router,
    };
    use etheris_database::EtherisDatabase;
    use tower::ServiceExt;

    use crate::{build_router, config::ApiConfig, state::AppState};

    async fn test_app(dev_login_enabled: bool) -> Router {
        let cfg = Arc::new(ApiConfig {
            bind_addr: "127.0.0.1:0".to_string(),
            debug: true,
            database_uri: "mongodb://127.0.0.1:27017".to_string(),
            database_name: "etheris_next_unit_unused".to_string(),
            discord_client_id: None,
            discord_client_secret: None,
            discord_redirect_uri: "http://localhost:8080/api/auth/callback".to_string(),
            session_secret: "unit-test-secret-key-123456".to_string(),
            using_fallback_dev_secret: false,
            dev_login_enabled,
            cookie_secure: false,
            web_dist_dir: "web/dist".to_string(),
            cors_origin: None,
            rust_log: "info".to_string(),
        });
        let db = Arc::new(
            EtherisDatabase::connect(&cfg.database_uri, &cfg.database_name)
                .await
                .expect("client construction without network I/O should succeed"),
        );
        build_router(AppState::new(db, cfg))
    }

    #[tokio::test]
    async fn health_and_404_return_expected_json_statuses() {
        let app = test_app(false).await;

        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = to_bytes(res.into_body(), 4096).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["status"], "ok");

        let not_found = app
            .oneshot(
                Request::builder()
                    .uri("/api/rota-inexistente")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(not_found.status(), StatusCode::NOT_FOUND);
        let nf_body = to_bytes(not_found.into_body(), 4096).await.unwrap();
        let nf_json: serde_json::Value = serde_json::from_slice(&nf_body).unwrap();
        assert_eq!(nf_json["code"], "not_found");
    }

    #[tokio::test]
    async fn protected_route_requires_auth_and_dev_login_respects_flag() {
        let app = test_app(false).await;

        let unauth = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/me/overview")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

        let dev_forbidden = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/auth/dev-login")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"user_id":"1001"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(dev_forbidden.status(), StatusCode::FORBIDDEN);
    }
}
