use bson::oid::ObjectId;
use chrono::{DateTime, Utc};
use etheris_core::{
    assign_slayer_contract, cancel_slayer_contract, create_boss_relic, dungeon_bestiary_key,
    get_dungeon, preview_autofarm_session, purchase_slayer_shop_item, record_bestiary_victory,
    record_slayer_kill, reroll_slayer_contract, settle_autofarm_session, AccountState,
    ActiveDungeonRun, ActiveSlayerContract, AutoFarmError, AutoFarmSettleMode,
    AutoFarmSettlementReport, AutoFarmTargetKind, BlessingError, CombatStyle, DungeonError,
    EtherBlessingKind, EventLogKind, PlayerCombatSnapshot, RelicInstance, RelicPassive,
    SlayerCompletionReport, SlayerError, SlayerShopItem, SlayerTier,
};
use etheris_data::items;
use rand::{rngs::StdRng, Rng, SeedableRng};

use crate::{
    character_model::{CharacterModel, DeathCause, DeathInfo, StatAttribute},
    common::DatabaseDateTime,
    equipment_service::effective_character_loadout,
};

pub fn toggle_character_blessing(
    character: &mut CharacterModel,
    kind: EtherBlessingKind,
) -> Result<bool, BlessingError> {
    character.active_blessings.toggle(kind)
}

pub fn clear_character_blessings(character: &mut CharacterModel) {
    character.active_blessings.clear();
}

pub fn assign_character_slayer_contract(
    character: &mut CharacterModel,
    tier: Option<SlayerTier>,
    now: DateTime<Utc>,
) -> Result<ActiveSlayerContract, SlayerError> {
    assign_slayer_contract(&mut character.slayer, tier, character.pl, now)
}

pub fn reroll_character_slayer_contract(
    character: &mut CharacterModel,
    tier: Option<SlayerTier>,
    now: DateTime<Utc>,
) -> Result<ActiveSlayerContract, SlayerError> {
    reroll_slayer_contract(&mut character.slayer, tier, character.pl, now)
}

pub fn cancel_character_slayer_contract(
    character: &mut CharacterModel,
) -> Result<ActiveSlayerContract, SlayerError> {
    cancel_slayer_contract(&mut character.slayer)
}

pub fn buy_slayer_shop_item(
    character: &mut CharacterModel,
    query: &str,
) -> Result<&'static SlayerShopItem, SlayerError> {
    let shop_item = purchase_slayer_shop_item(&mut character.slayer, query)?;
    if let Some(item) = items::get_item(shop_item.item_id) {
        character.add_item(item, shop_item.quantity, None);
    }
    Ok(shop_item)
}

