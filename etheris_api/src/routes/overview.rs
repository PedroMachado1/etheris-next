use axum::{
    extract::State,
    http::{header, HeaderValue, StatusCode},
    response::IntoResponse,
    Json,
};
use etheris_core::{
    effective_offline_cap_hours, purchase_lineage_upgrade, AccountState, FactionId, FactionRank,
    FallenCharacterSummary, LineageUpgradeKind, RelicInstance, MAX_FACTION_REPUTATION,
    MAX_RELIC_VAULT_SLOTS, MIN_FACTION_REPUTATION,
};
use etheris_database::{
    character_model::{CharacterModel, StatAttribute},
    equipment_service::{deposit_relic_to_vault, withdraw_relic_from_vault},
    idle_service::world_region_to_core,
};
use serde::{Deserialize, Serialize};

use crate::{
    auth::AuthUser,
    error::{map_db_error, ApiError},
    routes::require_alive_character,
    state::AppState,
};

#[derive(Serialize)]
pub struct LineageUpgradeDto {
    pub key: &'static str,
    pub display_name: &'static str,
    pub emoji: &'static str,
    pub description: &'static str,
    pub current_rank: u32,
    pub max_rank: u32,
    pub next_cost: Option<u64>,
}

#[derive(Serialize)]
pub struct EventLogEntryDto {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub kind: String,
    pub message: String,
}

#[derive(Serialize)]
pub struct FactionStandingDto {
    pub id: &'static str,
    pub display_name: &'static str,
    pub emoji: &'static str,
    pub description: &'static str,
    pub headquarters_region: String,
    pub reputation: i32,
    pub min_reputation: i32,
    pub max_reputation: i32,
    pub rank: FactionRank,
    pub rank_label: &'static str,
    pub discount_multiplier: f64,
    pub pledged: bool,
    pub rival_name: Option<String>,
}

#[derive(Serialize)]
pub struct AccountOverviewDto {
    pub generation: u32,
    pub lineage_points: u64,
    pub extra_offline_hours: u32,
    pub xp_multiplier_bonus: f64,
    pub starting_orbs: i64,
    pub offline_cap_hours: u32,
    pub max_relic_vault_slots: usize,
    pub upgrades: Vec<LineageUpgradeDto>,
    pub relic_vault: Vec<RelicInstance>,
    pub fallen_characters: Vec<FallenCharacterSummary>,
    pub event_log: Vec<EventLogEntryDto>,
    pub factions: Vec<FactionStandingDto>,
    pub pledged_faction: Option<&'static str>,
    pub unlocked_endings: Vec<&'static str>,
}

#[derive(Clone, Serialize)]
pub struct StatAttributeDto {
    pub value: i32,
    pub max: i32,
}

impl From<StatAttribute> for StatAttributeDto {
    fn from(value: StatAttribute) -> Self {
        Self {
            value: value.value,
            max: value.max,
        }
    }
}

impl From<etheris_common::Attribute> for StatAttributeDto {
    fn from(value: etheris_common::Attribute) -> Self {
        Self {
            value: value.value,
            max: value.max,
        }
    }
}

#[derive(Serialize)]
pub struct CharacterOverviewDto {
    pub id: String,
    pub name: String,
    pub generation: u32,
    pub pl: i64,
    pub orbs: i64,
    pub age: i32,
    pub region: String,
    pub region_name: String,
    pub biome_name: String,
    pub action_points: u32,
    pub max_action_points: u32,
    pub resistance: StatAttributeDto,
    pub vitality: StatAttributeDto,
    pub ether: StatAttributeDto,
    pub strength_level: u32,
    pub health_level: u32,
    pub intelligence_level: u32,
    pub knowledge_points: u32,
    pub relic_bag: Vec<RelicInstance>,
    pub has_active_idle: bool,
    pub has_active_autofarm: bool,
    pub version: u64,
}

#[derive(Serialize)]
pub struct OverviewResponse {
    pub account: AccountOverviewDto,
    pub character: Option<CharacterOverviewDto>,
}

fn upgrade_key(kind: LineageUpgradeKind) -> &'static str {
    match kind {
        LineageUpgradeKind::OfflineCap => "offline",
        LineageUpgradeKind::XpBonus => "xp",
        LineageUpgradeKind::StartingOrbs => "orbs",
    }
}

pub fn build_factions_standing_dtos(account: &AccountState) -> Vec<FactionStandingDto> {
    FactionId::ALL
        .iter()
        .copied()
        .map(|faction| {
            let reputation = account.factions.reputation(faction);
            let rank = account.factions.rank(faction);
            FactionStandingDto {
                id: faction.key(),
                display_name: faction.display_name(),
                emoji: faction.emoji(),
                description: faction.description(),
                headquarters_region: faction.headquarters().display_name().to_string(),
                reputation,
                min_reputation: MIN_FACTION_REPUTATION,
                max_reputation: MAX_FACTION_REPUTATION,
                rank,
                rank_label: rank.display_name(),
                discount_multiplier: rank.shop_discount_multiplier(),
                pledged: account.factions.pledged_faction == Some(faction),
                rival_name: faction.rival().map(|r| r.display_name().to_string()),
            }
        })
        .collect()
}

