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
        .route("/cockpit", get(routes::cockpit::get_cockpit))
        .route("/state/version", get(routes::cockpit::get_state_version))
        .route("/state/stream", get(routes::cockpit::get_state_stream))
        .route(
            "/character/creation-options",
            get(routes::character::get_creation_options),
        )
        .route(
            "/character/appearance/preview",
            get(routes::character::preview_appearance),
        )
        .route(
            "/character/create",
            post(routes::character::create_character),
        )
        .route("/character/rest", post(routes::character::rest))
        .route("/character/meditate", post(routes::character::meditate))
        .route("/character/train", post(routes::character::train))
        .route("/character/study", post(routes::character::study))
        .route("/character/daily", post(routes::character::daily))
        .route(
            "/character/allocate",
            post(routes::character::allocate_battle_item),
        )
        .route(
            "/character/deallocate",
            post(routes::character::deallocate_battle_item),
        )
        .route("/character/skills", get(routes::character::get_skills))
        .route(
            "/character/skills/learn",
            post(routes::character::post_learn_skill),
        )
        .route(
            "/character/skills/toggle",
            post(routes::character::post_toggle_skill),
        )
        .route(
            "/character/blessings/toggle",
            post(routes::character::post_toggle_blessing),
        )
        .route("/grid/move", post(routes::grid::post_grid_move))
        .route("/grid/interact", post(routes::grid::post_grid_interact))
        .route("/grid/dialogue", post(routes::grid::post_grid_dialogue))
        .route("/grid/camp", post(routes::grid::post_grid_camp))
        .route("/grid/wait", post(routes::grid::post_grid_wait))
        .route("/world/map", get(routes::grid::get_world_map))
        .route("/world/travel", post(routes::grid::post_world_travel))
        .route("/dungeons", get(routes::grid::get_dungeons))
        .route("/dungeons/enter", post(routes::grid::post_dungeon_enter))
        .route(
            "/dungeons/abandon",
            post(routes::grid::post_dungeon_abandon),
        )
        .route("/battle/start", post(routes::battle::post_battle_start))
        .route("/battle/action", post(routes::battle::post_battle_action))
        .route("/party", get(routes::party::get_party))
        .route("/party/recruit", post(routes::party::post_party_recruit))
        .route(
            "/party/summon-echo",
            post(routes::party::post_party_summon_echo),
        )
        .route("/party/swap", post(routes::party::post_party_swap))
        .route("/party/dismiss", post(routes::party::post_party_dismiss))
        .route("/party/heal", post(routes::party::post_party_heal))
        .route("/quests", get(routes::factions::get_quests))
        .route("/quests/start", post(routes::factions::post_quest_start))
        .route(
            "/quests/deliver",
            post(routes::factions::post_quest_deliver),
        )
        .route(
            "/quests/abandon",
            post(routes::factions::post_quest_abandon),
        )
        .route("/factions", get(routes::factions::get_factions))
        .route(
            "/factions/pledge",
            post(routes::factions::post_faction_pledge),
        )
        .route(
            "/factions/claim-ending",
            post(routes::factions::post_claim_ending),
        )
        .route("/slayer", get(routes::factions::get_slayer))
        .route(
            "/slayer/contract",
            post(routes::factions::post_slayer_contract),
        )
        .route("/slayer/reroll", post(routes::factions::post_slayer_reroll))
        .route("/slayer/cancel", post(routes::factions::post_slayer_cancel))
        .route("/slayer/buy", post(routes::factions::post_slayer_buy))
        .route("/inventory/use", post(routes::economy::post_inventory_use))
        .route(
            "/inventory/read",
            post(routes::economy::post_inventory_read),
        )
        .route(
            "/craft",
            get(routes::economy::get_craft).post(routes::economy::post_craft),
        )
        .route("/city", get(routes::economy::get_city))
        .route("/city/buy", post(routes::economy::post_city_buy))
        .route("/city/sell", post(routes::economy::post_city_sell))
        .route("/city/work", post(routes::economy::post_city_work))
        .route("/social/send", post(routes::economy::post_social_send))
        .route("/pvp", get(routes::economy::get_pvp))
        .route("/pvp/challenge", post(routes::economy::post_pvp_challenge))
        .route("/pvp/accept", post(routes::economy::post_pvp_accept))
        .route("/pvp/decline", post(routes::economy::post_pvp_decline))
        .route("/pvp/turn", post(routes::economy::post_pvp_turn))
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
        http::{header, Request, StatusCode},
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
            .clone()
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

        for (method, path) in [
            ("GET", "/api/cockpit"),
            ("GET", "/api/state/version"),
            ("GET", "/api/state/stream"),
            ("GET", "/api/character/creation-options"),
            ("POST", "/api/character/create"),
            ("GET", "/api/world/map"),
            ("GET", "/api/dungeons"),
            ("GET", "/api/party"),
            ("GET", "/api/quests"),
            ("GET", "/api/factions"),
            ("GET", "/api/slayer"),
            ("GET", "/api/craft"),
            ("GET", "/api/city"),
            ("GET", "/api/pvp"),
        ] {
            let res = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method(method)
                        .uri(path)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(
                res.status(),
                StatusCode::UNAUTHORIZED,
                "Expected 401 on {method} {path}"
            );
        }
    }

    #[tokio::test]
    async fn appearance_preview_renders_valid_png_and_rejects_invalid_parts() {
        let app = test_app(false).await;

        let valid = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/character/appearance/preview?hair=short_1&eyes=1&eyebrow=default&face_cosmetic=glasses_1&head_cosmetic=empty&skin_color=%23ebbaa4&eye_color=%2336211c&hair_color=%23070c08")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(valid.status(), StatusCode::OK);
        assert_eq!(
            valid.headers().get(header::CONTENT_TYPE).unwrap(),
            "image/png"
        );
        let bytes = to_bytes(valid.into_body(), 2 * 1024 * 1024).await.unwrap();
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));

        let invalid = app
            .oneshot(
                Request::builder()
                    .uri("/api/character/appearance/preview?hair=nonexistent_hair")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn cas_conflict_errors_map_to_409_conflict_json() {
        use axum::response::IntoResponse;
        use etheris_database::{common::ConcurrencyConflictError, session_service::SessionError};

        let db_err = crate::error::map_db_error(
            ConcurrencyConflictError {
                entity: "character",
                id: "123".to_string(),
                expected_version: 2,
            }
            .into(),
        );
        let res = db_err.into_response();
        assert_eq!(res.status(), StatusCode::CONFLICT);
        let body = to_bytes(res.into_body(), 4096).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["code"], "conflict");

        let sess_err = crate::error::map_session_error(SessionError::Conflict(
            "versão divergente".to_string(),
        ));
        let res2 = sess_err.into_response();
        assert_eq!(res2.status(), StatusCode::CONFLICT);
        let body2 = to_bytes(res2.into_body(), 4096).await.unwrap();
        let json2: serde_json::Value = serde_json::from_slice(&body2).unwrap();
        assert_eq!(json2["code"], "conflict");
    }

    #[test]
    fn cockpit_handles_null_character_and_hydrates_endgame_regions() {
        use etheris_core::{AccountState, FactionId};
        use etheris_data::world::regions::WorldRegion;

        let mut acc = AccountState::new("1001".to_string());
        acc.factions.pledged_faction = Some(FactionId::EtherGuardians);
        let cockpit = crate::routes::cockpit::build_cockpit_response(&acc, None, 0);
        assert!(cockpit.character.is_none());
        assert!(cockpit.party.is_none());
        assert!(cockpit.grid.is_none());
        assert!(cockpit.battle.is_none());
        assert_eq!(cockpit.account.factions.len(), 4);
        assert_eq!(cockpit.account.pledged_faction, Some("ether_guardians"));
        assert!(cockpit.can_claim_daily);
        assert_eq!(WorldRegion::LIST.len(), 18);
    }
}
