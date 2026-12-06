use axum::{extract::State, Json};
use chrono::Utc;
use etheris_core::{
    forgeable_equipment, get_equipment as get_equipment_def, refine_cost, EnchantCost,
    EnchantmentKind, EquipmentSlot, EquippedItem, GearStats, ProfessionKind, RefineCost,
};
use etheris_database::{
    character_model::CharacterModel,
    equipment_service::{
        compare_item_with_loadout, effective_character_loadout, enchant_character_slot,
        equip_character_item, forge_character_equipment, refine_character_slot,
        unequip_character_slot,
    },
};
use serde::{Deserialize, Serialize};

use crate::{
    auth::AuthUser,
    error::{map_db_error, ApiError},
    routes::require_alive_character,
    state::AppState,
};

#[derive(Serialize)]
pub struct MaterialCostDto {
    pub item_id: &'static str,
    pub quantity: usize,
    pub available: usize,
}

#[derive(Serialize)]
pub struct RefineCostDto {
    pub orbs: i64,
    pub materials: Vec<MaterialCostDto>,
}

fn map_refine_cost(
    cost: RefineCost,
    stock: &std::collections::BTreeMap<String, usize>,
) -> RefineCostDto {
    RefineCostDto {
        orbs: cost.orbs,
        materials: cost
            .materials
            .iter()
            .map(|m| MaterialCostDto {
                item_id: m.item_id,
                quantity: m.quantity,
                available: stock.get(m.item_id).copied().unwrap_or(0),
            })
            .collect(),
    }
}

fn map_enchant_cost(
    cost: EnchantCost,
    stock: &std::collections::BTreeMap<String, usize>,
) -> RefineCostDto {
    RefineCostDto {
        orbs: cost.orbs,
        materials: cost
            .materials
            .iter()
            .map(|m| MaterialCostDto {
                item_id: m.item_id,
                quantity: m.quantity,
                available: stock.get(m.item_id).copied().unwrap_or(0),
            })
            .collect(),
    }
}

#[derive(Serialize)]
pub struct EquippedItemDto {
    pub kind: &'static str,
    pub item_id: String,
    pub display_name: String,
    pub label: String,
    pub tier: u8,
    pub refine_level: u8,
    pub enchantment: Option<&'static str>,
    pub stats: GearStats,
    pub passive_description: Option<String>,
    pub next_refine_cost: Option<RefineCostDto>,
}

#[derive(Serialize)]
pub struct EquipmentSlotDto {
    pub slot_key: &'static str,
    pub slot_name: &'static str,
    pub slot_emoji: &'static str,
    pub item: Option<EquippedItemDto>,
}

#[derive(Serialize)]
pub struct InventoryGearDto {
    pub query_key: String,
    pub item_id: String,
    pub display_name: String,
    pub slot_key: &'static str,
    pub slot_name: &'static str,
    pub kind: &'static str,
    pub tier: u8,
    pub quantity: usize,
    pub refine_level: u8,
    pub enchantment: Option<&'static str>,
    pub stats: GearStats,
    pub delta_lines: Vec<String>,
}

#[derive(Serialize)]
pub struct ForgeableDto {
    pub item_id: &'static str,
    pub display_name: &'static str,
    pub slot_key: &'static str,
    pub slot_name: &'static str,
    pub tier: u8,
    pub style: Option<&'static str>,
    pub stats: GearStats,
    pub profession: &'static str,
    pub required_level: u32,
    pub inputs: Vec<MaterialCostDto>,
    pub can_forge: bool,
}

#[derive(Serialize)]
pub struct EnchantmentOptionDto {
    pub key: &'static str,
    pub display_name: &'static str,
    pub emoji: &'static str,
    pub description: &'static str,
    pub bonus_stats: GearStats,
    pub cost: RefineCostDto,
}

