use std::sync::Arc;

use axum::{
    body::{to_bytes, Body},
    http::{header, Request, StatusCode},
    Router,
};
use chrono::Utc;
use etheris_api::{build_router, config::ApiConfig, state::AppState};
use etheris_core::record_bestiary_victory;
use etheris_data::items;
use etheris_database::EtherisDatabase;
use etheris_discord::twilight_model::id::Id;
use tower::ServiceExt;

async fn setup_api_test_app() -> Option<(Router, EtherisDatabase)> {
    let uri = match std::env::var("MONGO_TEST_URI") {
        Ok(uri) if !uri.trim().is_empty() => uri,
        _ => {
            eprintln!("[SKIP] MONGO_TEST_URI not set — skipping etheris_api integration test");
            return None;
        }
    };

    let db_name = format!("etheris_api_test_{}", bson::oid::ObjectId::new().to_hex());
    let db = EtherisDatabase::connect(&uri, db_name)
        .await
        .expect("connect test MongoDB");
    db.setup().await.expect("setup MongoDB indexes");

    let cfg = Arc::new(ApiConfig {
        bind_addr: "127.0.0.1:0".to_string(),
        debug: true,
        database_uri: uri,
        database_name: db.database_name().to_string(),
        discord_client_id: None,
        discord_client_secret: None,
        discord_redirect_uri: "http://localhost:8080/api/auth/callback".to_string(),
        session_secret: "integration-test-session-secret-123".to_string(),
        using_fallback_dev_secret: false,
        dev_login_enabled: true,
        cookie_secure: false,
        web_dist_dir: "web/dist".to_string(),
        cors_origin: None,
        rust_log: "info".to_string(),
    });

    let app = build_router(AppState::new(Arc::new(db.clone()), cfg));
    Some((app, db))
}

