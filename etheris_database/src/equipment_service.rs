use std::{collections::BTreeMap, fmt::Display};

use etheris_common::clear_string;
use etheris_core::{
    add_mastery_xp, compute_astrology_bonuses, enchant_loadout_slot, find_equipment, get_equipment,
    has_checkpoint, refine_loadout_slot, store_relic, withdraw_relic, AccountState, EnchantCost,
    EnchantmentKind, EquipmentDefinition, EquipmentDelta, EquipmentError, EquipmentLoadout,
    EquipmentSlot, EquippedGear, EquippedItem, GearStats, LineageError, MasteryCheckpoint,
    MasteryGainReport, ProfessionKind, RefineCost, RelicInstance, MAX_RELIC_VAULT_SLOTS,
};
use etheris_data::{items, BossKind};
use rand::{rngs::StdRng, Rng, SeedableRng};

use crate::{character_model::CharacterModel, idle_service::world_region_to_core};

pub const fn boss_kind_to_key(boss: BossKind) -> &'static str {
    match boss {
        BossKind::Garhyan => "garhyan",
        BossKind::Agorath => "agorath",
        BossKind::Orsinium => "orsinium",
        BossKind::Ethria => "ethria",
        BossKind::MicrolordDiabolius => "microlord_diabolius",
        BossKind::MacrolordVastorrant => "macrolord_vastorrant",
        BossKind::AmeliaEcho => "amelia_echo",
        BossKind::Yiuricat => "yiuricat",
    }
}

pub fn key_to_boss_kind(key: &str) -> Option<BossKind> {
    match key {
        "garhyan" => Some(BossKind::Garhyan),
        "agorath" => Some(BossKind::Agorath),
        "orsinium" => Some(BossKind::Orsinium),
        "ethria" => Some(BossKind::Ethria),
        "microlord_diabolius" => Some(BossKind::MicrolordDiabolius),
        "macrolord_vastorrant" => Some(BossKind::MacrolordVastorrant),
        "amelia_echo" => Some(BossKind::AmeliaEcho),
        "yiuricat" => Some(BossKind::Yiuricat),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EquipmentServiceError {
    Core(EquipmentError),
    Lineage(LineageError),
    NotOwned(String),
    RelicNotFound(String),
    InvalidItemData(String),
}

impl Display for EquipmentServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Core(e) => write!(f, "{e}"),
            Self::Lineage(e) => write!(f, "{e}"),
            Self::NotOwned(name) => write!(
                f,
                "Você não possui **{name}** no inventário, na mochila de relíquias ou em peças evoluídas."
            ),
            Self::RelicNotFound(q) => {
                write!(f, "Nenhuma relíquia correspondente a `{q}` encontrada na sua bolsa.")
            }
            Self::InvalidItemData(id) => {
                write!(f, "Erro interno: item `{id}` não registrado em etheris_data.")
            }
        }
    }
}

impl std::error::Error for EquipmentServiceError {}

impl From<EquipmentError> for EquipmentServiceError {
    fn from(value: EquipmentError) -> Self {
        Self::Core(value)
    }
}

