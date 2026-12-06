use axum::{extract::State, Json};
use chrono::Utc;
use etheris_core::{
    actions_for_profession, compute_action_modifiers, effective_offline_cap_hours, max_pool_xp,
    node_mastery_level, pool_percent, pool_xp, spend_mastery_pool, unlocked_checkpoints,
    xp_for_level, IdleSettleMode, IdleSettlementReport, IdleStopReason, ProfessionKind,
};
use etheris_database::idle_service::{
    preview_character_idle, settle_character_idle, start_character_idle, world_region_to_core,
};
use serde::{Deserialize, Serialize};

use crate::{
    auth::AuthUser,
    error::{map_db_error, ApiError},
    routes::require_alive_character,
    state::AppState,
};

#[derive(Serialize)]
pub struct IdleInputDto {
    pub item_id: &'static str,
    pub quantity: usize,
    pub available: usize,
}

#[derive(Serialize)]
pub struct ProfessionActionDto {
    pub id: &'static str,
    pub display_name: &'static str,
    pub required_level: u32,
    pub base_interval_ms: u64,
    pub effective_interval_ms: u64,
    pub base_xp: u64,
    pub output_item_id: &'static str,
    pub output_quantity: usize,
    pub inputs: Vec<IdleInputDto>,
    pub node_mastery_level: u32,
    pub available_in_region: bool,
    pub level_met: bool,
    pub has_inputs: bool,
}

#[derive(Serialize)]
pub struct ProfessionDto {
    pub key: &'static str,
    pub display_name: &'static str,
    pub emoji: &'static str,
    pub category: &'static str,
    pub level: u32,
    pub xp: u64,
    pub next_level_xp: u64,
    pub pool_xp: u64,
    pub max_pool_xp: u64,
    pub pool_percent: f64,
    pub checkpoints_unlocked: Vec<u8>,
    pub actions: Vec<ProfessionActionDto>,
}

#[derive(Serialize)]
pub struct IdleSettlementDto {
    pub action_id: String,
    pub action_name: String,
    pub profession: String,
    pub region: String,
    pub elapsed_seconds: i64,
    pub effective_elapsed_seconds: i64,
    pub offline_cap_hours: u32,
    pub hit_offline_cap: bool,
    pub cycles_completed: u64,
    pub preserved_cycles: u64,
    pub doubled_cycles: u64,
    pub consumed_items: Vec<(String, usize)>,
    pub produced_items: Vec<(String, usize)>,
    pub xp_gained: u64,
    pub level_before: u32,
    pub level_after: u32,
    pub node_mastery_level_before: u32,
    pub node_mastery_level_after: u32,
    pub pool_percent_after: f64,
    pub stop_reason: Option<String>,
    pub session_still_active: bool,
}

impl From<IdleSettlementReport> for IdleSettlementDto {
    fn from(r: IdleSettlementReport) -> Self {
        Self {
            action_id: r.action_id,
            action_name: r.action_name,
            profession: r.profession.display_name().to_string(),
            region: r.region.display_name().to_string(),
            elapsed_seconds: r.elapsed_seconds,
            effective_elapsed_seconds: r.effective_elapsed_seconds,
            offline_cap_hours: r.offline_cap_hours,
            hit_offline_cap: r.hit_offline_cap,
            cycles_completed: r.cycles_completed,
            preserved_cycles: r.preserved_cycles,
            doubled_cycles: r.doubled_cycles,
            consumed_items: r.consumed_items.into_iter().collect(),
            produced_items: r.produced_items.into_iter().collect(),
            xp_gained: r.xp_gained,
            level_before: r.level_before,
            level_after: r.level_after,
            node_mastery_level_before: r.mastery_report.node_level_before,
            node_mastery_level_after: r.mastery_report.node_level_after,
            pool_percent_after: r.mastery_report.pool_percent_after,
            stop_reason: r.stop_reason.map(|s| s.to_string()),
            session_still_active: r.session_still_active,
        }
    }
}

#[derive(Serialize)]
pub struct IdleStateResponse {
    pub region: String,
    pub biome: String,
    pub offline_cap_hours: u32,
    pub active_session: Option<etheris_core::ActiveIdleSession>,
    pub preview: Option<IdleSettlementDto>,
    pub professions: Vec<ProfessionDto>,
}