#[derive(Serialize)]
pub struct EquipmentOverviewResponse {
    pub orbs: i64,
    pub smithing_level: u32,
    pub alchemy_level: u32,
    pub active_style: &'static str,
    pub total_stats: GearStats,
    pub combat_power_score: i32,
    pub slots: Vec<EquipmentSlotDto>,
    pub inventory_gear: Vec<InventoryGearDto>,
    pub forgeable: Vec<ForgeableDto>,
    pub enchantments: Vec<EnchantmentOptionDto>,
}

pub fn build_equipment_slots_dto(character: &CharacterModel) -> Vec<EquipmentSlotDto> {
    let stock = character.inventory_stock_map();
    let loadout = effective_character_loadout(character);
    EquipmentSlot::ALL
        .iter()
        .copied()
        .map(|slot| {
            let item = loadout.slot(slot).map(|eq| match eq {
                EquippedItem::Standard(g) => {
                    let def = g.definition();
                    let tier = def.map(|d| d.tier).unwrap_or(1);
                    let next_refine_cost = refine_cost(tier, g.refine_level + 1)
                        .map(|cost| map_refine_cost(cost, &stock));
                    EquippedItemDto {
                        kind: "standard",
                        item_id: g.item_id.clone(),
                        display_name: def
                            .map(|d| d.display_name.to_string())
                            .unwrap_or_else(|| g.item_id.clone()),
                        label: eq.display_label(),
                        tier,
                        refine_level: g.refine_level,
                        enchantment: g.enchantment.map(|e| e.display_name()),
                        stats: eq.effective_stats(),
                        passive_description: None,
                        next_refine_cost,
                    }
                }
                EquippedItem::Relic(r) => EquippedItemDto {
                    kind: "relic",
                    item_id: r.item_identifier.clone(),
                    display_name: r.display_name.clone(),
                    label: eq.display_label(),
                    tier: 5,
                    refine_level: 0,
                    enchantment: None,
                    stats: r.stats,
                    passive_description: Some(r.passive_description.clone()),
                    next_refine_cost: None,
                },
            });

            EquipmentSlotDto {
                slot_key: slot.key(),
                slot_name: slot.display_name(),
                slot_emoji: slot.emoji(),
                item,
            }
        })
        .collect()
}

