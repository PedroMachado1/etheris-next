use std::collections::BTreeMap;

use axum::{extract::State, Json};
use chrono::{DateTime, Utc};
use etheris_common::clear_string;
use etheris_core::shop_discount_multiplier_for_region;
use etheris_data::items::{self, recipes::ALL_RECIPES, ui_category};
use etheris_database::{
    character_model::CharacterModel,
    idle_service::world_region_to_core,
    pvp_model::{PvpChallengeModel, PvpChallengeStatus},
    session_service::{
        consume_or_use_item, craft_recipe, pvp_accept_challenge, pvp_create_challenge,
        pvp_decline_challenge, pvp_execute_turn, read_lore_item, send_orbs_or_item, shop_buy,
        shop_sell, work_city, LorePageView, SocialTransfer,
    },
};
use serde::{Deserialize, Serialize};

use crate::{
    auth::AuthUser,
    error::{map_db_error, map_session_error, ApiError},
    routes::{
        build_cockpit_with_character,
        cockpit::{build_battle_session_dto, BattleSessionDto, CockpitResponse},
        describe_item, parse_battle_turn_action, require_alive_character_and_account,
        ui_category_key, BattleTurnActionDto, CharacterActionResult,
    },
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct UseInventoryRequest {
    pub item_id: String,
    #[serde(default = "default_qty_one")]
    pub quantity: usize,
    #[serde(default)]
    pub target_member_id: Option<String>,
}

fn default_qty_one() -> usize {
    1
}

#[derive(Debug, Deserialize)]
pub struct ReadLoreRequest {
    pub item_id: String,
}

#[derive(Serialize)]
pub struct LorePageDto {
    pub title: String,
    pub content: String,
}

impl From<LorePageView> for LorePageDto {
    fn from(value: LorePageView) -> Self {
        Self {
            title: value.title,
            content: value.content,
        }
    }
}

#[derive(Serialize)]
pub struct ReadLoreResponse {
    pub title: String,
    pub pages: Vec<LorePageDto>,
    pub message: String,
    pub cockpit: CockpitResponse,
}

#[derive(Serialize)]
pub struct CraftIngredientDto {
    pub item_id: &'static str,
    pub display_name: &'static str,
    pub quantity: usize,
    pub available: usize,
}

#[derive(Serialize)]
pub struct CraftRecipeDto {
    pub output_item_id: &'static str,
    pub display_name: &'static str,
    pub output_quantity: usize,
    pub ingredients: Vec<CraftIngredientDto>,
    pub can_craft: bool,
}

#[derive(Serialize)]
pub struct CraftOverviewResponse {
    pub recipes: Vec<CraftRecipeDto>,
}

#[derive(Debug, Deserialize)]
pub struct CraftRequest {
    pub output_item_id: String,
    #[serde(default = "default_qty_one")]
    pub quantity: usize,
}

#[derive(Serialize)]
pub struct CityShopItemDto {
    pub item_id: String,
    pub display_name: String,
    pub category: &'static str,
    pub base_price: i64,
    pub effective_price: i64,
    pub description: String,
    pub owned: usize,
}

#[derive(Serialize)]
pub struct CitySellableItemDto {
    pub item_id: String,
    pub display_name: String,
    pub category: &'static str,
    pub quantity: usize,
    pub unit_sell_price: i64,
}

#[derive(Serialize)]
pub struct CityOverviewResponse {
    pub is_city: bool,
    pub region_name: String,
    pub discount_multiplier: f64,
    pub sell_multiplier: f64,
    pub work_ap_cost: u32,
    pub work_wage_range: [i64; 2],
    pub work_cooldown_secs: i64,
    pub shop_items: Vec<CityShopItemDto>,
    pub sellable_items: Vec<CitySellableItemDto>,
}

#[derive(Serialize)]
pub struct CityActionResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orbs_gained: Option<i64>,
    pub message: String,
    pub city: CityOverviewResponse,
    pub cockpit: CockpitResponse,
}

#[derive(Debug, Deserialize)]
pub struct CityTradeRequest {
    pub item_id: String,
    #[serde(default = "default_qty_one")]
    pub quantity: usize,
}

#[derive(Debug, Deserialize)]
pub struct SocialSendRequest {
    pub target_user_id: String,
    pub kind: String,
    #[serde(default)]
    pub amount: Option<i64>,
    #[serde(default)]
    pub item_id: Option<String>,
}

