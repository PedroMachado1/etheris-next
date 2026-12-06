use axum::{extract::State, Json};
use chrono::Utc;
use etheris_core::{
    available_endings, check_prerequisites, compute_ending_lineage_bonuses, find_quest_flexible,
    xp_for_level, AccountState, EndingId, FactionId, QuestObjective, QuestScope, QuestStatus,
    SlayerTier, ALL_QUESTS, ALL_SLAYER_SHOP_ITEMS, SLAYER_REROLL_COST,
};
use etheris_data::items;
use etheris_database::{
    character_model::CharacterModel,
    combat_v2_service::{
        assign_character_slayer_contract, buy_slayer_shop_item, cancel_character_slayer_contract,
        reroll_character_slayer_contract,
    },
    equipment_service::boss_kind_to_key,
    idle_service::world_region_to_core,
    quest_service::{
        abandon_character_quest, build_quest_context_snapshot, deliver_character_quest_item,
        ensure_legacy_tags_migrated, start_character_quest,
    },
    session_service::{claim_sandbox_ending, pledge_faction_for_user},
};
use serde::{Deserialize, Serialize};

use crate::{
    auth::AuthUser,
    error::{map_db_error, map_session_error, ApiError},
    routes::{
        build_cockpit_with_character,
        cockpit::{build_active_contract_dto, ActiveSlayerContractDto, CockpitResponse},
        overview::{build_factions_standing_dtos, FactionStandingDto},
        require_alive_character_and_account,
    },
    state::AppState,
};

#[derive(Serialize)]
pub struct QuestObjectiveDto {
    pub id: String,
    pub description: String,
    pub current: u32,
    pub required: u32,
    pub done: bool,
}

#[derive(Serialize)]
pub struct QuestDto {
    pub id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub category_emoji: &'static str,
    pub scope: &'static str,
    pub description: &'static str,
    pub status: &'static str,
    pub locked_reason: Option<String>,
    pub can_deliver: bool,
    pub objectives: Vec<QuestObjectiveDto>,
    pub rewards_summary: Vec<String>,
}

#[derive(Serialize)]
pub struct QuestsResponse {
    pub quests: Vec<QuestDto>,
}

#[derive(Serialize)]
pub struct QuestActionResponse {
    pub message: String,
    pub quests: QuestsResponse,
    pub cockpit: CockpitResponse,
}

#[derive(Debug, Deserialize)]
pub struct QuestIdRequest {
    pub quest_id: String,
}

#[derive(Serialize)]
pub struct EndingStatusDto {
    pub id: &'static str,
    pub display_name: &'static str,
    pub emoji: &'static str,
    pub summary: &'static str,
    pub lineage_bonus_description: &'static str,
    pub unlocked: bool,
    pub eligible: bool,
    pub missing_requirements: Vec<String>,
}

#[derive(Serialize)]
pub struct FactionsResponse {
    pub factions: Vec<FactionStandingDto>,
    pub pledged_faction: Option<&'static str>,
    pub endings: Vec<EndingStatusDto>,
    pub unlocked_endings: Vec<&'static str>,
    pub lineage_ending_bonuses: Vec<String>,
}

#[derive(Serialize)]
pub struct FactionActionResponse {
    pub message: String,
    pub factions: FactionsResponse,
    pub cockpit: CockpitResponse,
}

#[derive(Debug, Deserialize)]
pub struct PledgeFactionRequest {
    pub faction_id: String,
}

#[derive(Debug, Deserialize)]
pub struct ClaimEndingRequest {
    pub ending_id: String,
}

#[derive(Serialize)]
pub struct SlayerTierInfoDto {
    pub key: &'static str,
    pub display_name: &'static str,
    pub emoji: &'static str,
    pub required_level: u32,
    pub required_pl: i64,
    pub unlocked: bool,
}

#[derive(Serialize)]
pub struct SlayerShopItemDto {
    pub item_id: &'static str,
    pub display_name: &'static str,
    pub coin_cost: u64,
    pub quantity: usize,
    pub description: &'static str,
    pub affordable: bool,
}

#[derive(Serialize)]
pub struct SlayerOverviewResponse {
    pub level: u32,
    pub xp: u64,
    pub next_level_xp: u64,
    pub coins: u64,
    pub completed_contracts: u32,
    pub streak: u32,
    pub reroll_cost: u64,
    pub active_contract: Option<ActiveSlayerContractDto>,
    pub tiers: Vec<SlayerTierInfoDto>,
    pub shop_items: Vec<SlayerShopItemDto>,
}

