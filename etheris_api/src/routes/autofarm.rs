use axum::{extract::State, Json};
use chrono::Utc;
use etheris_core::{
    effective_offline_cap_hours, start_autofarm_session, AutoFarmSettleMode,
    AutoFarmSettlementReport, AutoFarmStopReason, AutoFarmTargetKind, RelicInstance,
    DEFAULT_SAFETY_THRESHOLD_PCT,
};
use etheris_data::items;
use etheris_database::combat_v2_service::{
    build_player_combat_snapshot, preview_character_autofarm, scaled_health_for_snapshot,
    settle_character_autofarm,
};
use etheris_rpg::{build_autofarm_target_snapshot, data::enemies::ALL_ENEMIES};
use etheris_util::math;
use serde::{Deserialize, Serialize};

use crate::{
    auth::AuthUser,
    error::{map_db_error, ApiError},
    routes::require_alive_character,
    state::AppState,
};

#[derive(Serialize)]
pub struct AutoFarmTargetOptionDto {
    pub target_key: String,
    pub query: String,
    pub display_name: String,
    pub kind: &'static str,
    pub kills: u64,
}

#[derive(Serialize)]
pub struct AutoFarmFoodOptionDto {
    pub item_id: String,
    pub display_name: String,
    pub emoji: String,
    pub quantity: usize,
    pub heal_amount: i32,
}

#[derive(Serialize)]
pub struct AutoFarmSettlementDto {
    pub target_name: String,
    pub target_key: String,
    pub risky_mode: bool,
    pub elapsed_seconds: i64,
    pub effective_elapsed_seconds: i64,
    pub offline_cap_hours: u32,
    pub hit_offline_cap: bool,
    pub kills_completed: u64,
    pub orbs_gained: i64,
    pub xp_gained: u64,
    pub style_xp_gained: u64,
    pub combat_style: String,
    pub style_level_before: u32,
    pub style_level_after: u32,
    pub items_looted: Vec<(String, usize)>,
    pub relics_obtained: Vec<RelicInstance>,
    pub slayer_completed: Option<String>,
    pub food_item_id: Option<String>,
    pub food_consumed: usize,
    pub ending_resistance: i32,
    pub ending_vitality: i32,
    pub stop_reason: Option<String>,
    pub session_still_active: bool,
    pub died_in_risky_mode: bool,
}

fn map_settlement_dto(
    report: AutoFarmSettlementReport,
    slayer_completed: Option<String>,
    relics_obtained: Vec<RelicInstance>,
) -> AutoFarmSettlementDto {
    AutoFarmSettlementDto {
        target_name: report.target_name,
        target_key: report.target_key,
        risky_mode: report.risky_mode,
        elapsed_seconds: report.elapsed_seconds,
        effective_elapsed_seconds: report.effective_elapsed_seconds,
        offline_cap_hours: report.offline_cap_hours,
        hit_offline_cap: report.hit_offline_cap,
        kills_completed: report.kills_completed,
        orbs_gained: report.orbs_gained,
        xp_gained: report.xp_gained,
        style_xp_gained: report.style_xp_gained,
        combat_style: report.combat_style.display_name().to_string(),
        style_level_before: report.style_level_before,
        style_level_after: report.style_level_after,
        items_looted: report.items_looted.into_iter().collect(),
        relics_obtained,
        slayer_completed,
        food_item_id: report.food_item_id,
        food_consumed: report.food_consumed,
        ending_resistance: report.ending_resistance,
        ending_vitality: report.ending_vitality,
        stop_reason: report.stop_reason.map(|r| r.to_string()),
        session_still_active: report.session_still_active,
        died_in_risky_mode: report.died_in_risky_mode,
    }
}

#[derive(Serialize)]
pub struct AutoFarmOverviewResponse {
    pub active_session: Option<etheris_core::ActiveAutoFarmSession>,
    pub preview: Option<AutoFarmSettlementDto>,
    pub available_targets: Vec<AutoFarmTargetOptionDto>,
    pub available_foods: Vec<AutoFarmFoodOptionDto>,
    pub character_resistance: i32,
    pub character_max_resistance: i32,
    pub character_vitality: i32,
    pub offline_cap_hours: u32,
}