#[derive(Serialize)]
pub struct PvpChallengeDto {
    pub id: String,
    pub challenger_user_id: String,
    pub challenger_name: String,
    pub target_user_id: String,
    pub target_name: String,
    pub wager_orbs: i64,
    pub casual: bool,
    pub status: &'static str,
    pub created_at: DateTime<Utc>,
    pub is_incoming: bool,
}

#[derive(Serialize)]
pub struct PvpMatchDto {
    pub match_id: String,
    pub opponent_user_id: String,
    pub opponent_name: String,
    pub is_my_turn: bool,
    pub battle: BattleSessionDto,
}

#[derive(Serialize)]
pub struct PvpOverviewResponse {
    pub challenges: Vec<PvpChallengeDto>,
    pub active_match: Option<PvpMatchDto>,
}

#[derive(Serialize)]
pub struct PvpActionResponse {
    pub message: String,
    pub pvp: PvpOverviewResponse,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cockpit: Option<CockpitResponse>,
}

#[derive(Debug, Deserialize)]
pub struct PvpChallengeRequest {
    pub target_user_id: String,
    #[serde(default)]
    pub wager_orbs: i64,
    #[serde(default = "default_casual_true")]
    pub casual: bool,
}

fn default_casual_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
pub struct PvpChallengeIdRequest {
    pub challenge_id: String,
}

#[derive(Debug, Deserialize)]
pub struct PvpTurnRequest {
    pub match_id: String,
    pub action: BattleTurnActionDto,
}

async fn load_work_cooldown_secs(
    db: &etheris_database::EtherisDatabase,
    user_id: &str,
) -> Result<i64, ApiError> {
    let cd = db
        .cooldowns()
        .get_user_cooldown(user_id.to_string(), "WORK".to_string())
        .await
        .map_err(map_db_error)?;
    Ok(cd
        .map(|c| (c.ends_at.0 - Utc::now()).num_seconds().max(0))
        .unwrap_or(0))
}

pub fn build_city_overview(
    character: &CharacterModel,
    account: &etheris_core::AccountState,
    work_cooldown_secs: i64,
) -> CityOverviewResponse {
    let Some(city) = character.region.city() else {
        return CityOverviewResponse {
            is_city: false,
            region_name: character.region.to_string(),
            discount_multiplier: 1.0,
            sell_multiplier: 0.0,
            work_ap_cost: 0,
            work_wage_range: [0, 0],
            work_cooldown_secs,
            shop_items: Vec::new(),
            sellable_items: Vec::new(),
        };
    };

    let stock = character.inventory_stock_map();
    let discount_multiplier =
        shop_discount_multiplier_for_region(account, world_region_to_core(character.region));

    let shop_items = city
        .shop_items
        .iter()
        .filter_map(|si| {
            let item = items::get_item(&si.identifier)?;
            let effective_price = ((si.price as f64) * discount_multiplier).round().max(1.0) as i64;
            let owned = stock.get(item.identifier).copied().unwrap_or(0);
            Some(CityShopItemDto {
                item_id: item.identifier.to_string(),
                display_name: item.display_name.to_string(),
                category: ui_category_key(ui_category(&item)),
                base_price: si.price,
                effective_price,
                description: si
                    .description
                    .clone()
                    .unwrap_or_else(|| describe_item(&item)),
                owned,
            })
        })
        .collect();

    let mut sell_agg: BTreeMap<String, usize> = BTreeMap::new();
    for inv in &character.inventory {
        *sell_agg.entry(inv.identifier.clone()).or_insert(0) += inv.quantity;
    }

    let sellable_items = sell_agg
        .into_iter()
        .filter_map(|(item_id, quantity)| {
            if quantity == 0 {
                return None;
            }
            let item = items::get_item(&item_id)?;
            if !item.purchase_properties.is_sellable || item.purchase_properties.base_sell_price < 1
            {
                return None;
            }
            let unit_sell_price = ((item.purchase_properties.base_sell_price as f32
                * city.sell_multiplier)
                .round() as i64)
                .max(1);
            Some(CitySellableItemDto {
                item_id,
                display_name: item.display_name.to_string(),
                category: ui_category_key(ui_category(&item)),
                quantity,
                unit_sell_price,
            })
        })
        .collect();

    CityOverviewResponse {
        is_city: true,
        region_name: character.region.to_string(),
        discount_multiplier,
        sell_multiplier: city.sell_multiplier as f64,
        work_ap_cost: city.work_ap_cost,
        work_wage_range: [city.wage.0, city.wage.1],
        work_cooldown_secs,
        shop_items,
        sellable_items,
    }
}