pub async fn get_equipment(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<EquipmentOverviewResponse>, ApiError> {
    let character = require_alive_character(&state.db, &user.user_id).await?;
    let stock = character.inventory_stock_map();
    let loadout = effective_character_loadout(&character);
    let total_stats = loadout.total_stats();
    let smithing_level = character.professions.level(ProfessionKind::Smithing);
    let alchemy_level = character.professions.level(ProfessionKind::AlchemyCrafting);
    let slots = build_equipment_slots_dto(&character);

    let mut inventory_gear = Vec::new();
    for relic in &character.relic_bag {
        let delta_lines = compare_item_with_loadout(&character, &relic.id)
            .map(|r| r.delta.format_lines())
            .unwrap_or_default();
        inventory_gear.push(InventoryGearDto {
            query_key: relic.id.clone(),
            item_id: relic.item_identifier.clone(),
            display_name: relic.display_name.clone(),
            slot_key: relic.slot.key(),
            slot_name: relic.slot.display_name(),
            kind: "relic",
            tier: 5,
            quantity: 1,
            refine_level: 0,
            enchantment: None,
            stats: relic.stats,
            delta_lines,
        });
    }

    for gear in &character.upgraded_gear {
        if let Some(def) = gear.definition() {
            let delta_lines = compare_item_with_loadout(&character, &gear.item_id)
                .map(|r| r.delta.format_lines())
                .unwrap_or_default();
            inventory_gear.push(InventoryGearDto {
                query_key: gear.item_id.clone(),
                item_id: gear.item_id.clone(),
                display_name: gear.display_label(),
                slot_key: def.slot.key(),
                slot_name: def.slot.display_name(),
                kind: "upgraded",
                tier: def.tier,
                quantity: 1,
                refine_level: gear.refine_level,
                enchantment: gear.enchantment.map(|e| e.display_name()),
                stats: gear.effective_stats(),
                delta_lines,
            });
        }
    }

    for inv in &character.inventory {
        if inv.quantity == 0 {
            continue;
        }
        if let Some(def) = get_equipment_def(&inv.identifier) {
            let delta_lines = compare_item_with_loadout(&character, def.item_id)
                .map(|r| r.delta.format_lines())
                .unwrap_or_default();
            inventory_gear.push(InventoryGearDto {
                query_key: def.item_id.to_string(),
                item_id: def.item_id.to_string(),
                display_name: def.display_name.to_string(),
                slot_key: def.slot.key(),
                slot_name: def.slot.display_name(),
                kind: "standard",
                tier: def.tier,
                quantity: inv.quantity,
                refine_level: 0,
                enchantment: None,
                stats: def.base_stats,
                delta_lines,
            });
        }
    }

    let forgeable = forgeable_equipment(None)
        .into_iter()
        .filter_map(|def| {
            let recipe = def.recipe?;
            let char_prof_lv = character.professions.level(recipe.profession);
            let inputs: Vec<MaterialCostDto> = recipe
                .inputs
                .iter()
                .map(|m| MaterialCostDto {
                    item_id: m.item_id,
                    quantity: m.quantity,
                    available: stock.get(m.item_id).copied().unwrap_or(0),
                })
                .collect();
            let has_materials = inputs.iter().all(|i| i.available >= i.quantity);

            Some(ForgeableDto {
                item_id: def.item_id,
                display_name: def.display_name,
                slot_key: def.slot.key(),
                slot_name: def.slot.display_name(),
                tier: def.tier,
                style: def.style.map(|s| s.display_name()),
                stats: def.base_stats,
                profession: recipe.profession.display_name(),
                required_level: recipe.required_level,
                inputs,
                can_forge: char_prof_lv >= recipe.required_level && has_materials,
            })
        })
        .collect();

    let enchantments = EnchantmentKind::ALL
        .iter()
        .copied()
        .map(|ench| EnchantmentOptionDto {
            key: ench.key(),
            display_name: ench.display_name(),
            emoji: ench.emoji(),
            description: ench.description(),
            bonus_stats: ench.bonus_stats(),
            cost: map_enchant_cost(ench.cost(), &stock),
        })
        .collect();

    Ok(Json(EquipmentOverviewResponse {
        orbs: character.orbs,
        smithing_level,
        alchemy_level,
        active_style: loadout.active_combat_style().display_name(),
        total_stats,
        combat_power_score: total_stats.combat_power_score(),
        slots,
        inventory_gear,
        forgeable,
        enchantments,
    }))
}

#[derive(Deserialize)]
pub struct EquipRequest {
    pub query: String,
}

#[derive(Serialize)]
pub struct EquipResponse {
    pub slot: &'static str,
    pub equipped_label: String,
    pub swapped_out_label: Option<String>,
    pub delta_lines: Vec<String>,
}

pub async fn post_equip(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<EquipRequest>,
) -> Result<Json<EquipResponse>, ApiError> {
    let mut character = require_alive_character(&state.db, &user.user_id).await?;
    let outcome = equip_character_item(&mut character, payload.query.trim())
        .map_err(|err| ApiError::BadRequest(err.to_string()))?;

    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;

    Ok(Json(EquipResponse {
        slot: outcome.slot.display_name(),
        equipped_label: outcome.equipped_label,
        swapped_out_label: outcome.swapped_out_label,
        delta_lines: outcome.delta.format_lines(),
    }))
}

#[derive(Deserialize)]
pub struct SlotRequest {
    pub slot: String,
}

#[derive(Serialize)]
pub struct UnequipResponse {
    pub slot: &'static str,
    pub removed_label: String,
}

pub async fn post_unequip(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<SlotRequest>,
) -> Result<Json<UnequipResponse>, ApiError> {
    let slot = EquipmentSlot::from_str_flexible(&payload.slot)
        .ok_or_else(|| ApiError::BadRequest(format!("Slot inválido: '{}'.", payload.slot)))?;
    let mut character = require_alive_character(&state.db, &user.user_id).await?;
    let outcome = unequip_character_slot(&mut character, slot)
        .map_err(|err| ApiError::BadRequest(err.to_string()))?;

    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;

    Ok(Json(UnequipResponse {
        slot: outcome.slot.display_name(),
        removed_label: outcome.removed_label,
    }))
}

#[derive(Deserialize)]
pub struct ForgeRequest {
    pub item_id: String,
    pub quantity: Option<usize>,
}

#[derive(Serialize)]
pub struct ForgeResponse {
    pub item_id: String,
    pub display_name: String,
    pub quantity_forged: usize,
    pub xp_gained: u64,
    pub level_before: u32,
    pub level_after: u32,
    pub preserved_cycles: usize,
}

pub async fn post_forge(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<ForgeRequest>,
) -> Result<Json<ForgeResponse>, ApiError> {
    let mut character = require_alive_character(&state.db, &user.user_id).await?;
    let mut account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;

    let seed = Utc::now().timestamp_nanos_opt().unwrap_or(1) as u64;
    let report = forge_character_equipment(
        &mut character,
        &mut account.state,
        payload.item_id.trim(),
        payload.quantity.unwrap_or(1).clamp(1, 20),
        seed,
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

    Ok(Json(ForgeResponse {
        item_id: report.item_id,
        display_name: report.display_name,
        quantity_forged: report.quantity_forged,
        xp_gained: report.xp_gained,
        level_before: report.level_before,
        level_after: report.level_after,
        preserved_cycles: report.preserved_cycles,
    }))
}

#[derive(Serialize)]
pub struct RefineResponse {
    pub slot: &'static str,
    pub item_label: String,
    pub new_level: u8,
    pub orbs_spent: i64,
    pub delta_lines: Vec<String>,
}

pub async fn post_refine(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<SlotRequest>,
) -> Result<Json<RefineResponse>, ApiError> {
    let slot = EquipmentSlot::from_str_flexible(&payload.slot)
        .ok_or_else(|| ApiError::BadRequest(format!("Slot inválido: '{}'.", payload.slot)))?;
    let mut character = require_alive_character(&state.db, &user.user_id).await?;
    let outcome = refine_character_slot(&mut character, slot)
        .map_err(|err| ApiError::BadRequest(err.to_string()))?;

    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;

    Ok(Json(RefineResponse {
        slot: outcome.slot.display_name(),
        item_label: outcome.item_label,
        new_level: outcome.new_level,
        orbs_spent: outcome.orbs_spent,
        delta_lines: outcome.delta.format_lines(),
    }))
}

#[derive(Deserialize)]
pub struct EnchantRequest {
    pub slot: String,
    pub enchantment: String,
}

#[derive(Serialize)]
pub struct EnchantResponse {
    pub slot: &'static str,
    pub item_label: String,
    pub enchantment_name: &'static str,
    pub orbs_spent: i64,
    pub delta_lines: Vec<String>,
}

pub async fn post_enchant(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<EnchantRequest>,
) -> Result<Json<EnchantResponse>, ApiError> {
    let slot = EquipmentSlot::from_str_flexible(&payload.slot)
        .ok_or_else(|| ApiError::BadRequest(format!("Slot inválido: '{}'.", payload.slot)))?;
    let ench = EnchantmentKind::from_str_flexible(&payload.enchantment).ok_or_else(|| {
        ApiError::BadRequest(format!(
            "Encantamento desconhecido: '{}'.",
            payload.enchantment
        ))
    })?;

    let mut character = require_alive_character(&state.db, &user.user_id).await?;
    let outcome = enchant_character_slot(&mut character, slot, ench)
        .map_err(|err| ApiError::BadRequest(err.to_string()))?;

    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;

    Ok(Json(EnchantResponse {
        slot: outcome.slot.display_name(),
        item_label: outcome.item_label,
        enchantment_name: outcome.new_enchantment.display_name(),
        orbs_spent: outcome.orbs_spent,
        delta_lines: outcome.delta.format_lines(),
    }))
}