#[derive(Serialize)]
pub struct SlayerActionResponse {
    pub message: String,
    pub slayer: SlayerOverviewResponse,
    pub cockpit: CockpitResponse,
}

#[derive(Debug, Default, Deserialize)]
pub struct SlayerContractRequest {
    #[serde(default)]
    pub tier: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SlayerBuyRequest {
    pub item_id: String,
}

fn slayer_tier_key(tier: SlayerTier) -> &'static str {
    match tier {
        SlayerTier::Easy => "easy",
        SlayerTier::Medium => "medium",
        SlayerTier::Hard => "hard",
        SlayerTier::Elite => "elite",
    }
}

pub fn build_quests_response(character: &CharacterModel, account: &AccountState) -> QuestsResponse {
    let snapshot = build_quest_context_snapshot(character, account);
    let current_core = world_region_to_core(character.region);

    let quests = ALL_QUESTS
        .iter()
        .map(|q| {
            let world_completed = q.scope == QuestScope::World
                && account.world_quests_completed.iter().any(|id| id == q.id);
            let entry_opt = character.quests.get(q.id);

            let (status, locked_reason) = if world_completed
                || entry_opt.is_some_and(|e| e.status == QuestStatus::Completed)
            {
                ("completed", None)
            } else if entry_opt.is_some_and(|e| e.status == QuestStatus::Active) {
                ("active", None)
            } else if let Err(missing) = check_prerequisites(q, &snapshot) {
                ("locked", Some(missing.join(" · ")))
            } else {
                ("available", None)
            };

            let mut can_deliver = false;
            let objectives = q
                .stages
                .iter()
                .enumerate()
                .map(|(idx, stage)| {
                    let target = stage.objective.target_count();
                    let (current, done) = if status == "completed" {
                        (target, true)
                    } else if status == "active" {
                        let entry = entry_opt.expect("active status guarantees entry");
                        if idx < entry.stage_index {
                            (target, true)
                        } else if idx == entry.stage_index {
                            match stage.objective {
                                QuestObjective::DeliverItem {
                                    item_id,
                                    quantity,
                                    required_region,
                                    ..
                                } => {
                                    let avail: u32 = character
                                        .inventory
                                        .iter()
                                        .filter(|i| i.identifier == item_id)
                                        .map(|i| i.quantity as u32)
                                        .sum();
                                    let region_ok =
                                        required_region.is_none_or(|r| r == current_core);
                                    if avail >= quantity as u32 && region_ok {
                                        can_deliver = true;
                                    }
                                    (avail.min(target), false)
                                }
                                _ => (entry.stage_progress.min(target), false),
                            }
                        } else {
                            (0, false)
                        }
                    } else {
                        (0, false)
                    };

                    QuestObjectiveDto {
                        id: stage.id.to_string(),
                        description: stage.objective.description().to_string(),
                        current,
                        required: target,
                        done,
                    }
                })
                .collect();

            let mut rewards_summary = Vec::new();
            if q.rewards.orbs > 0 {
                rewards_summary.push(format!("+{} ◎ Orbs", q.rewards.orbs));
            }
            if q.rewards.xp > 0 {
                rewards_summary.push(format!("+{} XP", q.rewards.xp));
            }
            if q.rewards.lineage_points > 0 {
                rewards_summary.push(format!("+{} pts Linhagem", q.rewards.lineage_points));
            }
            for &(item_id, qty) in q.rewards.items {
                let name = items::get_item(item_id)
                    .map(|i| i.display_name)
                    .unwrap_or(item_id);
                rewards_summary.push(format!("{qty}x {name}"));
            }
            if let Some(lore) = q.rewards.lore_unlock {
                rewards_summary.push(format!("Lore: {lore}"));
            }

            QuestDto {
                id: q.id,
                title: q.title,
                category: q.category.display_name(),
                category_emoji: q.category.emoji(),
                scope: q.scope.display_name(),
                description: q.summary,
                status,
                locked_reason,
                can_deliver,
                objectives,
                rewards_summary,
            }
        })
        .collect();

    QuestsResponse { quests }
}