pub fn build_account_overview_dto(account: &AccountState) -> AccountOverviewDto {
    let upgrades = LineageUpgradeKind::ALL
        .iter()
        .copied()
        .map(|kind| LineageUpgradeDto {
            key: upgrade_key(kind),
            display_name: kind.display_name(),
            emoji: kind.emoji(),
            description: kind.description(),
            current_rank: kind.current_rank(&account.lineage_bonuses),
            max_rank: kind.max_rank(),
            next_cost: kind.next_cost(&account.lineage_bonuses),
        })
        .collect();

    let event_log = account
        .event_log
        .entries()
        .iter()
        .rev()
        .map(|entry| EventLogEntryDto {
            timestamp: entry.timestamp,
            kind: entry.kind.to_string(),
            message: entry.message.clone(),
        })
        .collect();

    let factions = build_factions_standing_dtos(account);
    let pledged_faction = account.factions.pledged_faction.map(|f| f.key());
    let unlocked_endings = account.unlocked_endings.iter().map(|e| e.key()).collect();

    AccountOverviewDto {
        generation: account.generation,
        lineage_points: account.lineage_points,
        extra_offline_hours: account.lineage_bonuses.extra_offline_hours,
        xp_multiplier_bonus: account.lineage_bonuses.xp_multiplier_bonus,
        starting_orbs: account.lineage_bonuses.starting_orbs,
        offline_cap_hours: effective_offline_cap_hours(account),
        max_relic_vault_slots: MAX_RELIC_VAULT_SLOTS,
        upgrades,
        relic_vault: account.relic_vault.clone(),
        fallen_characters: account.fallen_characters.iter().rev().cloned().collect(),
        event_log,
        factions,
        pledged_faction,
        unlocked_endings,
    }
}

pub fn build_character_overview_dto(ch: &CharacterModel) -> CharacterOverviewDto {
    let core_region = world_region_to_core(ch.region);
    CharacterOverviewDto {
        id: ch.id.to_hex(),
        name: ch.name.clone(),
        generation: ch.generation,
        pl: ch.pl,
        orbs: ch.orbs,
        age: ch.age(),
        region: format!("{:?}", ch.region),
        region_name: core_region.display_name().to_string(),
        biome_name: core_region.biome().display_name().to_string(),
        action_points: ch.action_points,
        max_action_points: ch.max_action_points,
        resistance: ch.stats.resistance.into(),
        vitality: ch.stats.vitality.into(),
        ether: ch.stats.ether.into(),
        strength_level: ch.stats.strength_level,
        health_level: ch.stats.health_level,
        intelligence_level: ch.stats.intelligence_level,
        knowledge_points: ch.knowledge_points,
        relic_bag: ch.relic_bag.clone(),
        has_active_idle: ch.active_idle.is_some(),
        has_active_autofarm: ch.active_autofarm.is_some(),
        version: ch.version,
    }
}

pub async fn get_overview(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<OverviewResponse>, ApiError> {
    let account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;
    let character_opt = state
        .db
        .characters()
        .get_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;

    let account_dto = build_account_overview_dto(&account.state);
    let character_dto = character_opt.as_ref().map(build_character_overview_dto);

    Ok(Json(OverviewResponse {
        account: account_dto,
        character: character_dto,
    }))
}

pub async fn get_avatar(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<impl IntoResponse, ApiError> {
    let character = require_alive_character(&state.db, &user.user_id).await?;
    let bytes = character.create_image_bufer().ok_or_else(|| {
        ApiError::NotFound("Avatar indisponível para este personagem.".to_string())
    })?;

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("image/png")),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("private, max-age=60"),
            ),
        ],
        bytes,
    ))
}

#[derive(Deserialize)]
pub struct LineageUpgradeRequest {
    pub upgrade: String,
}

#[derive(Serialize)]
pub struct LineageUpgradeResponse {
    pub display_name: &'static str,
    pub new_rank: u32,
    pub max_rank: u32,
    pub cost_paid: u64,
    pub remaining_points: u64,
}

pub async fn post_lineage_upgrade(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<LineageUpgradeRequest>,
) -> Result<Json<LineageUpgradeResponse>, ApiError> {
    let kind = LineageUpgradeKind::from_str_flexible(&payload.upgrade).ok_or_else(|| {
        ApiError::BadRequest(format!(
            "Upgrade de linhagem desconhecido: '{}'.",
            payload.upgrade
        ))
    })?;

    let mut account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;

    let receipt = purchase_lineage_upgrade(&mut account.state, kind)
        .map_err(|err| ApiError::BadRequest(err.to_string()))?;

    state
        .db
        .accounts()
        .save_checked(&mut account)
        .await
        .map_err(map_db_error)?;

    Ok(Json(LineageUpgradeResponse {
        display_name: receipt.kind.display_name(),
        new_rank: receipt.new_rank,
        max_rank: receipt.max_rank,
        cost_paid: receipt.cost_paid,
        remaining_points: receipt.remaining_points,
    }))
}

#[derive(Deserialize)]
pub struct RelicDepositRequest {
    pub query: String,
}

#[derive(Deserialize)]
pub struct RelicWithdrawRequest {
    pub slot: usize,
}

#[derive(Serialize)]
pub struct RelicTransferResponse {
    pub relic: RelicInstance,
}

pub async fn post_relic_deposit(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<RelicDepositRequest>,
) -> Result<Json<RelicTransferResponse>, ApiError> {
    let mut character = require_alive_character(&state.db, &user.user_id).await?;
    let mut account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;

    let relic = deposit_relic_to_vault(&mut character, &mut account.state, &payload.query)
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

    Ok(Json(RelicTransferResponse { relic }))
}

pub async fn post_relic_withdraw(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<RelicWithdrawRequest>,
) -> Result<Json<RelicTransferResponse>, ApiError> {
    let mut character = require_alive_character(&state.db, &user.user_id).await?;
    let mut account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;

    let relic = withdraw_relic_from_vault(&mut character, &mut account.state, payload.slot)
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

    Ok(Json(RelicTransferResponse { relic }))
}