pub async fn get_idle(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<IdleStateResponse>, ApiError> {
    let character = require_alive_character(&state.db, &user.user_id).await?;
    let account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;

    let region = world_region_to_core(character.region);
    let stock = character.inventory_stock_map();
    let now = Utc::now();

    let preview = preview_character_idle(&character, &account.state, now)
        .ok()
        .map(IdleSettlementDto::from);

    let professions = ProfessionKind::ALL
        .iter()
        .copied()
        .map(|prof| {
            let level = character.professions.level(prof);
            let xp = character.professions.xp(prof);
            let next_level_xp = xp_for_level((level + 1).min(99));
            let p_xp = pool_xp(&account.state, prof);
            let p_max = max_pool_xp(prof);
            let p_pct = pool_percent(&account.state, prof);
            let checkpoints = unlocked_checkpoints(&account.state, prof)
                .into_iter()
                .map(|c| c.percent())
                .collect();

            let actions = actions_for_profession(prof)
                .into_iter()
                .map(|action| {
                    let mods = compute_action_modifiers(&account.state, action, region);
                    let inputs: Vec<IdleInputDto> = action
                        .inputs
                        .iter()
                        .map(|spec| IdleInputDto {
                            item_id: spec.item_id,
                            quantity: spec.quantity,
                            available: stock.get(spec.item_id).copied().unwrap_or(0),
                        })
                        .collect();
                    let has_inputs = inputs.iter().all(|i| i.available >= i.quantity);

                    ProfessionActionDto {
                        id: action.id,
                        display_name: action.display_name,
                        required_level: action.required_level,
                        base_interval_ms: action.base_interval_ms,
                        effective_interval_ms: mods.effective_interval_ms,
                        base_xp: action.base_xp,
                        output_item_id: action.output_item_id,
                        output_quantity: action.output_quantity,
                        inputs,
                        node_mastery_level: node_mastery_level(&account.state, prof, action.id),
                        available_in_region: action.is_available_in_region(region),
                        level_met: level >= action.required_level,
                        has_inputs,
                    }
                })
                .collect();

            ProfessionDto {
                key: prof.key(),
                display_name: prof.display_name(),
                emoji: prof.emoji(),
                category: prof.category().display_name(),
                level,
                xp,
                next_level_xp,
                pool_xp: p_xp,
                max_pool_xp: p_max,
                pool_percent: p_pct,
                checkpoints_unlocked: checkpoints,
                actions,
            }
        })
        .collect();

    Ok(Json(IdleStateResponse {
        region: region.display_name().to_string(),
        biome: region.biome().display_name().to_string(),
        offline_cap_hours: effective_offline_cap_hours(&account.state),
        active_session: character.active_idle,
        preview,
        professions,
    }))
}

#[derive(Deserialize)]
pub struct StartIdleRequest {
    pub action_id: String,
}

#[derive(Serialize)]
pub struct StartIdleResponse {
    pub session: etheris_core::ActiveIdleSession,
    pub previous_settlement: Option<IdleSettlementDto>,
}

pub async fn post_idle_start(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<StartIdleRequest>,
) -> Result<Json<StartIdleResponse>, ApiError> {
    let mut character = require_alive_character(&state.db, &user.user_id).await?;
    if character.active_autofarm.is_some() {
        return Err(ApiError::BadRequest(
            "Você já possui um Auto-Farm ativo. Pare o Auto-Farm antes de iniciar uma atividade Idle."
                .to_string(),
        ));
    }

    let mut account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;

    let (previous, session) = start_character_idle(
        &mut character,
        &mut account.state,
        payload.action_id.trim(),
        Utc::now(),
    )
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

    Ok(Json(StartIdleResponse {
        session,
        previous_settlement: previous.map(IdleSettlementDto::from),
    }))
}

pub async fn post_idle_claim(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<IdleSettlementDto>, ApiError> {
    settle_idle_endpoint(state, user.user_id, IdleSettleMode::Continue).await
}

pub async fn post_idle_stop(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<IdleSettlementDto>, ApiError> {
    settle_idle_endpoint(
        state,
        user.user_id,
        IdleSettleMode::Stop(IdleStopReason::ManualStop),
    )
    .await
}

async fn settle_idle_endpoint(
    state: AppState,
    user_id: String,
    mode: IdleSettleMode,
) -> Result<Json<IdleSettlementDto>, ApiError> {
    let mut character = require_alive_character(&state.db, &user_id).await?;
    let mut account = state
        .db
        .accounts()
        .get_or_create_by_user(&user_id)
        .await
        .map_err(map_db_error)?;

    let report = settle_character_idle(&mut character, &mut account.state, Utc::now(), mode)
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

    Ok(Json(IdleSettlementDto::from(report)))
}

#[derive(Deserialize)]
pub struct SpendMasteryRequest {
    pub profession: String,
    pub action_id: String,
    pub amount: u64,
}

#[derive(Serialize)]
pub struct SpendMasteryResponse {
    pub profession: &'static str,
    pub action_id: String,
    pub pool_xp_spent: u64,
    pub node_level_before: u32,
    pub node_level_after: u32,
    pub lost_checkpoints: Vec<u8>,
}

pub async fn post_mastery_spend(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<SpendMasteryRequest>,
) -> Result<Json<SpendMasteryResponse>, ApiError> {
    let prof = ProfessionKind::from_str_flexible(&payload.profession).ok_or_else(|| {
        ApiError::BadRequest(format!("Profissão desconhecida: '{}'.", payload.profession))
    })?;

    let mut account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;

    let report = spend_mastery_pool(
        &mut account.state,
        prof,
        payload.action_id.trim(),
        payload.amount,
    )
    .map_err(|err| ApiError::BadRequest(err.to_string()))?;

    state
        .db
        .accounts()
        .save_checked(&mut account)
        .await
        .map_err(map_db_error)?;

    Ok(Json(SpendMasteryResponse {
        profession: report.profession.display_name(),
        action_id: report.action_id,
        pool_xp_spent: report.pool_xp_spent,
        node_level_before: report.node_level_before,
        node_level_after: report.node_level_after,
        lost_checkpoints: report
            .lost_checkpoints
            .into_iter()
            .map(|c| c.percent())
            .collect(),
    }))
}