pub fn record_character_slayer_kill(
    character: &mut CharacterModel,
    account: &mut AccountState,
    enemy_id: &str,
) -> Option<SlayerCompletionReport> {
    let report = record_slayer_kill(&mut character.slayer, enemy_id)?;
    let total_coins = report
        .coins_awarded
        .saturating_add(report.streak_bonus_coins);
    account.event_log.push(
        EventLogKind::Combat,
        format!(
            "Contrato Slayer ({}) concluído: {} derrotado! +{} 🪙 (+{} XP Slayer · sequência {}).",
            report.tier.display_name(),
            report.enemy_name,
            total_coins,
            report.xp_awarded,
            report.new_streak
        ),
    );
    Some(report)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DungeonCheckpointRestReport {
    pub resistance_healed: i32,
    pub ether_healed: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DungeonChestReport {
    pub dungeon_id: String,
    pub dungeon_name: String,
    pub orbs_gained: i64,
    pub xp_gained: u32,
    pub style: CombatStyle,
    pub style_level_before: u32,
    pub style_level_after: u32,
    pub items_gained: Vec<(String, usize)>,
    pub relic_obtained: Option<RelicInstance>,
    pub newly_unlocked_autofarm: bool,
}

pub fn start_character_dungeon(
    character: &mut CharacterModel,
    dungeon_id: &str,
    now: DateTime<Utc>,
) -> Result<ActiveDungeonRun, DungeonError> {
    if let Some(existing) = &character.active_dungeon {
        let name = get_dungeon(&existing.dungeon_id)
            .map(|d| d.display_name.to_string())
            .unwrap_or_else(|| existing.dungeon_id.clone());
        return Err(DungeonError::AlreadyInDungeon(name));
    }

    let dungeon =
        get_dungeon(dungeon_id).ok_or_else(|| DungeonError::UnknownDungeon(dungeon_id.into()))?;

    if character.action_points < dungeon.ap_cost {
        return Err(DungeonError::InsufficientActionPoints {
            required: dungeon.ap_cost,
            available: character.action_points,
        });
    }

    character.action_points -= dungeon.ap_cost;
    let run = ActiveDungeonRun {
        dungeon_id: dungeon.id.to_string(),
        current_wave: 0,
        total_waves: dungeon.waves.len(),
        started_at: now,
        rest_used_on_wave: false,
    };
    character.active_dungeon = Some(run.clone());
    Ok(run)
}

pub fn rest_at_dungeon_checkpoint(
    character: &mut CharacterModel,
) -> Result<DungeonCheckpointRestReport, DungeonError> {
    {
        let run = character
            .active_dungeon
            .as_ref()
            .ok_or(DungeonError::NoActiveRun)?;
        if run.rest_used_on_wave {
            return Err(DungeonError::RestAlreadyUsed);
        }
    }

    let res_heal = ((character.stats.resistance.max as f64) * 0.35)
        .round()
        .max(1.0) as i32;
    let eth_heal = ((character.stats.ether.max as f64) * 0.40).round().max(1.0) as i32;

    let res_before = character.stats.resistance.value;
    character.stats.resistance.value = (res_before + res_heal).min(character.stats.resistance.max);
    let resistance_healed = character.stats.resistance.value - res_before;

    let eth_before = character.stats.ether.value;
    character.add_ether(eth_heal);
    let ether_healed = character.stats.ether.value - eth_before;

    if let Some(run) = character.active_dungeon.as_mut() {
        run.rest_used_on_wave = true;
    }

    Ok(DungeonCheckpointRestReport {
        resistance_healed,
        ether_healed,
    })
}

pub fn claim_dungeon_chest(
    character: &mut CharacterModel,
    account: &mut AccountState,
    dungeon_id: &str,
    now: DateTime<Utc>,
) -> Result<DungeonChestReport, DungeonError> {
    let dungeon =
        get_dungeon(dungeon_id).ok_or_else(|| DungeonError::UnknownDungeon(dungeon_id.into()))?;
    character.active_dungeon = None;

    let mut rng = StdRng::from_entropy();
    let orbs_gained = rng.gen_range(dungeon.chest_orbs.0..=dungeon.chest_orbs.1);
    let xp_gained = rng.gen_range(dungeon.chest_xp.0..=dungeon.chest_xp.1);

    character.add_orbs(orbs_gained);
    character.health_xp += (xp_gained + 2) / 3;
    character.intelligence_xp += (xp_gained + 2) / 3;
    character.knowledge_xp += (xp_gained + 2) / 5;
    character.strength_xp += (xp_gained + 2) / 3;

    let active_style = effective_character_loadout(character).active_combat_style();
    let (style_level_before, style_level_after) = character
        .combat_styles
        .add_xp(active_style, xp_gained.max(30) as u64);

    let mut items_gained = Vec::new();
    for drop in dungeon.chest_drops {
        if rng.gen_bool((drop.chance_pct.min(100) as f64) / 100.0) {
            let qty = rng.gen_range(drop.min_qty..=drop.max_qty);
            if qty > 0 {
                if let Some(item) = items::get_item(drop.item_id) {
                    character.add_item(item, qty, None);
                }
                items_gained.push((drop.item_id.to_string(), qty));
            }
        }
    }

    let bestiary_key = dungeon_bestiary_key(dungeon.id);
    let is_first_clear = !account
        .bestiary
        .get(&bestiary_key)
        .is_some_and(|e| e.auto_farm_unlocked);

    let relic_obtained = if is_first_clear
        || rng.gen_bool((dungeon.relic_repeat_chance_pct.min(100) as f64) / 100.0)
    {
        create_boss_relic(dungeon.relic_boss_key, ObjectId::new().to_hex()).map(|relic| {
            account.event_log.push(
                EventLogKind::Relic,
                format!(
                    "Relíquia '{}' ({}) encontrada no Baú da Dungeon {}!",
                    relic.display_name, relic.rarity, dungeon.display_name
                ),
            );
            character.relic_bag.push(relic.clone());
            relic
        })
    } else {
        None
    };

    let dropped_ids: Vec<String> = items_gained.iter().map(|(id, _)| id.clone()).collect();
    let bestiary_rep = record_bestiary_victory(account, &bestiary_key, now, &dropped_ids, true);

    account.event_log.push(
        EventLogKind::Combat,
        format!(
            "Dungeon '{}' concluída! Baú concedeu +{} ◎ e +{} XP.",
            dungeon.display_name, orbs_gained, xp_gained
        ),
    );

    Ok(DungeonChestReport {
        dungeon_id: dungeon.id.to_string(),
        dungeon_name: dungeon.display_name.to_string(),
        orbs_gained,
        xp_gained,
        style: active_style,
        style_level_before,
        style_level_after,
        items_gained,
        relic_obtained,
        newly_unlocked_autofarm: bestiary_rep.newly_unlocked_autofarm,
    })
}

pub fn abandon_character_dungeon(
    character: &mut CharacterModel,
) -> Result<ActiveDungeonRun, DungeonError> {
    character
        .active_dungeon
        .take()
        .ok_or(DungeonError::NoActiveRun)
}

pub fn scale_stat_to_target_max(base: StatAttribute, target_max: i32) -> i32 {
    if target_max <= base.max || base.max <= 0 {
        return base.value.clamp(0, target_max.max(0));
    }
    if base.value <= 0 {
        return 0;
    }
    if base.value >= base.max {
        return target_max;
    }
    let scaled = (((base.value as f64) / (base.max as f64)) * (target_max as f64)).round() as i32;
    scaled.clamp(1, target_max)
}

pub fn unscale_stat_from_target_max(combat_val: i32, combat_max: i32, base_max: i32) -> i32 {
    if base_max <= 0 || combat_val <= 0 {
        return 0;
    }
    if combat_max <= base_max {
        return combat_val.clamp(1, base_max);
    }
    if combat_val >= combat_max {
        return base_max;
    }
    let scaled = (((combat_val as f64) / (combat_max as f64)) * (base_max as f64)).round() as i32;
    scaled.clamp(1, base_max)
}

pub fn scaled_health_for_snapshot(
    character: &CharacterModel,
    player: &PlayerCombatSnapshot,
) -> (i32, i32) {
    (
        scale_stat_to_target_max(character.stats.resistance, player.max_resistance),
        scale_stat_to_target_max(character.stats.vitality, player.max_vitality),
    )
}

fn inventory_item_qty(character: &CharacterModel, item_id: Option<&str>) -> usize {
    let Some(id) = item_id else {
        return 0;
    };
    character
        .inventory
        .iter()
        .filter(|i| i.identifier == id)
        .map(|i| i.quantity)
        .sum()
}

pub fn preview_character_autofarm(
    character: &CharacterModel,
    account: &AccountState,
    now: DateTime<Utc>,
) -> Result<AutoFarmSettlementReport, AutoFarmError> {
    let Some(session) = &character.active_autofarm else {
        return Err(AutoFarmError::NoActiveSession);
    };
    let (res, vit) = scaled_health_for_snapshot(character, &session.player_snapshot);
    let food_stock = inventory_item_qty(character, session.food_item_id.as_deref());
    preview_autofarm_session(
        session,
        &character.combat_styles,
        account,
        res,
        vit,
        food_stock,
        now,
    )
}

pub fn settle_character_autofarm(
    character: &mut CharacterModel,
    account: &mut AccountState,
    now: DateTime<Utc>,
    mode: AutoFarmSettleMode,
) -> Result<
    (
        AutoFarmSettlementReport,
        Option<SlayerCompletionReport>,
        Vec<RelicInstance>,
    ),
    AutoFarmError,
> {
    let Some(snapshot) = character.active_autofarm.clone() else {
        return Err(AutoFarmError::NoActiveSession);
    };

    let (mut sim_res, mut sim_vit) =
        scaled_health_for_snapshot(character, &snapshot.player_snapshot);
    let mut food_stock = inventory_item_qty(character, snapshot.food_item_id.as_deref());

    let report = settle_autofarm_session(
        &mut character.active_autofarm,
        &mut character.combat_styles,
        account,
        &mut sim_res,
        &mut sim_vit,
        &mut food_stock,
        now,
        mode,
    )?;

    character.stats.resistance.value = unscale_stat_from_target_max(
        sim_res,
        snapshot.player_snapshot.max_resistance,
        character.stats.resistance.max,
    );
    character.stats.vitality.value = unscale_stat_from_target_max(
        sim_vit,
        snapshot.player_snapshot.max_vitality,
        character.stats.vitality.max,
    );

    if report.food_consumed > 0 {
        if let Some(food_id) = &report.food_item_id {
            if let Some(item) = items::get_item(food_id) {
                character.remove_item(item, report.food_consumed);
            }
        }
    }

    if report.orbs_gained > 0 {
        character.add_orbs(report.orbs_gained);
    }

    if report.xp_gained > 0 {
        let xp = report.xp_gained.min(u32::MAX as u64) as u32;
        character.health_xp += (xp + 2) / 3;
        character.intelligence_xp += (xp + 2) / 3;
        character.knowledge_xp += (xp + 2) / 5;
        character.strength_xp += (xp + 2) / 3;
    }

    for (item_id, qty) in report.items_looted.iter() {
        if *qty > 0 {
            if let Some(item) = items::get_item(item_id) {
                character.add_item(item, *qty, None);
            }
        }
    }

    let mut obtained_relics = Vec::new();
    for boss_key in report.relics_rolled.iter() {
        if let Some(relic) = create_boss_relic(boss_key, ObjectId::new().to_hex()) {
            account.event_log.push(
                EventLogKind::Relic,
                format!(
                    "Relíquia '{}' ({}) obtida durante Auto-Farm em {}!",
                    relic.display_name, relic.rarity, report.target_name
                ),
            );
            character.relic_bag.push(relic.clone());
            obtained_relics.push(relic);
        }
    }

    let mut slayer_report = None;
    if report.kills_completed > 0 {
        if let Some(slayer_enemy_id) = &snapshot.target.enemy_id_for_slayer {
            for _ in 0..report.kills_completed {
                if character
                    .slayer
                    .active_contract
                    .as_ref()
                    .is_none_or(|c| c.enemy_id != *slayer_enemy_id)
                {
                    break;
                }
                if let Some(rep) = record_character_slayer_kill(character, account, slayer_enemy_id)
                {
                    slayer_report = Some(rep);
                    break;
                }
            }
        }
    }

    if report.kills_completed > 0 && !report.died_in_risky_mode {
        match snapshot.target.target_kind {
            AutoFarmTargetKind::Dungeon => {
                if let Some(dungeon_id) = snapshot.target.target_key.strip_prefix("dungeon:") {
                    crate::quest_service::on_character_dungeon_cleared(
                        character, account, dungeon_id, now,
                    );
                }
            }
            AutoFarmTargetKind::Enemy => {
                crate::quest_service::on_character_enemy_defeated_many(
                    character,
                    account,
                    &snapshot.target.target_key,
                    report.kills_completed.min(u32::MAX as u64) as u32,
                    now,
                );
                if let Some(boss_key) = &snapshot.target.relic_boss_key {
                    crate::quest_service::on_character_boss_defeated(
                        character, account, boss_key, now,
                    );
                }
            }
        }
    }

    if report.died_in_risky_mode {
        character.alive = false;
        character.stats.vitality.value = 0;
        character.stats.resistance.value = 0;
        character.death_info = Some(DeathInfo {
            cause: DeathCause::Vitality,
            date: DatabaseDateTime::now(),
        });
    }

    Ok((report, slayer_report, obtained_relics))
}

pub fn build_player_combat_snapshot(character: &CharacterModel) -> PlayerCombatSnapshot {
    let loadout = effective_character_loadout(character);
    let gear = loadout.total_stats();
    let passives = loadout.active_relic_passives();
    let combat_style = loadout.active_combat_style();
    let style_level = character.combat_styles.level(combat_style);

    let base_attr = match combat_style {
        CombatStyle::Melee => character.stats.strength_level as f64 * 2.2,
        CombatStyle::Ranged => {
            character.stats.strength_level as f64 * 1.4
                + character.stats.intelligence_level as f64 * 0.8
        }
        CombatStyle::Ether => character.stats.intelligence_level as f64 * 2.2,
    };
    let style_gear_atk = match combat_style {
        CombatStyle::Melee => gear.physical_attack,
        CombatStyle::Ranged => gear.ranged_attack,
        CombatStyle::Ether => gear.ether_attack,
    };
    let attack_power = ((12.0 + base_attr) * (character.potential.max(0.5) * 0.9)).round() as i32
        + style_gear_atk.max(0);

    let has_lifesteal_pct: u8 = passives
        .iter()
        .filter_map(|p| match p {
            RelicPassive::LifestealPct(pct) => Some(*pct as u16),
            _ => None,
        })
        .sum::<u16>()
        .min(100) as u8;

    let turn_resistance_regen: i32 = passives
        .iter()
        .filter_map(|p| match p {
            RelicPassive::TurnResistanceRegen(amt) => Some(*amt),
            _ => None,
        })
        .sum();

    let max_resistance = character.stats.resistance.max + gear.resistance_bonus;
    let max_vitality = character.stats.vitality.max + gear.vitality_bonus;
    let max_ether = character.stats.ether.max + gear.ether_bonus;
    let ether_regen_per_turn =
        ((max_ether as f64 * 0.05).floor() as i32) + gear.ether_regen_bonus.max(0);

    PlayerCombatSnapshot {
        combat_style,
        style_level,
        attack_power,
        defense: gear.defense,
        damage_reduction_pct: gear.damage_reduction_pct,
        crit_chance_pct: gear.crit_chance_pct,
        max_resistance,
        max_vitality,
        max_ether,
        ether_regen_per_turn,
        active_blessings: character.active_blessings.active.clone(),
        anomaly_protections: loadout.anomaly_protections(),
        has_lifesteal_pct,
        turn_resistance_regen,
    }
}

#[cfg(test)]
mod tests {
    use chrono::Duration;
    use etheris_core::{
        start_autofarm_session, AutoFarmDropSpec, AutoFarmStopReason, AutoFarmTargetKind,
        AutoFarmTargetSnapshot, ALL_DUNGEONS, ALL_SLAYER_SHOP_ITEMS,
    };
    use etheris_discord::twilight_model::id::Id;

    use super::*;

    fn test_char() -> CharacterModel {
        CharacterModel::new(
            Id::new(300),
            "DungeonSlayer".into(),
            vec![],
            vec![],
            Default::default(),
        )
    }

    #[test]
    fn test_cross_crate_dungeons_and_slayer_shop_items_exist_in_etheris_data() {
        for dungeon in ALL_DUNGEONS {
            for drop in dungeon.chest_drops {
                assert!(
                    items::get_item(drop.item_id).is_some(),
                    "Missing chest drop item '{}' in dungeon '{}'",
                    drop.item_id,
                    dungeon.id
                );
            }
        }

        for shop_item in ALL_SLAYER_SHOP_ITEMS {
            assert!(
                items::get_item(shop_item.item_id).is_some(),
                "Missing Slayer shop item '{}'",
                shop_item.item_id
            );
        }
    }

    #[test]
    fn test_slayer_lifecycle_shop_and_equip_protection() {
        let mut ch = test_char();
        let mut acc = AccountState::new("300".into());
        let now = Utc::now();

        let contract =
            assign_character_slayer_contract(&mut ch, Some(SlayerTier::Easy), now).unwrap();
        let eid = contract.enemy_id.clone();
        let req = contract.required_kills;

        let mut completion = None;
        for _ in 0..req {
            completion = record_character_slayer_kill(&mut ch, &mut acc, &eid);
        }
        assert!(completion.is_some());
        assert!(ch.slayer.active_contract.is_none());

        ch.slayer.coins = 100;
        let bought = buy_slayer_shop_item(&mut ch, "Mascara Anti-Miasma").unwrap();
        assert_eq!(bought.item_id, "slayer_miasma_mask");
        assert!(ch.has_item(&items::equipment::SLAYER_MIASMA_MASK, 1));

        let eq =
            crate::equipment_service::equip_character_item(&mut ch, "Máscara Anti-Miasma").unwrap();
        assert!(effective_character_loadout(&ch)
            .protects_against(etheris_core::BattleAnomaly::ToxicMiasma));
        assert_eq!(eq.slot, etheris_core::EquipmentSlot::Head);
    }

    #[test]
    fn test_dungeon_start_rest_and_chest_claim_unlocks_bestiary() {
        let mut ch = test_char();
        let mut acc = AccountState::new("300".into());
        let now = Utc::now();

        ch.stats.resistance.value = 50;
        ch.stats.ether.value = 5;

        let run = start_character_dungeon(&mut ch, "rat_catacombs", now).unwrap();
        assert_eq!(run.total_waves, 3);

        let rest = rest_at_dungeon_checkpoint(&mut ch).unwrap();
        assert!(rest.resistance_healed > 0);
        assert!(rest.ether_healed > 0);
        assert_eq!(
            rest_at_dungeon_checkpoint(&mut ch),
            Err(DungeonError::RestAlreadyUsed)
        );

        let chest = claim_dungeon_chest(&mut ch, &mut acc, "rat_catacombs", now).unwrap();
        assert!(chest.orbs_gained >= 250);
        assert!(chest.relic_obtained.is_some());
        assert!(chest.newly_unlocked_autofarm);
        assert!(acc.bestiary["dungeon:rat_catacombs"].auto_farm_unlocked);
        assert!(ch.active_dungeon.is_none());
    }

    #[test]
    fn test_autofarm_gate_real_food_consumption_and_safe_retreat() {
        let mut ch = test_char();
        let mut acc = AccountState::new("300".into());
        let t0 = Utc::now();

        let player_snap = PlayerCombatSnapshot {
            combat_style: CombatStyle::Melee,
            style_level: 8,
            attack_power: 24,
            defense: 10,
            damage_reduction_pct: 5,
            crit_chance_pct: 8,
            max_resistance: 100,
            max_vitality: 30,
            max_ether: 30,
            ether_regen_per_turn: 3,
            active_blessings: vec![],
            anomaly_protections: vec![],
            has_lifesteal_pct: 0,
            turn_resistance_regen: 0,
        };
        let target_snap = AutoFarmTargetSnapshot {
            target_kind: AutoFarmTargetKind::Enemy,
            target_key: "giant_rat".into(),
            enemy_id_for_slayer: Some("giant_rat".into()),
            display_name: "Rato Gigante".into(),
            combat_style: CombatStyle::Ranged,
            total_hp: 95,
            barrier: 0,
            attack_power: 35,
            defense: 3,
            anomaly: None,
            waves: 1,
            orbs_range: (10, 15),
            xp_range: (20, 40),
            drops: vec![AutoFarmDropSpec {
                item_id: "paper".into(),
                min_qty: 1,
                max_qty: 1,
                chance_pct: 100,
            }],
            relic_boss_key: None,
            relic_drop_chance_pct: 0,
        };

        // 1. Fails without Bestiary victory
        let err = start_autofarm_session(
            &acc,
            player_snap.clone(),
            target_snap.clone(),
            100,
            30,
            Some("bread".into()),
            60,
            2,
            30,
            false,
            t0,
        )
        .unwrap_err();
        assert!(matches!(err, AutoFarmError::TargetNotUnlocked(_)));

        // 2. Unlock + add 2 Bread to inventory
        record_bestiary_victory(&mut acc, "giant_rat", t0, &[], true);
        ch.add_item(items::consumable::BREAD, 2, None);

        let (sess, _) = start_autofarm_session(
            &acc,
            player_snap,
            target_snap,
            100,
            30,
            Some("bread".into()),
            60,
            2,
            30,
            false,
            t0,
        )
        .unwrap();
        ch.active_autofarm = Some(sess);

        let (report, _, _) = settle_character_autofarm(
            &mut ch,
            &mut acc,
            t0 + Duration::minutes(45),
            AutoFarmSettleMode::Continue,
        )
        .unwrap();

        assert_eq!(report.stop_reason, Some(AutoFarmStopReason::OutOfFood));
        assert!(ch.alive);
        assert!(ch.stats.resistance.value >= 1);
        assert_eq!(ch.stats.vitality.value, 30);
        assert!(ch.get_inventory_item(&items::consumable::BREAD).is_none());
        assert!(ch.orbs > 0);
        assert!(ch.has_item(&items::material::PAPER, 1));
    }
}