fn pvp_status_str(status: PvpChallengeStatus) -> &'static str {
    match status {
        PvpChallengeStatus::Pending => "pending",
        PvpChallengeStatus::Active => "active",
        PvpChallengeStatus::Completed => "finished",
        PvpChallengeStatus::Declined
        | PvpChallengeStatus::Cancelled
        | PvpChallengeStatus::Expired => "declined",
    }
}

fn build_pvp_overview_from_list(
    user_id: &str,
    char_version: u64,
    list: &[PvpChallengeModel],
) -> PvpOverviewResponse {
    let challenges = list
        .iter()
        .map(|c| PvpChallengeDto {
            id: c.challenge_id.clone(),
            challenger_user_id: c.challenger_user_id.clone(),
            challenger_name: c.challenger_name.clone(),
            target_user_id: c.challenged_user_id.clone(),
            target_name: c.challenged_name.clone(),
            wager_orbs: c.wager_orbs,
            casual: !c.has_consequences,
            status: pvp_status_str(c.status),
            created_at: c.created_at.0,
            is_incoming: c.challenged_user_id == user_id && c.status == PvpChallengeStatus::Pending,
        })
        .collect();

    let active_match = list
        .iter()
        .find(|c| c.status == PvpChallengeStatus::Active && c.battle.is_some())
        .and_then(|c| {
            let battle = c.battle.as_ref()?;
            let is_p2 = c.challenged_user_id == user_id;
            let (opp_id, opp_name) = c.opponent_of(user_id)?;
            Some(PvpMatchDto {
                match_id: c.challenge_id.clone(),
                opponent_user_id: opp_id.to_string(),
                opponent_name: opp_name.to_string(),
                is_my_turn: c.current_turn_user_id.as_deref() == Some(user_id),
                battle: build_battle_session_dto(battle, char_version, is_p2),
            })
        });

    PvpOverviewResponse {
        challenges,
        active_match,
    }
}

async fn load_pvp_overview(
    db: &etheris_database::EtherisDatabase,
    user_id: &str,
    char_version: u64,
) -> Result<PvpOverviewResponse, ApiError> {
    let list = db
        .pvp_challenges()
        .list_for_user(user_id, 20)
        .await
        .map_err(map_db_error)?;
    Ok(build_pvp_overview_from_list(user_id, char_version, &list))
}

pub async fn post_inventory_use(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<UseInventoryRequest>,
) -> Result<Json<CharacterActionResult>, ApiError> {
    let qty = body.quantity.max(1);
    let outcome = consume_or_use_item(
        &state.db,
        &user.user_id,
        &body.item_id,
        qty,
        body.target_member_id.as_deref(),
    )
    .await
    .map_err(map_session_error)?;

    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(CharacterActionResult {
        message: outcome.message,
        cockpit,
    }))
}

pub async fn post_inventory_read(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<ReadLoreRequest>,
) -> Result<Json<ReadLoreResponse>, ApiError> {
    let outcome = read_lore_item(&state.db, &user.user_id, &body.item_id, true)
        .await
        .map_err(map_session_error)?;

    let mut message = format!("📜 Leu `{}`.", outcome.title);
    if outcome.translator_consumed {
        message.push_str(" Tradutor Etéreo usado e novo texto decifrado no códice!");
    } else if outcome.newly_discovered {
        message.push_str(" Nova entrada de lore registrada!");
    }

    let pages = outcome.pages.into_iter().map(LorePageDto::from).collect();
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;

    Ok(Json(ReadLoreResponse {
        title: outcome.title,
        pages,
        message,
        cockpit,
    }))
}