impl From<LineageError> for EquipmentServiceError {
    fn from(value: LineageError) -> Self {
        Self::Lineage(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquipOutcome {
    pub slot: EquipmentSlot,
    pub equipped_label: String,
    pub swapped_out_label: Option<String>,
    pub delta: EquipmentDelta,
    pub total_stats: GearStats,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnequipOutcome {
    pub slot: EquipmentSlot,
    pub removed_label: String,
    pub delta: EquipmentDelta,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForgeReport {
    pub item_id: String,
    pub display_name: String,
    pub slot: EquipmentSlot,
    pub profession: ProfessionKind,
    pub quantity_forged: usize,
    pub consumed_items: BTreeMap<String, usize>,
    pub preserved_cycles: usize,
    pub xp_gained: u64,
    pub level_before: u32,
    pub level_after: u32,
    pub mastery_report: MasteryGainReport,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefineOutcome {
    pub slot: EquipmentSlot,
    pub item_label: String,
    pub new_level: u8,
    pub orbs_spent: i64,
    pub materials_spent: BTreeMap<String, usize>,
    pub delta: EquipmentDelta,
    pub total_stats: GearStats,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnchantOutcome {
    pub slot: EquipmentSlot,
    pub item_label: String,
    pub previous_enchantment: Option<EnchantmentKind>,
    pub new_enchantment: EnchantmentKind,
    pub orbs_spent: i64,
    pub materials_spent: BTreeMap<String, usize>,
    pub delta: EquipmentDelta,
    pub total_stats: GearStats,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GearComparisonReport {
    pub slot: EquipmentSlot,
    pub current_label: Option<String>,
    pub candidate_label: String,
    pub candidate_stats: GearStats,
    pub delta: EquipmentDelta,
}

fn migrate_legacy_weapon_if_needed(character: &mut CharacterModel) {
    if character.equipment.main_hand.is_none() {
        if let Some(wk) = character.weapon {
            let item = items::get_item_by_weapon(wk);
            character.equipment.main_hand = Some(EquippedItem::Standard(EquippedGear::new_base(
                item.identifier,
            )));
        }
    }
}

pub fn effective_character_loadout(character: &CharacterModel) -> EquipmentLoadout {
    let mut loadout = character.equipment.clone();
    if loadout.main_hand.is_none() {
        if let Some(wk) = character.weapon {
            let item = items::get_item_by_weapon(wk);
            loadout.main_hand = Some(EquippedItem::Standard(EquippedGear::new_base(
                item.identifier,
            )));
        }
    }
    loadout
}

pub fn sync_legacy_weapon(character: &mut CharacterModel) {
    let weapon = match &character.equipment.main_hand {
        Some(EquippedItem::Standard(gear)) => items::get_item(&gear.item_id).and_then(|i| i.weapon),
        _ => None,
    };
    character.weapon = weapon;
}

pub fn return_equipped_item_to_storage(character: &mut CharacterModel, item: EquippedItem) {
    match item {
        EquippedItem::Relic(relic) => {
            character.relic_bag.push(relic);
        }
        EquippedItem::Standard(gear) => {
            if gear.is_upgraded() {
                character.upgraded_gear.push(gear);
            } else if let Some(data_item) = items::get_item(&gear.item_id) {
                character.add_item(data_item, 1, None);
            }
        }
    }
}

fn remove_material_specs(
    character: &mut CharacterModel,
    specs: &[etheris_core::ItemStackSpec],
) -> Result<BTreeMap<String, usize>, EquipmentServiceError> {
    let mut spent = BTreeMap::new();
    for spec in specs {
        let item = items::get_item(spec.item_id)
            .ok_or_else(|| EquipmentServiceError::InvalidItemData(spec.item_id.to_string()))?;
        character.remove_item(item, spec.quantity);
        *spent.entry(spec.item_id.to_string()).or_insert(0) += spec.quantity;
    }
    Ok(spent)
}

fn resolve_relic_index(relics: &[RelicInstance], query: &str) -> Option<usize> {
    let trimmed = query.trim();
    if trimmed.is_empty() || relics.is_empty() {
        return None;
    }

    let numeric_str = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if let Ok(one_based) = numeric_str.parse::<usize>() {
        if (1..=relics.len()).contains(&one_based) {
            return Some(one_based - 1);
        }
    }

    if let Some(pos) = relics
        .iter()
        .position(|r| r.id == trimmed || r.item_identifier == trimmed)
    {
        return Some(pos);
    }

    let norm = clear_string(trimmed);
    relics
        .iter()
        .position(|r| {
            clear_string(&r.display_name) == norm || clear_string(&r.item_identifier) == norm
        })
        .or_else(|| {
            relics.iter().position(|r| {
                clear_string(&r.display_name).contains(&norm)
                    || clear_string(&r.item_identifier).contains(&norm)
            })
        })
}

fn find_best_upgraded_gear_index(upgraded: &[EquippedGear], query: &str) -> Option<usize> {
    let trimmed = query.trim();
    if trimmed.is_empty() || upgraded.is_empty() {
        return None;
    }
    let norm = clear_string(trimmed);

    let mut matches: Vec<(usize, &EquippedGear)> = upgraded
        .iter()
        .enumerate()
        .filter(|(_, g)| {
            if g.item_id == trimmed {
                return true;
            }
            let def_name = g.definition().map(|d| d.display_name).unwrap_or("");
            clear_string(def_name) == norm
                || clear_string(&g.display_label()) == norm
                || clear_string(&g.item_id) == norm
        })
        .collect();

    if matches.is_empty() {
        matches = upgraded
            .iter()
            .enumerate()
            .filter(|(_, g)| {
                let def_name = g.definition().map(|d| d.display_name).unwrap_or("");
                clear_string(def_name).contains(&norm)
                    || clear_string(&g.display_label()).contains(&norm)
                    || clear_string(&g.item_id).contains(&norm)
            })
            .collect();
    }

    matches
        .into_iter()
        .max_by_key(|(_, g)| (g.refine_level, g.enchantment.is_some() as u8))
        .map(|(idx, _)| idx)
}

fn find_catalog_equipment_matching(query: &str) -> Option<&'static EquipmentDefinition> {
    if let Some(def) = find_equipment(query) {
        return Some(def);
    }
    if let Some(item) = items::get_item_by_name(query) {
        return get_equipment(item.identifier);
    }
    None
}

pub fn equip_character_item(
    character: &mut CharacterModel,
    query: &str,
) -> Result<EquipOutcome, EquipmentServiceError> {
    migrate_legacy_weapon_if_needed(character);

    // 1. Check owned Relics first
    if let Some(relic_idx) = resolve_relic_index(&character.relic_bag, query) {
        let relic = character.relic_bag.remove(relic_idx);
        let slot = relic.slot;
        let candidate = EquippedItem::Relic(relic);
        let equipped_label = candidate.display_label();
        let (previous, delta) = character.equipment.equip(slot, candidate);
        let swapped_out_label = previous.as_ref().map(|p| p.display_label());
        if let Some(prev) = previous {
            return_equipped_item_to_storage(character, prev);
        }
        sync_legacy_weapon(character);
        return Ok(EquipOutcome {
            slot,
            equipped_label,
            swapped_out_label,
            delta,
            total_stats: character.equipment.total_stats(),
        });
    }

    // 2. Check upgraded gear preserved in character storage
    if let Some(up_idx) = find_best_upgraded_gear_index(&character.upgraded_gear, query) {
        let slot = character.upgraded_gear[up_idx]
            .definition()
            .map(|d| d.slot)
            .ok_or_else(|| {
                EquipmentServiceError::Core(EquipmentError::NotFound(query.to_string()))
            })?;
        let gear = character.upgraded_gear.remove(up_idx);
        let candidate = EquippedItem::Standard(gear);
        let equipped_label = candidate.display_label();
        let (previous, delta) = character.equipment.equip(slot, candidate);
        let swapped_out_label = previous.as_ref().map(|p| p.display_label());
        if let Some(prev) = previous {
            return_equipped_item_to_storage(character, prev);
        }
        sync_legacy_weapon(character);
        return Ok(EquipOutcome {
            slot,
            equipped_label,
            swapped_out_label,
            delta,
            total_stats: character.equipment.total_stats(),
        });
    }

    // 3. Check base equipment in inventory
    let def = find_catalog_equipment_matching(query)
        .ok_or_else(|| EquipmentServiceError::Core(EquipmentError::NotFound(query.to_string())))?;
    let data_item = items::get_item(def.item_id)
        .ok_or_else(|| EquipmentServiceError::InvalidItemData(def.item_id.to_string()))?;

    if !character.has_item(&data_item, 1) {
        return Err(EquipmentServiceError::NotOwned(
            def.display_name.to_string(),
        ));
    }

    character.remove_item(data_item, 1);
    let candidate = EquippedItem::Standard(EquippedGear::new_base(def.item_id));
    let equipped_label = candidate.display_label();
    let (previous, delta) = character.equipment.equip(def.slot, candidate);
    let swapped_out_label = previous.as_ref().map(|p| p.display_label());
    if let Some(prev) = previous {
        return_equipped_item_to_storage(character, prev);
    }
    sync_legacy_weapon(character);

    Ok(EquipOutcome {
        slot: def.slot,
        equipped_label,
        swapped_out_label,
        delta,
        total_stats: character.equipment.total_stats(),
    })
}

pub fn unequip_character_slot(
    character: &mut CharacterModel,
    slot: EquipmentSlot,
) -> Result<UnequipOutcome, EquipmentServiceError> {
    migrate_legacy_weapon_if_needed(character);

    let Some((removed, delta)) = character.equipment.unequip(slot) else {
        return Err(EquipmentServiceError::Core(EquipmentError::SlotEmpty(slot)));
    };
    let removed_label = removed.display_label();
    return_equipped_item_to_storage(character, removed);
    sync_legacy_weapon(character);

    Ok(UnequipOutcome {
        slot,
        removed_label,
        delta,
    })
}

pub fn unequip_all_character_equipment(character: &mut CharacterModel) -> Vec<UnequipOutcome> {
    migrate_legacy_weapon_if_needed(character);

    let mut outcomes = Vec::new();
    for slot in EquipmentSlot::ALL {
        if let Ok(outcome) = unequip_character_slot(character, slot) {
            outcomes.push(outcome);
        }
    }
    outcomes
}

pub fn forge_character_equipment(
    character: &mut CharacterModel,
    account: &mut AccountState,
    query: &str,
    quantity: usize,
    rng_seed: u64,
) -> Result<ForgeReport, EquipmentServiceError> {
    let qty = quantity.max(1);
    let def = find_catalog_equipment_matching(query)
        .ok_or_else(|| EquipmentServiceError::Core(EquipmentError::NotFound(query.to_string())))?;
    let recipe = def.recipe.ok_or_else(|| {
        EquipmentServiceError::Core(EquipmentError::NotForgeable(def.display_name.to_string()))
    })?;

    let current_lv = character.professions.level(recipe.profession);
    if current_lv < recipe.required_level {
        return Err(EquipmentServiceError::Core(EquipmentError::LevelTooLow {
            profession: recipe.profession,
            required: recipe.required_level,
            current: current_lv,
        }));
    }

    let stock = character.inventory_stock_map();
    for req in recipe.inputs {
        let total_req = req.quantity.saturating_mul(qty);
        let available = stock.get(req.item_id).copied().unwrap_or(0);
        if available < total_req {
            return Err(EquipmentServiceError::Core(
                EquipmentError::InsufficientMaterials {
                    item_id: req.item_id.to_string(),
                    required: total_req,
                    available,
                },
            ));
        }
    }

    let out_item = items::get_item(def.item_id)
        .ok_or_else(|| EquipmentServiceError::InvalidItemData(def.item_id.to_string()))?;

    let region = world_region_to_core(character.region);
    let astro = compute_astrology_bonuses(account);

    let mut preservation_chance =
        region.city_production_preservation_bonus() + astro.production_preservation_bonus;
    if has_checkpoint(account, recipe.profession, MasteryCheckpoint::Pct50) {
        preservation_chance += 0.10;
    }
    if recipe.profession == ProfessionKind::Smithing
        && has_checkpoint(account, ProfessionKind::Mining, MasteryCheckpoint::Pct95)
    {
        preservation_chance += 0.10;
    }
    if recipe.profession == ProfessionKind::AlchemyCrafting
        && (has_checkpoint(
            account,
            ProfessionKind::Woodcutting,
            MasteryCheckpoint::Pct95,
        ) || has_checkpoint(account, ProfessionKind::Herbalism, MasteryCheckpoint::Pct95))
    {
        preservation_chance += 0.10;
    }
    let preservation_chance = preservation_chance.clamp(0.0, 0.80);

    let mut rng = StdRng::seed_from_u64(rng_seed);
    let mut preserved_cycles = 0usize;
    let mut consumed_items: BTreeMap<String, usize> = BTreeMap::new();

    for _ in 0..qty {
        let preserved = preservation_chance > 0.0 && rng.gen_bool(preservation_chance);
        if preserved {
            preserved_cycles += 1;
        } else {
            for req in recipe.inputs {
                *consumed_items.entry(req.item_id.to_string()).or_insert(0) += req.quantity;
            }
        }
    }

    for (item_id, amount) in consumed_items.iter() {
        if *amount > 0 {
            let mat = items::get_item(item_id)
                .ok_or_else(|| EquipmentServiceError::InvalidItemData(item_id.clone()))?;
            character.remove_item(mat, *amount);
        }
    }

    character.add_item(out_item, qty, None);

    let mut xp_mult = 1.0 + account.lineage_bonuses.xp_multiplier_bonus + astro.global_xp_bonus;
    if has_checkpoint(account, recipe.profession, MasteryCheckpoint::Pct10) {
        xp_mult += 0.05;
    }
    let xp_gained = ((recipe.base_xp.saturating_mul(qty as u64)) as f64 * xp_mult.max(1.0))
        .round()
        .max(1.0) as u64;
    let mastery_xp = ((recipe.base_mastery_xp.saturating_mul(qty as u64)) as f64
        * (1.0 + astro.global_mastery_xp_bonus))
        .round()
        .max(1.0) as u64;

    let (level_before, level_after) = character.professions.add_xp(recipe.profession, xp_gained);
    let mastery_report = add_mastery_xp(
        account,
        recipe.profession,
        &format!("forge_{}", def.item_id),
        mastery_xp,
    );

    if level_after > level_before {
        account.event_log.push(
            etheris_core::EventLogKind::Idle,
            format!(
                "Subiu para Nv {level_after} em {} ao forjar {}x {}.",
                recipe.profession.display_name(),
                qty,
                def.display_name
            ),
        );
    }

    Ok(ForgeReport {
        item_id: def.item_id.to_string(),
        display_name: def.display_name.to_string(),
        slot: def.slot,
        profession: recipe.profession,
        quantity_forged: qty,
        consumed_items,
        preserved_cycles,
        xp_gained,
        level_before,
        level_after,
        mastery_report,
    })
}

pub fn refine_character_slot(
    character: &mut CharacterModel,
    slot: EquipmentSlot,
) -> Result<RefineOutcome, EquipmentServiceError> {
    migrate_legacy_weapon_if_needed(character);

    let stock = character.inventory_stock_map();
    let (new_level, cost, delta) =
        refine_loadout_slot(&mut character.equipment, slot, character.orbs, &stock)?;

    character.remove_orbs(cost.orbs);
    let materials_spent = remove_material_specs(character, cost.materials)?;
    let item_label = character
        .equipment
        .slot(slot)
        .map(|i| i.display_label())
        .unwrap_or_default();

    Ok(RefineOutcome {
        slot,
        item_label,
        new_level,
        orbs_spent: cost.orbs,
        materials_spent,
        delta,
        total_stats: character.equipment.total_stats(),
    })
}

pub fn enchant_character_slot(
    character: &mut CharacterModel,
    slot: EquipmentSlot,
    enchantment: EnchantmentKind,
) -> Result<EnchantOutcome, EquipmentServiceError> {
    migrate_legacy_weapon_if_needed(character);

    let stock = character.inventory_stock_map();
    let (previous_enchantment, cost, delta) = enchant_loadout_slot(
        &mut character.equipment,
        slot,
        enchantment,
        character.orbs,
        &stock,
    )?;

    character.remove_orbs(cost.orbs);
    let materials_spent = remove_material_specs(character, cost.materials)?;
    let item_label = character
        .equipment
        .slot(slot)
        .map(|i| i.display_label())
        .unwrap_or_default();

    Ok(EnchantOutcome {
        slot,
        item_label,
        previous_enchantment,
        new_enchantment: enchantment,
        orbs_spent: cost.orbs,
        materials_spent,
        delta,
        total_stats: character.equipment.total_stats(),
    })
}

pub fn deposit_relic_to_vault(
    character: &mut CharacterModel,
    account: &mut AccountState,
    query: &str,
) -> Result<RelicInstance, EquipmentServiceError> {
    let idx = resolve_relic_index(&character.relic_bag, query)
        .ok_or_else(|| EquipmentServiceError::RelicNotFound(query.to_string()))?;

    if account.relic_vault.len() >= MAX_RELIC_VAULT_SLOTS {
        return Err(EquipmentServiceError::Lineage(LineageError::VaultFull));
    }

    let relic = character.relic_bag.remove(idx);
    if let Err(err) = store_relic(account, relic.clone()) {
        character.relic_bag.insert(idx, relic);
        return Err(EquipmentServiceError::Lineage(err));
    }
    Ok(relic)
}

pub fn withdraw_relic_from_vault(
    character: &mut CharacterModel,
    account: &mut AccountState,
    slot_one_based: usize,
) -> Result<RelicInstance, EquipmentServiceError> {
    if slot_one_based == 0 {
        return Err(EquipmentServiceError::Lineage(LineageError::InvalidSlot));
    }
    let relic = withdraw_relic(account, slot_one_based - 1)?;
    character.relic_bag.push(relic.clone());
    Ok(relic)
}

pub fn compare_item_with_loadout(
    character: &CharacterModel,
    query: &str,
) -> Result<GearComparisonReport, EquipmentServiceError> {
    let loadout = effective_character_loadout(character);

    let (slot, candidate) = if let Some(idx) = resolve_relic_index(&character.relic_bag, query) {
        let r = character.relic_bag[idx].clone();
        (r.slot, EquippedItem::Relic(r))
    } else if let Some(idx) = find_best_upgraded_gear_index(&character.upgraded_gear, query) {
        let g = character.upgraded_gear[idx].clone();
        let slot = g.definition().map(|d| d.slot).ok_or_else(|| {
            EquipmentServiceError::Core(EquipmentError::NotFound(query.to_string()))
        })?;
        (slot, EquippedItem::Standard(g))
    } else {
        let def = find_catalog_equipment_matching(query).ok_or_else(|| {
            EquipmentServiceError::Core(EquipmentError::NotFound(query.to_string()))
        })?;
        (
            def.slot,
            EquippedItem::Standard(EquippedGear::new_base(def.item_id)),
        )
    };

    let current_label = loadout.slot(slot).map(|i| i.display_label());
    let candidate_label = candidate.display_label();
    let candidate_stats = candidate.effective_stats();
    let delta = loadout.preview_equip_delta(slot, &candidate);

    Ok(GearComparisonReport {
        slot,
        current_label,
        candidate_label,
        candidate_stats,
        delta,
    })
}

pub fn format_cost_items(materials: &[etheris_core::ItemStackSpec]) -> String {
    materials
        .iter()
        .map(|spec| {
            items::get_item(spec.item_id)
                .map(|i| format!("{}x {} {}", spec.quantity, i.emoji, i.display_name))
                .unwrap_or_else(|| format!("{}x `{}`", spec.quantity, spec.item_id))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn format_refine_cost(cost: &RefineCost) -> String {
    format!(
        "**{} ◎** + {}",
        cost.orbs,
        format_cost_items(cost.materials)
    )
}

pub fn format_enchant_cost(cost: &EnchantCost) -> String {
    format!(
        "**{} ◎** + {}",
        cost.orbs,
        format_cost_items(cost.materials)
    )
}

#[cfg(test)]
mod tests {
    use etheris_core::{
        create_boss_relic, refine_cost, EnchantmentKind, ALL_EQUIPMENT, MAX_REFINE_LEVEL,
    };
    use etheris_data::weapon::WeaponKind;
    use etheris_discord::twilight_model::id::Id;

    use super::*;

    fn test_char() -> CharacterModel {
        CharacterModel::new(
            Id::new(100),
            "Testador".into(),
            vec![],
            vec![],
            Default::default(),
        )
    }

    #[test]
    fn test_cross_crate_equipment_recipes_refines_enchants_and_boss_relics_integrity() {
        assert_eq!(ALL_EQUIPMENT.len(), 50);
        for def in ALL_EQUIPMENT {
            let item = items::get_item(def.item_id)
                .unwrap_or_else(|| panic!("Missing data item '{}' for equipment", def.item_id));
            assert!(
                item.stackable,
                "Equipment item '{}' must be stackable in etheris_data",
                def.item_id
            );
            if let Some(recipe) = def.recipe {
                assert!(!recipe.inputs.is_empty());
                for input in recipe.inputs {
                    assert!(
                        items::get_item(input.item_id).is_some(),
                        "Missing recipe input '{}' for equipment '{}'",
                        input.item_id,
                        def.item_id
                    );
                }
            }
        }

        // All 8 legacy WeaponKinds must exist in ALL_EQUIPMENT as MainHand
        for wk in [
            WeaponKind::Stick,
            WeaponKind::Knife,
            WeaponKind::Bat,
            WeaponKind::Umbrella,
            WeaponKind::Spear,
            WeaponKind::Katana,
            WeaponKind::EthriaKatana,
            WeaponKind::ScorpionFang,
        ] {
            let item = items::get_item_by_weapon(wk);
            let def = get_equipment(item.identifier).unwrap_or_else(|| {
                panic!(
                    "Legacy weapon '{}' missing from ALL_EQUIPMENT",
                    item.identifier
                )
            });
            assert_eq!(def.slot, EquipmentSlot::MainHand);
        }

        for tier in 1..=5 {
            for lv in 1..=MAX_REFINE_LEVEL {
                let cost = refine_cost(tier, lv).unwrap();
                for mat in cost.materials {
                    assert!(
                        items::get_item(mat.item_id).is_some(),
                        "Missing refine material '{}' for T{tier} +{lv}",
                        mat.item_id
                    );
                }
            }
        }

        for ench in EnchantmentKind::ALL {
            for mat in ench.cost().materials {
                assert!(
                    items::get_item(mat.item_id).is_some(),
                    "Missing enchant material '{}' for {:?}",
                    mat.item_id,
                    ench
                );
            }
        }

        for boss in [
            BossKind::Garhyan,
            BossKind::Agorath,
            BossKind::Orsinium,
            BossKind::Ethria,
            BossKind::MicrolordDiabolius,
            BossKind::MacrolordVastorrant,
            BossKind::AmeliaEcho,
            BossKind::Yiuricat,
        ] {
            let key = boss_kind_to_key(boss);
            assert!(
                create_boss_relic(key, "check".into()).is_some(),
                "Missing boss relic template for {boss:?} ({key})"
            );
        }
    }

    #[test]
    fn test_equip_swap_unequip_preserves_upgraded_gear_and_stacks_base_gear() {
        let mut ch = test_char();
        ch.add_item(items::equipment::COPPER_HELMET, 2, None);
        ch.add_item(items::equipment::STEEL_HELMET, 1, None);
        ch.add_orbs(500);
        ch.add_item(items::material::COPPER_BAR, 10, None);

        // Equip copper helmet + refine it to +1
        let eq1 = equip_character_item(&mut ch, "Elmo de Cobre").unwrap();
        assert_eq!(eq1.slot, EquipmentSlot::Head);
        assert_eq!(
            ch.get_inventory_item(&items::equipment::COPPER_HELMET)
                .map(|i| i.quantity),
            Some(1)
        );
        refine_character_slot(&mut ch, EquipmentSlot::Head).unwrap();

        // Swap for Steel Helmet -> refined Copper Helmet +1 must go to upgraded_gear (NOT inventory)
        let swap = equip_character_item(&mut ch, "Elmo de Aço").unwrap();
        assert!(swap.swapped_out_label.is_some());
        assert_eq!(ch.upgraded_gear.len(), 1);
        assert_eq!(ch.upgraded_gear[0].item_id, "copper_helmet");
        assert_eq!(ch.upgraded_gear[0].refine_level, 1);

        // Unequip Steel Helmet -> +0 base item stacks cleanly back into inventory
        let un = unequip_character_slot(&mut ch, EquipmentSlot::Head).unwrap();
        assert_eq!(un.slot, EquipmentSlot::Head);
        assert!(ch.has_item(&items::equipment::STEEL_HELMET, 1));

        // Re-equipping Copper Helmet picks up the +1 version from upgraded_gear
        let eq_up = equip_character_item(&mut ch, "copper_helmet").unwrap();
        assert!(eq_up.equipped_label.contains("+1"));
        assert!(ch.upgraded_gear.is_empty());
    }

    #[test]
    fn test_equip_legacy_weapon_syncs_character_weapon_field() {
        let mut ch = test_char();
        ch.add_item(items::tool::KATANA, 1, None);
        equip_character_item(&mut ch, "Katana").unwrap();
        assert_eq!(ch.weapon, Some(WeaponKind::Katana));

        // Swap to Bronze Sword (not a legacy WeaponKind) -> character.weapon clears to None
        ch.add_item(items::equipment::BRONZE_SWORD, 1, None);
        equip_character_item(&mut ch, "Espada de Bronze").unwrap();
        assert_eq!(ch.weapon, None);
        assert!(ch.has_item(&items::tool::KATANA, 1));
    }

    #[test]
    fn test_forge_equipment_consumes_materials_grants_xp_and_city_preservation() {
        let mut ch = test_char();
        let mut acc = AccountState::new("100".into());
        ch.travel_to(etheris_data::world::regions::WorldRegion::SwordTown);

        // Copper Buckler needs Smithing Lv 1 + 2 copper_bar + 1 plank per craft; forge 10
        ch.add_item(items::material::COPPER_BAR, 20, None);
        ch.add_item(items::material::PLANK, 10, None);

        let report =
            forge_character_equipment(&mut ch, &mut acc, "Broquel de Cobre", 10, 42).unwrap();
        assert_eq!(report.quantity_forged, 10);
        assert_eq!(report.profession, ProfessionKind::Smithing);
        assert!(report.xp_gained >= 480);
        assert!(ch.has_item(&items::equipment::COPPER_BUCKLER, 10));
        assert!(ch.professions.xp(ProfessionKind::Smithing) > 0);
        assert!(etheris_core::pool_xp(&acc, ProfessionKind::Smithing) > 0);

        let total_bars_spent = report
            .consumed_items
            .get("copper_bar")
            .copied()
            .unwrap_or(0);
        assert_eq!(total_bars_spent, (10 - report.preserved_cycles) * 2);
        assert!(
            total_bars_spent <= 20,
            "Cannot spend more copper_bar than required"
        );
    }

    #[test]
    fn test_refine_and_enchant_equipped_slot_updates_stats_and_enforces_costs() {
        let mut ch = test_char();
        ch.add_item(items::equipment::COPPER_CHESTPLATE, 1, None);
        equip_character_item(&mut ch, "Peitoral de Cobre").unwrap();

        // Fail without orbs/materials
        assert!(matches!(
            refine_character_slot(&mut ch, EquipmentSlot::Chest),
            Err(EquipmentServiceError::Core(
                EquipmentError::InsufficientOrbs { .. }
            ))
        ));

        ch.add_orbs(1000);
        ch.add_item(items::material::COPPER_BAR, 5, None);
        ch.add_item(items::material::IRON_BAR, 5, None);
        ch.add_item(items::material::STARDUST, 5, None);

        let r = refine_character_slot(&mut ch, EquipmentSlot::Chest).unwrap();
        assert_eq!(r.new_level, 1);
        assert_eq!(r.orbs_spent, 60);
        assert_eq!(ch.orbs, 940);
        assert!(r.delta.diff().defense >= 1);

        let e = enchant_character_slot(&mut ch, EquipmentSlot::Chest, EnchantmentKind::Fortified)
            .unwrap();
        assert_eq!(e.new_enchantment, EnchantmentKind::Fortified);
        assert_eq!(e.delta.diff().defense, 10);
        assert_eq!(e.delta.diff().damage_reduction_pct, 3);
        assert_eq!(ch.orbs, 940 - 350);
    }

    #[test]
    fn test_relic_vault_deposit_withdraw_and_capacity_limit() {
        let mut ch = test_char();
        let mut acc = AccountState::new("100".into());

        for (i, boss) in ["garhyan", "agorath", "orsinium", "ethria"]
            .iter()
            .enumerate()
        {
            let r = create_boss_relic(boss, format!("r_{i}")).unwrap();
            ch.relic_bag.push(r);
        }

        deposit_relic_to_vault(&mut ch, &mut acc, "1").unwrap();
        deposit_relic_to_vault(&mut ch, &mut acc, "1").unwrap();
        deposit_relic_to_vault(&mut ch, &mut acc, "1").unwrap();
        assert_eq!(acc.relic_vault.len(), MAX_RELIC_VAULT_SLOTS);
        assert_eq!(ch.relic_bag.len(), 1);

        let full_err = deposit_relic_to_vault(&mut ch, &mut acc, "1").unwrap_err();
        assert_eq!(
            full_err,
            EquipmentServiceError::Lineage(LineageError::VaultFull)
        );
        assert_eq!(ch.relic_bag.len(), 1); // rollback/no mutation

        let withdrawn = withdraw_relic_from_vault(&mut ch, &mut acc, 2).unwrap();
        assert_eq!(acc.relic_vault.len(), 2);
        assert_eq!(ch.relic_bag.len(), 2);
        assert_eq!(withdrawn.item_identifier, "relic_agorath_creed");

        // Equip withdrawn relic
        let eq_r = equip_character_item(&mut ch, "Sinete de Duelo de Agorath").unwrap();
        assert_eq!(eq_r.slot, EquipmentSlot::Ring);
        assert_eq!(ch.equipment.active_relic_passives().len(), 1);
    }

    #[test]
    fn test_compare_item_with_loadout_computes_exact_delta() {
        let mut ch = test_char();
        ch.add_item(items::equipment::COPPER_BUCKLER, 1, None);
        equip_character_item(&mut ch, "Broquel de Cobre").unwrap();

        let cmp = compare_item_with_loadout(&ch, "Escudo de Ferro").unwrap();
        assert_eq!(cmp.slot, EquipmentSlot::OffHand);
        assert_eq!(cmp.delta.diff().defense, 10); // 18 - 8
        assert_eq!(cmp.delta.diff().damage_reduction_pct, 3); // 6 - 3
        assert_eq!(cmp.delta.diff().resistance_bonus, 35); // 60 - 25
        assert_eq!(cmp.delta.diff().vitality_bonus, 15);
    }
}