pub async fn get_autofarm(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<AutoFarmOverviewResponse>, ApiError> {
    let character = require_alive_character(&state.db, &user.user_id).await?;
    let account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;

    let preview = preview_character_autofarm(&character, &account.state, Utc::now())
        .ok()
        .map(|r| map_settlement_dto(r, None, vec![]));

    let mut available_targets = Vec::new();
    for dungeon in etheris_core::ALL_DUNGEONS {
        let key = etheris_core::dungeon_bestiary_key(dungeon.id);
        if let Some(entry) = account.state.bestiary.get(&key) {
            if entry.auto_farm_unlocked {
                available_targets.push(AutoFarmTargetOptionDto {
                    target_key: key,
                    query: dungeon.id.to_string(),
                    display_name: dungeon.display_name.to_string(),
                    kind: "dungeon",
                    kills: entry.kills,
                });
            }
        }
    }
    for enemy in ALL_ENEMIES.iter() {
        if let Some(entry) = account.state.bestiary.get(enemy.identifier) {
            if entry.auto_farm_unlocked {
                available_targets.push(AutoFarmTargetOptionDto {
                    target_key: enemy.identifier.to_string(),
                    query: enemy.identifier.to_string(),
                    display_name: enemy.name.to_string(),
                    kind: if enemy.boss.is_some() {
                        "boss"
                    } else {
                        "enemy"
                    },
                    kills: entry.kills,
                });
            }
        }
    }

    let player_snap = build_player_combat_snapshot(&character);
    let mut available_foods = Vec::new();
    for inv in &character.inventory {
        if inv.quantity == 0 {
            continue;
        }
        if let Some(item) = items::get_item(&inv.identifier) {
            if let Some(props) = item.consumption_properties {
                if props.health_regenation > 0 {
                    let heal =
                        math::calculate_health_regeneration(props, 1, player_snap.max_resistance)
                            .max(1);
                    available_foods.push(AutoFarmFoodOptionDto {
                        item_id: item.identifier.to_string(),
                        display_name: item.display_name.to_string(),
                        emoji: item.emoji.to_string(),
                        quantity: inv.quantity,
                        heal_amount: heal,
                    });
                }
            }
        }
    }

    Ok(Json(AutoFarmOverviewResponse {
        active_session: character.active_autofarm,
        preview,
        available_targets,
        available_foods,
        character_resistance: character.stats.resistance.value,
        character_max_resistance: character.stats.resistance.max,
        character_vitality: character.stats.vitality.value,
        offline_cap_hours: effective_offline_cap_hours(&account.state),
    }))
}

#[derive(Deserialize)]
pub struct StartAutoFarmRequest {
    pub target: String,
    pub food_item_id: Option<String>,
    pub safety_threshold_pct: Option<u8>,
    pub risky_mode: Option<bool>,
}

#[derive(Serialize)]
pub struct StartAutoFarmResponse {
    pub session: etheris_core::ActiveAutoFarmSession,
    pub turns_per_kill: u32,
    pub seconds_per_kill: u64,
    pub enemy_max_hit: i32,
    pub enemy_avg_hit: i32,
}

pub async fn post_autofarm_start(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<StartAutoFarmRequest>,
) -> Result<Json<StartAutoFarmResponse>, ApiError> {
    let mut character = require_alive_character(&state.db, &user.user_id).await?;
    if character.active_idle.is_some() {
        return Err(ApiError::BadRequest(
            "Você já possui uma atividade Idle ativa. Pare o Idle antes de iniciar o Auto-Farm."
                .to_string(),
        ));
    }
    if character.active_autofarm.is_some() {
        return Err(ApiError::BadRequest(
            "Você já possui uma sessão de Auto-Farm ativa. Resgate ou pare a sessão atual antes."
                .to_string(),
        ));
    }

    let target = build_autofarm_target_snapshot(payload.target.trim()).ok_or_else(|| {
        ApiError::NotFound(format!(
            "Alvo '{}' não encontrado no catálogo de inimigos ou dungeons.",
            payload.target
        ))
    })?;

    let account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;

    let player_snap = build_player_combat_snapshot(&character);
    let (res, vit) = scaled_health_for_snapshot(&character, &player_snap);

    let (food_id, food_heal, food_stock) = match payload
        .food_item_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(raw_food) => {
            let resolved = character
                .get_inventory_item_by_name(raw_food)
                .and_then(|inv| items::get_item(&inv.identifier))
                .or_else(|| items::get_item(raw_food))
                .or_else(|| items::get_item_by_name(raw_food))
                .ok_or_else(|| {
                    ApiError::BadRequest(format!("Comida '{raw_food}' não encontrada."))
                })?;

            let props = resolved.consumption_properties.ok_or_else(|| {
                ApiError::BadRequest(format!("{} não é consumível.", resolved.display_name))
            })?;
            if props.health_regenation <= 0 {
                return Err(ApiError::BadRequest(format!(
                    "{} não restaura Resistência/Vida.",
                    resolved.display_name
                )));
            }
            let stock: usize = character
                .inventory
                .iter()
                .filter(|i| i.identifier == resolved.identifier)
                .map(|i| i.quantity)
                .sum();
            if stock == 0 {
                return Err(ApiError::BadRequest(format!(
                    "Você não possui unidades de {} no inventário.",
                    resolved.display_name
                )));
            }
            let heal =
                math::calculate_health_regeneration(props, 1, player_snap.max_resistance).max(1);
            (Some(resolved.identifier.to_string()), heal, stock)
        }
        None => (None, 0, 0),
    };

    let (session, metrics) = start_autofarm_session(
        &account.state,
        player_snap,
        target,
        res,
        vit,
        food_id,
        food_heal,
        food_stock,
        payload
            .safety_threshold_pct
            .unwrap_or(DEFAULT_SAFETY_THRESHOLD_PCT),
        payload.risky_mode.unwrap_or(false),
        Utc::now(),
    )
    .map_err(|err| ApiError::BadRequest(err.to_string()))?;

    character.active_autofarm = Some(session.clone());
    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;

    Ok(Json(StartAutoFarmResponse {
        session,
        turns_per_kill: metrics.turns_per_kill,
        seconds_per_kill: metrics.seconds_per_kill,
        enemy_max_hit: metrics.enemy_max_hit,
        enemy_avg_hit: metrics.enemy_avg_hit,
    }))
}