pub async fn get_craft(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<CraftOverviewResponse>, ApiError> {
    let (character, _) = require_alive_character_and_account(&state.db, &user.user_id).await?;
    let stock = character.inventory_stock_map();

    let recipes = ALL_RECIPES
        .iter()
        .filter_map(|recipe| {
            let output = items::get_item(recipe.output)?;
            let mut can_craft = true;
            let ingredients = recipe
                .ingredients
                .iter()
                .map(|ing| {
                    let ing_name = items::get_item(ing.item)
                        .map(|i| i.display_name)
                        .unwrap_or(ing.item);
                    let available = stock.get(ing.item).copied().unwrap_or(0);
                    if available < ing.quantity {
                        can_craft = false;
                    }
                    CraftIngredientDto {
                        item_id: ing.item,
                        display_name: ing_name,
                        quantity: ing.quantity,
                        available,
                    }
                })
                .collect();

            Some(CraftRecipeDto {
                output_item_id: recipe.output,
                display_name: output.display_name,
                output_quantity: recipe.output_quantity,
                ingredients,
                can_craft,
            })
        })
        .collect();

    Ok(Json(CraftOverviewResponse { recipes }))
}

pub async fn post_craft(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<CraftRequest>,
) -> Result<Json<CharacterActionResult>, ApiError> {
    let qty = body.quantity.max(1);
    let outcome = craft_recipe(&state.db, &user.user_id, &body.output_item_id, qty)
        .await
        .map_err(map_session_error)?;

    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(CharacterActionResult {
        message: format!(
            "🔨 Produziu {}x {}!",
            outcome.output_quantity, outcome.display_name
        ),
        cockpit,
    }))
}

pub async fn get_city(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<CityOverviewResponse>, ApiError> {
    let (character, account) =
        require_alive_character_and_account(&state.db, &user.user_id).await?;
    let work_cd = load_work_cooldown_secs(&state.db, &user.user_id).await?;
    Ok(Json(build_city_overview(
        &character,
        &account.state,
        work_cd,
    )))
}

pub async fn post_city_buy(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<CityTradeRequest>,
) -> Result<Json<CityActionResponse>, ApiError> {
    let qty = body.quantity.max(1);
    let outcome = shop_buy(&state.db, &user.user_id, &body.item_id, qty)
        .await
        .map_err(map_session_error)?;

    let account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;
    let work_cd = load_work_cooldown_secs(&state.db, &user.user_id).await?;
    let city = build_city_overview(&outcome.character, &account.state, work_cd);
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;

    Ok(Json(CityActionResponse {
        orbs_gained: None,
        message: format!(
            "🛍️ Comprou {}x {} por {} ◎.",
            outcome.quantity, outcome.display_name, outcome.total_cost
        ),
        city,
        cockpit,
    }))
}

pub async fn post_city_sell(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<CityTradeRequest>,
) -> Result<Json<CityActionResponse>, ApiError> {
    let qty = body.quantity.max(1);
    let outcome = shop_sell(&state.db, &user.user_id, &body.item_id, qty)
        .await
        .map_err(map_session_error)?;

    let account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;
    let work_cd = load_work_cooldown_secs(&state.db, &user.user_id).await?;
    let city = build_city_overview(&outcome.character, &account.state, work_cd);
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;

    Ok(Json(CityActionResponse {
        orbs_gained: Some(outcome.orbs_gained),
        message: format!(
            "💰 Vendeu {}x {} por +{} ◎.",
            outcome.quantity, outcome.display_name, outcome.orbs_gained
        ),
        city,
        cockpit,
    }))
}

pub async fn post_city_work(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<CityActionResponse>, ApiError> {
    let outcome = work_city(&state.db, &user.user_id)
        .await
        .map_err(map_session_error)?;

    let account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;
    let work_cd = load_work_cooldown_secs(&state.db, &user.user_id).await?;
    let city = build_city_overview(&outcome.character, &account.state, work_cd);
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;

    Ok(Json(CityActionResponse {
        orbs_gained: Some(outcome.salary),
        message: format!(
            "💼 Trabalho em {} concluído (-{} PA): +{} ◎, +{} XP Força, +{} XP Vida, +{} XP Inteligência.",
            outcome.region,
            outcome.ap_spent,
            outcome.salary,
            outcome.strength_xp,
            outcome.health_xp,
            outcome.intelligence_xp
        ),
        city,
        cockpit,
    }))
}

pub async fn post_social_send(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<SocialSendRequest>,
) -> Result<Json<CharacterActionResult>, ApiError> {
    let target = body.target_user_id.trim();
    if target.is_empty() {
        return Err(ApiError::BadRequest(
            "Informe o `target_user_id` do destinatário.".to_string(),
        ));
    }

    let transfer = match clear_string(body.kind.trim()).as_str() {
        "orbs" | "orb" => {
            let amount = body.amount.unwrap_or(0);
            if amount < 1 {
                return Err(ApiError::BadRequest(
                    "Informe uma quantidade positiva de Orbs.".to_string(),
                ));
            }
            SocialTransfer::Orbs(amount)
        }
        "item" => {
            let item_query = body
                .item_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    ApiError::BadRequest("Informe o `item_id` para enviar item.".to_string())
                })?
                .to_string();
            let quantity = body.amount.unwrap_or(1).max(1) as usize;
            SocialTransfer::Item {
                item_query,
                quantity,
            }
        }
        other => {
            return Err(ApiError::BadRequest(format!(
                "Tipo de envio `{other}` inválido. Use `orbs` ou `item`."
            )));
        }
    };

    let outcome = send_orbs_or_item(&state.db, &user.user_id, target, transfer)
        .await
        .map_err(map_session_error)?;

    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.sender)).await?;
    Ok(Json(CharacterActionResult {
        message: format!("🎁 {}", outcome.summary),
        cockpit,
    }))
}