async fn send_json(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<serde_json::Value>,
) -> (StatusCode, serde_json::Value, axum::http::HeaderMap) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(cookie) = cookie {
        builder = builder.header(header::COOKIE, cookie);
    }
    let req_body = match body {
        Some(json) => {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };

    let response = app
        .clone()
        .oneshot(builder.body(req_body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
    (status, json, headers)
}

#[tokio::test]
async fn e2e_api_web_gameplay_and_public_rankings() {
    let Some((app, db)) = setup_api_test_app().await else {
        return;
    };

    // Seed alive player + bestiary + forge materials
    let mut account = db.accounts().get_or_create_by_user("777001").await.unwrap();
    record_bestiary_victory(&mut account.state, "giant_rat", Utc::now(), &[], true);
    account.state.lineage_points = 100;
    db.accounts().save_checked(&mut account).await.unwrap();

    let mut hero = db
        .characters()
        .register_character(
            Id::new(777001),
            Some(account.id),
            account.state.generation,
            vec![],
            1000,
            "WebHero".into(),
            vec![],
            vec![],
        )
        .await
        .unwrap();
    hero.add_item(items::material::COPPER_BAR, 5, None);
    db.characters().save(hero).await.unwrap();

    // Seed dead character with high orbs/pl to confirm rankings filter alive: true
    let mut dead_char = db
        .characters()
        .register_character(
            Id::new(777002),
            None,
            1,
            vec![],
            99999,
            "GhostKing".into(),
            vec![],
            vec![],
        )
        .await
        .unwrap();
    dead_char.alive = false;
    dead_char.pl = 99999;
    db.characters().save(dead_char).await.unwrap();

    // 1. Dev login & extract session cookie
    let (status, login_json, headers) = send_json(
        &app,
        "POST",
        "/api/auth/dev-login",
        None,
        Some(serde_json::json!({ "user_id": "777001", "username": "WebHero" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "login response: {login_json}");
    let set_cookie = headers
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();

    // 2. Auth check & overview & avatar PNG
    let (status, me_json, _) =
        send_json(&app, "GET", "/api/auth/me", Some(&set_cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me_json["authenticated"], true);

    let (status, ov_json, _) =
        send_json(&app, "GET", "/api/me/overview", Some(&set_cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ov_json["character"]["name"], "WebHero");

    let avatar_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/me/avatar.png")
                .header(header::COOKIE, &set_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(avatar_res.status(), StatusCode::OK);
    let avatar_bytes = to_bytes(avatar_res.into_body(), 2 * 1024 * 1024)
        .await
        .unwrap();
    assert!(avatar_bytes.starts_with(&[0x89, b'P', b'N', b'G']));

    // 3. Lineage upgrade
    let (status, up_json, _) = send_json(
        &app,
        "POST",
        "/api/lineage/upgrade",
        Some(&set_cookie),
        Some(serde_json::json!({ "upgrade": "offline" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "upgrade: {up_json}");
    assert_eq!(up_json["new_rank"], 1);

    // 4. Idle lifecycle
    let (status, idle_json, _) = send_json(&app, "GET", "/api/idle", Some(&set_cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(idle_json["professions"].as_array().unwrap().len(), 9);

    let (status, _, _) = send_json(
        &app,
        "POST",
        "/api/idle/start",
        Some(&set_cookie),
        Some(serde_json::json!({ "action_id": "mine_copper" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _, _) = send_json(&app, "POST", "/api/idle/claim", Some(&set_cookie), None).await;
    assert_eq!(status, StatusCode::OK);

    let (status, stop_idle, _) =
        send_json(&app, "POST", "/api/idle/stop", Some(&set_cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stop_idle["session_still_active"], false);

    // 5. Equipment forge -> equip -> refine
    let (status, eq_json, _) =
        send_json(&app, "GET", "/api/equipment", Some(&set_cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!eq_json["forgeable"].as_array().unwrap().is_empty());

    let (status, forge_json, _) = send_json(
        &app,
        "POST",
        "/api/equipment/forge",
        Some(&set_cookie),
        Some(serde_json::json!({ "item_id": "copper_helmet", "quantity": 1 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "forge: {forge_json}");

    let (status, equip_json, _) = send_json(
        &app,
        "POST",
        "/api/equipment/equip",
        Some(&set_cookie),
        Some(serde_json::json!({ "query": "copper_helmet" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "equip: {equip_json}");

    let (status, refine_json, _) = send_json(
        &app,
        "POST",
        "/api/equipment/refine",
        Some(&set_cookie),
        Some(serde_json::json!({ "slot": "head" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "refine: {refine_json}");
    assert_eq!(refine_json["new_level"], 1);

    // 6. Bestiary & Auto-Farm start -> get -> stop
    let (status, best_json, _) =
        send_json(&app, "GET", "/api/bestiary", Some(&set_cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(best_json["overview"]["total_enemies"].as_u64().unwrap() >= 50);

    let (status, af_start, _) = send_json(
        &app,
        "POST",
        "/api/autofarm/start",
        Some(&set_cookie),
        Some(serde_json::json!({
            "target": "giant_rat",
            "food_item_id": "slice_of_bread",
            "safety_threshold_pct": 30,
            "risky_mode": false
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "autofarm start: {af_start}");

    let (status, af_get, _) =
        send_json(&app, "GET", "/api/autofarm", Some(&set_cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!af_get["active_session"].is_null());

    let (status, af_stop, _) =
        send_json(&app, "POST", "/api/autofarm/stop", Some(&set_cookie), None).await;
    assert_eq!(status, StatusCode::OK, "autofarm stop: {af_stop}");
    assert_eq!(af_stop["session_still_active"], false);

    // 7. Public rankings (NO cookie) exclude dead GhostKing
    let (status, rank_json, _) = send_json(&app, "GET", "/api/rankings", None, None).await;
    assert_eq!(status, StatusCode::OK);
    let pl_list = rank_json["pl_ranking"].as_array().unwrap();
    assert_eq!(pl_list.len(), 1);
    assert_eq!(pl_list[0]["name"], "WebHero");

    let _ = db.db().drop(None).await;
}

#[tokio::test]
async fn e2e_cockpit_character_creation_world_dungeons_factions_and_combat() {
    let Some((app, db)) = setup_api_test_app().await else {
        return;
    };

    // 1. Login with account that has NO character yet
    let (status, login_json, headers) = send_json(
        &app,
        "POST",
        "/api/auth/dev-login",
        None,
        Some(serde_json::json!({ "user_id": "888001", "username": "NoviceHero" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "login response: {login_json}");
    let cookie = headers
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();

    // 2. Cockpit & Overview gracefully handle character == null
    let (status, cockpit_empty, _) =
        send_json(&app, "GET", "/api/cockpit", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK, "empty cockpit: {cockpit_empty}");
    assert!(cockpit_empty["character"].is_null());
    assert_eq!(
        cockpit_empty["account"]["factions"]
            .as_array()
            .unwrap()
            .len(),
        4
    );

    let (status, overview_empty, _) =
        send_json(&app, "GET", "/api/me/overview", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(overview_empty["character"].is_null());

    // 3. Creation options & PNG appearance preview
    let (status, opts, _) = send_json(
        &app,
        "GET",
        "/api/character/creation-options",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "creation-options: {opts}");
    assert_eq!(opts["personalities"].as_array().unwrap().len(), 7);
    assert_eq!(opts["combat_styles"].as_array().unwrap().len(), 3);

    // 4. Create character
    let (status, created, _) = send_json(
        &app,
        "POST",
        "/api/character/create",
        Some(&cookie),
        Some(serde_json::json!({
            "name": "Kael",
            "personalities": ["Courage", "Intelligence"],
            "combat_style": "Melee",
            "appearance": {
                "hair": "short_1",
                "eyes": "1",
                "eyebrow": "default",
                "scar": null,
                "face_cosmetic": "empty",
                "head_cosmetic": "empty",
                "skin_color": "#ebbaa4",
                "eye_color": "#36211c",
                "hair_color": "#070c08"
            }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "create character: {created}");
    assert_eq!(created["cockpit"]["character"]["name"], "Kael");
    assert!(!created["cockpit"]["grid"].is_null());
    assert_eq!(
        created["cockpit"]["party"]["members"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // 5. World map (18 regions), Dungeons (7), Party (8), Quests (14), Factions (4), Slayer
    let (status, world_map, _) =
        send_json(&app, "GET", "/api/world/map", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK, "world map: {world_map}");
    let regions = world_map["regions"].as_array().unwrap();
    assert_eq!(regions.len(), 18);
    assert!(regions.iter().any(|r| r["key"] == "AmeliaCitadel"));
    assert!(regions.iter().any(|r| r["key"] == "AbnegationVeil"));
    assert!(regions.iter().any(|r| r["key"] == "PrimordialRift"));

    let (status, dungeons, _) = send_json(&app, "GET", "/api/dungeons", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(dungeons["dungeons"].as_array().unwrap().len(), 7);

    let (status, party, _) = send_json(&app, "GET", "/api/party", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(party["companions"].as_array().unwrap().len(), 8);

    let (status, quests, _) = send_json(&app, "GET", "/api/quests", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(quests["quests"].as_array().unwrap().len(), 14);

    let (status, factions, _) = send_json(&app, "GET", "/api/factions", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(factions["factions"].as_array().unwrap().len(), 4);
    assert_eq!(factions["endings"].as_array().unwrap().len(), 5);

    let (status, slayer, _) = send_json(&app, "GET", "/api/slayer", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(slayer["tiers"].as_array().unwrap().len(), 4);
    assert_eq!(slayer["shop_items"].as_array().unwrap().len(), 7);

    let (status, craft, _) = send_json(&app, "GET", "/api/craft", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!craft["recipes"].as_array().unwrap().is_empty());

    // 6. Grid move + Battle start & Guard turn + State version check
    let (status, moved, _) = send_json(
        &app,
        "POST",
        "/api/grid/move",
        Some(&cookie),
        Some(serde_json::json!({ "command": "Forward" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "grid move: {moved}");

    let (status, started, _) = send_json(
        &app,
        "POST",
        "/api/battle/start",
        Some(&cookie),
        Some(serde_json::json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "battle start: {started}");
    assert_eq!(started["cockpit"]["battle"]["status"], "Ongoing");

    let (status, action_res, _) = send_json(
        &app,
        "POST",
        "/api/battle/action",
        Some(&cookie),
        Some(serde_json::json!({
            "action": { "type": "Guard", "actor_id": "hero" }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "battle action: {action_res}");
    assert!(action_res["turn_executed"].as_u64().unwrap() >= 1);

    let (status, ver, _) = send_json(&app, "GET", "/api/state/version", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(ver["version"].as_u64().unwrap() >= 1);

    let _ = db.db().drop(None).await;
}