pub fn build_factions_response(
    account: &AccountState,
    defeated_bosses: &[String],
) -> FactionsResponse {
    let standings = build_factions_standing_dtos(account);
    let eligibilities = available_endings(account, defeated_bosses);
    let endings = eligibilities
        .into_iter()
        .map(|el| {
            let unlocked = account.unlocked_endings.contains(&el.ending);
            EndingStatusDto {
                id: el.ending.key(),
                display_name: el.ending.display_name(),
                emoji: el.ending.emoji(),
                summary: el.ending.summary(),
                lineage_bonus_description: el.ending.lineage_bonus_description(),
                unlocked,
                eligible: !unlocked && el.eligible,
                missing_requirements: el.missing_requirements,
            }
        })
        .collect();

    let bonuses = compute_ending_lineage_bonuses(&account.unlocked_endings);
    let mut bonus_lines = Vec::new();
    if bonuses.xp_multiplier_bonus > 0.0 {
        bonus_lines.push(format!(
            "+{}% XP global de profissões",
            (bonuses.xp_multiplier_bonus * 100.0).round() as i64
        ));
    }
    if bonuses.mastery_xp_bonus > 0.0 {
        bonus_lines.push(format!(
            "+{}% XP de Maestria",
            (bonuses.mastery_xp_bonus * 100.0).round() as i64
        ));
    }
    if bonuses.orb_reward_bonus > 0.0 {
        bonus_lines.push(format!(
            "+{}% Orbs em batalhas e dungeons",
            (bonuses.orb_reward_bonus * 100.0).round() as i64
        ));
    }
    if bonuses.combat_damage_bonus > 0.0 {
        bonus_lines.push(format!(
            "+{}% dano em combate de grupo",
            (bonuses.combat_damage_bonus * 100.0).round() as i64
        ));
    }
    if bonuses.starting_orbs_bonus > 0 {
        bonus_lines.push(format!(
            "+{} ◎ Orbs iniciais por geração",
            bonuses.starting_orbs_bonus
        ));
    }
    if bonuses.extra_offline_hours > 0 {
        bonus_lines.push(format!("+{}h no teto offline", bonuses.extra_offline_hours));
    }
    if bonuses.faction_reputation_bonus > 0.0 {
        bonus_lines.push(format!(
            "+{}% reputação recebida com facções",
            (bonuses.faction_reputation_bonus * 100.0).round() as i64
        ));
    }

    FactionsResponse {
        factions: standings,
        pledged_faction: account.factions.pledged_faction.map(|f| f.key()),
        endings,
        unlocked_endings: account.unlocked_endings.iter().map(|e| e.key()).collect(),
        lineage_ending_bonuses: bonus_lines,
    }
}

pub fn build_slayer_overview(character: &CharacterModel) -> SlayerOverviewResponse {
    let level = character.slayer.level();
    let pl = character.pl;
    let tiers = SlayerTier::ALL
        .iter()
        .copied()
        .map(|t| SlayerTierInfoDto {
            key: slayer_tier_key(t),
            display_name: t.display_name(),
            emoji: t.emoji(),
            required_level: t.required_slayer_level(),
            required_pl: t.required_pl_alternative(),
            unlocked: t.is_unlocked(level, pl),
        })
        .collect();

    let shop_items = ALL_SLAYER_SHOP_ITEMS
        .iter()
        .map(|it| SlayerShopItemDto {
            item_id: it.item_id,
            display_name: it.display_name,
            coin_cost: it.coin_cost,
            quantity: it.quantity,
            description: it.description,
            affordable: character.slayer.coins >= it.coin_cost,
        })
        .collect();

    SlayerOverviewResponse {
        level,
        xp: character.slayer.xp,
        next_level_xp: xp_for_level((level + 1).min(99)),
        coins: character.slayer.coins,
        completed_contracts: character.slayer.completed_contracts,
        streak: character.slayer.streak,
        reroll_cost: SLAYER_REROLL_COST,
        active_contract: character
            .slayer
            .active_contract
            .as_ref()
            .map(build_active_contract_dto),
        tiers,
        shop_items,
    }
}