pub async fn get_pvp(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<PvpOverviewResponse>, ApiError> {
    let ch = state
        .db
        .characters()
        .get_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;
    let version = ch.as_ref().map(|c| c.version).unwrap_or(0);
    Ok(Json(
        load_pvp_overview(&state.db, &user.user_id, version).await?,
    ))
}

pub async fn post_pvp_challenge(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<PvpChallengeRequest>,
) -> Result<Json<PvpActionResponse>, ApiError> {
    let target = body.target_user_id.trim();
    if target.is_empty() {
        return Err(ApiError::BadRequest(
            "Informe o `target_user_id` do oponente.".to_string(),
        ));
    }
    let ch = pvp_create_challenge(
        &state.db,
        &user.user_id,
        target,
        body.wager_orbs.max(0),
        !body.casual,
    )
    .await
    .map_err(map_session_error)?;

    let char_model = state
        .db
        .characters()
        .get_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;
    let pvp = load_pvp_overview(
        &state.db,
        &user.user_id,
        char_model.as_ref().map(|c| c.version).unwrap_or(0),
    )
    .await?;

    Ok(Json(PvpActionResponse {
        message: format!(
            "⚔️ Desafio PvP {} enviado para {}!",
            if body.casual {
                "casual"
            } else {
                "valendo tudo"
            },
            ch.challenged_name
        ),
        pvp,
        cockpit: None,
    }))
}

pub async fn post_pvp_accept(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<PvpChallengeIdRequest>,
) -> Result<Json<PvpActionResponse>, ApiError> {
    let ch = pvp_accept_challenge(&state.db, &user.user_id, &body.challenge_id)
        .await
        .map_err(map_session_error)?;

    let char_model = state
        .db
        .characters()
        .get_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;
    let pvp = load_pvp_overview(
        &state.db,
        &user.user_id,
        char_model.as_ref().map(|c| c.version).unwrap_or(0),
    )
    .await?;

    Ok(Json(PvpActionResponse {
        message: format!("🔥 Duelo PvP contra {} iniciado!", ch.challenger_name),
        pvp,
        cockpit: None,
    }))
}

pub async fn post_pvp_decline(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<PvpChallengeIdRequest>,
) -> Result<Json<PvpActionResponse>, ApiError> {
    let _ = pvp_decline_challenge(&state.db, &user.user_id, &body.challenge_id)
        .await
        .map_err(map_session_error)?;

    let char_model = state
        .db
        .characters()
        .get_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;
    let pvp = load_pvp_overview(
        &state.db,
        &user.user_id,
        char_model.as_ref().map(|c| c.version).unwrap_or(0),
    )
    .await?;

    Ok(Json(PvpActionResponse {
        message: "Desafio PvP recusado/cancelado.".to_string(),
        pvp,
        cockpit: None,
    }))
}

pub async fn post_pvp_turn(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<PvpTurnRequest>,
) -> Result<Json<PvpActionResponse>, ApiError> {
    let action = parse_battle_turn_action(body.action)?;
    let outcome = pvp_execute_turn(&state.db, &user.user_id, &body.match_id, action)
        .await
        .map_err(map_session_error)?;

    let char_model = state
        .db
        .characters()
        .get_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;
    let version = char_model.as_ref().map(|c| c.version).unwrap_or(0);
    let pvp = load_pvp_overview(&state.db, &user.user_id, version).await?;

    let cockpit = if outcome.challenge.status == PvpChallengeStatus::Completed {
        Some(build_cockpit_with_character(&state.db, &user.user_id, char_model.as_ref()).await?)
    } else {
        None
    };

    let message = if outcome.messages.is_empty() {
        format!(
            "Turno {} de PvP executado.",
            outcome.turn_result.turn_executed
        )
    } else {
        outcome.messages.join(" ")
    };

    Ok(Json(PvpActionResponse {
        message,
        pvp,
        cockpit,
    }))
}