pub async fn post_autofarm_claim(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<AutoFarmSettlementDto>, ApiError> {
    settle_autofarm_endpoint(state, user.user_id, AutoFarmSettleMode::Continue).await
}

pub async fn post_autofarm_stop(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<AutoFarmSettlementDto>, ApiError> {
    settle_autofarm_endpoint(
        state,
        user.user_id,
        AutoFarmSettleMode::Stop(AutoFarmStopReason::ManualStop),
    )
    .await
}

async fn settle_autofarm_endpoint(
    state: AppState,
    user_id: String,
    mode: AutoFarmSettleMode,
) -> Result<Json<AutoFarmSettlementDto>, ApiError> {
    let mut character = require_alive_character(&state.db, &user_id).await?;
    let mut account = state
        .db
        .accounts()
        .get_or_create_by_user(&user_id)
        .await
        .map_err(map_db_error)?;

    let (report, slayer_report, relics) =
        settle_character_autofarm(&mut character, &mut account.state, Utc::now(), mode)
            .map_err(|err| ApiError::BadRequest(err.to_string()))?;

    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;
    state
        .db
        .accounts()
        .save_checked(&mut account)
        .await
        .map_err(map_db_error)?;

    if report.died_in_risky_mode {
        state
            .db
            .accounts()
            .record_death_for_character(
                &character,
                format!(
                    "Morto(a) no Auto-Farm arriscado contra {}",
                    report.target_name
                ),
            )
            .await
            .map_err(map_db_error)?;
    }

    let slayer_msg = slayer_report.map(|s| {
        format!(
            "Contrato Slayer concluído: {} (+{} moedas)",
            s.enemy_name,
            s.coins_awarded + s.streak_bonus_coins
        )
    });
    let _ = AutoFarmTargetKind::Enemy;

    Ok(Json(map_settlement_dto(report, slayer_msg, relics)))
}