pub async fn get_quests(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<QuestsResponse>, ApiError> {
    let (mut character, account) =
        require_alive_character_and_account(&state.db, &user.user_id).await?;
    ensure_legacy_tags_migrated(&mut character, Utc::now());
    Ok(Json(build_quests_response(&character, &account.state)))
}

pub async fn post_quest_start(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<QuestIdRequest>,
) -> Result<Json<QuestActionResponse>, ApiError> {
    let quest = find_quest_flexible(&body.quest_id)
        .ok_or_else(|| ApiError::NotFound(format!("Quest `{}` não encontrada.", body.quest_id)))?;

    let (mut character, mut account) =
        require_alive_character_and_account(&state.db, &user.user_id).await?;
    let acc_before = account.state.clone();
    let now = Utc::now();
    ensure_legacy_tags_migrated(&mut character, now);

    let update = start_character_quest(&mut character, &mut account.state, quest.id, now, false)
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;

    let acc_dirty = account.state != acc_before;
    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;
    if acc_dirty {
        state
            .db
            .accounts()
            .save_checked(&mut account)
            .await
            .map_err(map_db_error)?;
    }

    let message = if update.completed.is_some() {
        format!("✅ Quest {} {} concluída!", quest.emoji, quest.title)
    } else {
        format!("📜 Quest {} {} iniciada!", quest.emoji, quest.title)
    };

    let quests = build_quests_response(&character, &account.state);
    let cockpit = build_cockpit_with_character(&state.db, &user.user_id, Some(&character)).await?;

    Ok(Json(QuestActionResponse {
        message,
        quests,
        cockpit,
    }))
}

pub async fn post_quest_deliver(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<QuestIdRequest>,
) -> Result<Json<QuestActionResponse>, ApiError> {
    let quest = find_quest_flexible(&body.quest_id)
        .ok_or_else(|| ApiError::NotFound(format!("Quest `{}` não encontrada.", body.quest_id)))?;

    let (mut character, mut account) =
        require_alive_character_and_account(&state.db, &user.user_id).await?;
    let acc_before = account.state.clone();
    let now = Utc::now();

    let (item_id, qty, update) =
        deliver_character_quest_item(&mut character, &mut account.state, quest.id, now)
            .map_err(|e| ApiError::BadRequest(e.to_string()))?;

    let acc_dirty = account.state != acc_before;
    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;
    if acc_dirty {
        state
            .db
            .accounts()
            .save_checked(&mut account)
            .await
            .map_err(map_db_error)?;
    }

    let item_name = items::get_item(&item_id)
        .map(|i| i.display_name)
        .unwrap_or(item_id.as_str());

    let message = if update.completed.is_some() {
        format!(
            "🏆 Entregou {qty}x {item_name} e concluiu {} {}!",
            quest.emoji, quest.title
        )
    } else {
        format!(
            "📦 Entregou {qty}x {item_name} para {} {}!",
            quest.emoji, quest.title
        )
    };

    let quests = build_quests_response(&character, &account.state);
    let cockpit = build_cockpit_with_character(&state.db, &user.user_id, Some(&character)).await?;

    Ok(Json(QuestActionResponse {
        message,
        quests,
        cockpit,
    }))
}

pub async fn post_quest_abandon(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<QuestIdRequest>,
) -> Result<Json<QuestActionResponse>, ApiError> {
    let quest = find_quest_flexible(&body.quest_id)
        .ok_or_else(|| ApiError::NotFound(format!("Quest `{}` não encontrada.", body.quest_id)))?;

    let (mut character, account) =
        require_alive_character_and_account(&state.db, &user.user_id).await?;
    abandon_character_quest(&mut character, quest.id)
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;

    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;

    let quests = build_quests_response(&character, &account.state);
    let cockpit = build_cockpit_with_character(&state.db, &user.user_id, Some(&character)).await?;

    Ok(Json(QuestActionResponse {
        message: format!("🗑️ Quest {} {} abandonada.", quest.emoji, quest.title),
        quests,
        cockpit,
    }))
}

fn defeated_boss_keys(character: Option<&CharacterModel>) -> Vec<String> {
    character
        .map(|ch| {
            ch.defeated_bosses
                .iter()
                .map(|b| boss_kind_to_key(*b).to_string())
                .collect()
        })
        .unwrap_or_default()
}

pub async fn get_factions(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<FactionsResponse>, ApiError> {
    let account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;
    let character = state
        .db
        .characters()
        .get_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;
    let bosses = defeated_boss_keys(character.as_ref());
    Ok(Json(build_factions_response(&account.state, &bosses)))
}

pub async fn post_faction_pledge(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<PledgeFactionRequest>,
) -> Result<Json<FactionActionResponse>, ApiError> {
    let faction = FactionId::from_str_flexible(&body.faction_id).ok_or_else(|| {
        ApiError::NotFound(format!("Facção `{}` não reconhecida.", body.faction_id))
    })?;

    let account = pledge_faction_for_user(&state.db, &user.user_id, faction)
        .await
        .map_err(map_session_error)?;
    let character = state
        .db
        .characters()
        .get_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;
    let bosses = defeated_boss_keys(character.as_ref());

    let factions = build_factions_response(&account.state, &bosses);
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, character.as_ref()).await?;

    Ok(Json(FactionActionResponse {
        message: format!(
            "🏴 Juramento prestado à {} {}!",
            faction.emoji(),
            faction.display_name()
        ),
        factions,
        cockpit,
    }))
}

pub async fn post_claim_ending(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<ClaimEndingRequest>,
) -> Result<Json<FactionActionResponse>, ApiError> {
    let ending = EndingId::from_str_flexible(&body.ending_id)
        .ok_or_else(|| ApiError::NotFound(format!("Final `{}` não encontrado.", body.ending_id)))?;

    let report = claim_sandbox_ending(&state.db, &user.user_id, ending)
        .await
        .map_err(map_session_error)?;

    let (character, account) =
        require_alive_character_and_account(&state.db, &user.user_id).await?;
    let bosses = defeated_boss_keys(Some(&character));

    let factions = build_factions_response(&account.state, &bosses);
    let cockpit = build_cockpit_with_character(&state.db, &user.user_id, Some(&character)).await?;

    Ok(Json(FactionActionResponse {
        message: format!(
            "👑 Final desbloqueado: {} {} (+{} pts de Linhagem)!",
            ending.emoji(),
            ending.display_name(),
            report.lineage_points_awarded
        ),
        factions,
        cockpit,
    }))
}

pub async fn get_slayer(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<SlayerOverviewResponse>, ApiError> {
    let (character, _) = require_alive_character_and_account(&state.db, &user.user_id).await?;
    Ok(Json(build_slayer_overview(&character)))
}

fn parse_optional_tier(tier: Option<&str>) -> Result<Option<SlayerTier>, ApiError> {
    match tier.map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => SlayerTier::from_str_flexible(raw)
            .map(Some)
            .ok_or_else(|| ApiError::BadRequest(format!("Tier Slayer `{raw}` inválido."))),
        None => Ok(None),
    }
}

pub async fn post_slayer_contract(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<SlayerContractRequest>,
) -> Result<Json<SlayerActionResponse>, ApiError> {
    let tier = parse_optional_tier(body.tier.as_deref())?;
    let (mut character, _) = require_alive_character_and_account(&state.db, &user.user_id).await?;
    let contract = assign_character_slayer_contract(&mut character, tier, Utc::now())
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;
    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;

    let slayer = build_slayer_overview(&character);
    let cockpit = build_cockpit_with_character(&state.db, &user.user_id, Some(&character)).await?;

    Ok(Json(SlayerActionResponse {
        message: format!(
            "🎯 Contrato Slayer ({}) aceito: caçar {}x {} em {}!",
            contract.tier.display_name(),
            contract.required_kills,
            contract.enemy_name,
            contract.region.display_name()
        ),
        slayer,
        cockpit,
    }))
}

pub async fn post_slayer_reroll(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<SlayerActionResponse>, ApiError> {
    let (mut character, _) = require_alive_character_and_account(&state.db, &user.user_id).await?;
    let contract = reroll_character_slayer_contract(&mut character, None, Utc::now())
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;
    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;

    let slayer = build_slayer_overview(&character);
    let cockpit = build_cockpit_with_character(&state.db, &user.user_id, Some(&character)).await?;

    Ok(Json(SlayerActionResponse {
        message: format!(
            "🎲 Novo contrato Slayer sorteado: {}x {} em {}!",
            contract.required_kills,
            contract.enemy_name,
            contract.region.display_name()
        ),
        slayer,
        cockpit,
    }))
}

pub async fn post_slayer_cancel(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<SlayerActionResponse>, ApiError> {
    let (mut character, _) = require_alive_character_and_account(&state.db, &user.user_id).await?;
    let cancelled = cancel_character_slayer_contract(&mut character)
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;
    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;

    let slayer = build_slayer_overview(&character);
    let cockpit = build_cockpit_with_character(&state.db, &user.user_id, Some(&character)).await?;

    Ok(Json(SlayerActionResponse {
        message: format!(
            "❌ Contrato contra {} cancelado (sequência zerada).",
            cancelled.enemy_name
        ),
        slayer,
        cockpit,
    }))
}

pub async fn post_slayer_buy(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<SlayerBuyRequest>,
) -> Result<Json<SlayerActionResponse>, ApiError> {
    let (mut character, _) = require_alive_character_and_account(&state.db, &user.user_id).await?;
    let shop_item = buy_slayer_shop_item(&mut character, &body.item_id)
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;
    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;

    let slayer = build_slayer_overview(&character);
    let cockpit = build_cockpit_with_character(&state.db, &user.user_id, Some(&character)).await?;

    Ok(Json(SlayerActionResponse {
        message: format!(
            "🛒 Comprou {}x {} por {} 🪙 Slayer Coins!",
            shop_item.quantity, shop_item.display_name, shop_item.coin_cost
        ),
        slayer,
        cockpit,
    }))
}
