use std::collections::BTreeMap;

use chrono::{Duration, Utc};

use crate::{
    account::{AccountState, MasteryProgress},
    autofarm::{
        compute_autofarm_metrics, settle_autofarm_session, start_autofarm_session,
        AutoFarmSettleMode, AutoFarmTargetKind, AutoFarmTargetSnapshot, PlayerCombatSnapshot,
        DEFAULT_SAFETY_THRESHOLD_PCT,
    },
    combat_v2::{
        default_anomalies_for_boss, default_barrier_for_boss, record_bestiary_victory,
        BattleAnomaly, CharacterCombatStyles,
    },
    dungeons::{get_dungeon, ALL_DUNGEONS},
    equipment::{
        get_boss_relic_template, refine_cost, CombatStyle, EquipmentLoadout, EquipmentSlot,
        EquippedGear, EquippedItem, ALL_EQUIPMENT,
    },
    mastery::{compute_action_modifiers, mastery_xp_for_level, max_pool_xp, MAX_MASTERY_LEVEL},
    professions::{
        actions_for_profession, xp_for_level, ProfessionAction, ProfessionCategory, ProfessionKind,
        MAX_PROFESSION_LEVEL,
    },
    world::RegionId,
};

#[derive(Debug, Clone, PartialEq)]
pub struct ProfessionCurveSummary {
    pub profession: ProfessionKind,
    pub action_count: usize,
    pub xp_per_hour_lv1: u64,
    pub xp_per_hour_lv99: u64,
    pub actions_to_99_base: u64,
    pub hours_to_50_base: f64,
    pub hours_to_99_base: f64,
    pub hours_to_99_mastered: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RefineTierSummary {
    pub tier: u8,
    pub total_orbs_0_to_5: i64,
    pub total_materials_0_to_5: Vec<(String, usize)>,
    pub sample_loadout_power_plus0: i32,
    pub sample_loadout_power_plus5: i32,
    pub power_gain: i32,
    pub orbs_per_power_point: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AutoFarmScenarioReport {
    pub build_name: String,
    pub target_name: String,
    pub safe_mode_kills_12h: u64,
    pub safe_mode_orbs_per_hour: f64,
    pub safe_mode_food_per_hour: f64,
    pub safe_mode_stop_reason: String,
    pub safe_mode_died: bool,
    pub safe_mode_vitality_lost: i32,
    pub risky_mode_kills_12h: u64,
    pub risky_mode_orbs_per_hour: f64,
    pub risky_mode_died: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BossScalingSummary {
    pub boss_key: String,
    pub boss_name: String,
    pub dungeon_id: String,
    pub dungeon_tier: u8,
    pub recommended_pl: i64,
    pub effective_hp: i32,
    pub estimated_attack: i32,
    pub turns_to_kill_matching_build: u32,
    pub chest_avg_orbs: i64,
    pub has_relic_template: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BalanceReport {
    pub professions: Vec<ProfessionCurveSummary>,
    pub refining: Vec<RefineTierSummary>,
    pub autofarm_matrix: Vec<AutoFarmScenarioReport>,
    pub bosses: Vec<BossScalingSummary>,
    pub warnings: Vec<String>,
}

fn best_region_for_action(action: &ProfessionAction) -> RegionId {
    if action.profession.category() == ProfessionCategory::Production {
        return RegionId::SwordTown;
    }
    if action.profession == ProfessionKind::Astrology {
        return RegionId::PrimordialRift;
    }

    RegionId::ALL
        .iter()
        .copied()
        .find(|region| action.is_available_in_region(*region))
        .unwrap_or(RegionId::Greenagis)
}

fn best_action_at_level<'a>(
    account: &AccountState,
    actions: &'a [&'static ProfessionAction],
    level: u32,
) -> Option<(&'a ProfessionAction, f64, f64)> {
    actions
        .iter()
        .copied()
        .filter(|action| action.required_level <= level)
        .map(|action| {
            let region = best_region_for_action(action);
            let mods = compute_action_modifiers(account, action, region);
            let interval_secs = (mods.effective_interval_ms as f64) / 1000.0;
            let expected_xp = (action.base_xp as f64 * mods.xp_multiplier).max(1.0);
            let xp_per_sec = expected_xp / interval_secs;
            (action, interval_secs, xp_per_sec)
        })
        .max_by(|a, b| a.2.total_cmp(&b.2))
}

fn simulate_profession_path(
    account: &AccountState,
    actions: &[&'static ProfessionAction],
) -> (f64, f64, u64, u64, u64) {
    let mut total_secs = 0.0;
    let mut secs_to_50 = 0.0;
    let mut total_actions: u64 = 0;

    let lv1_xp_hr = best_action_at_level(account, actions, 1)
        .map(|(_, _, xp_sec)| (xp_sec * 3600.0).round() as u64)
        .unwrap_or(0);
    let lv99_xp_hr = best_action_at_level(account, actions, MAX_PROFESSION_LEVEL)
        .map(|(_, _, xp_sec)| (xp_sec * 3600.0).round() as u64)
        .unwrap_or(0);

    for level in 1..MAX_PROFESSION_LEVEL {
        let delta_xp = xp_for_level(level + 1).saturating_sub(xp_for_level(level)) as f64;
        if let Some((action, interval_secs, _)) = best_action_at_level(account, actions, level) {
            let region = best_region_for_action(action);
            let mods = compute_action_modifiers(account, action, region);
            let xp_per_action = (action.base_xp as f64 * mods.xp_multiplier).max(1.0);
            let needed_actions = (delta_xp / xp_per_action).ceil() as u64;
            total_actions = total_actions.saturating_add(needed_actions);
            total_secs += (needed_actions as f64) * interval_secs;
        }
        if level + 1 == 50 {
            secs_to_50 = total_secs;
        }
    }

    (
        secs_to_50 / 3600.0,
        total_secs / 3600.0,
        total_actions,
        lv1_xp_hr,
        lv99_xp_hr,
    )
}

pub fn simulate_profession_curves() -> Vec<ProfessionCurveSummary> {
    let base_account = AccountState::new("sim_base".to_string());

    ProfessionKind::ALL
        .iter()
        .copied()
        .map(|profession| {
            let actions = actions_for_profession(profession);
            let (hours_to_50_base, hours_to_99_base, actions_to_99_base, xp_lv1, xp_lv99) =
                simulate_profession_path(&base_account, &actions);

            let mut mastered_account = AccountState::new("sim_mastered".to_string());
            let mut progress = MasteryProgress {
                pool_xp: (max_pool_xp(profession) * 95) / 100 + 1,
                node_xp: BTreeMap::new(),
            };
            let max_node = mastery_xp_for_level(MAX_MASTERY_LEVEL);
            for action in &actions {
                progress.node_xp.insert(action.id.to_string(), max_node);
            }
            mastered_account
                .mastery
                .insert(profession.key().to_string(), progress);

            let (_, hours_to_99_mastered, _, _, _) =
                simulate_profession_path(&mastered_account, &actions);

            ProfessionCurveSummary {
                profession,
                action_count: actions.len(),
                xp_per_hour_lv1: xp_lv1,
                xp_per_hour_lv99: xp_lv99,
                actions_to_99_base,
                hours_to_50_base,
                hours_to_99_base,
                hours_to_99_mastered,
            }
        })
        .collect()
}

pub fn simulate_forging_and_refining() -> Vec<RefineTierSummary> {
    (1_u8..=5_u8)
        .map(|tier| {
            let mut total_orbs: i64 = 0;
            let mut materials: BTreeMap<String, usize> = BTreeMap::new();
            for level in 1_u8..=5_u8 {
                if let Some(cost) = refine_cost(tier, level) {
                    total_orbs = total_orbs.saturating_add(cost.orbs);
                    for mat in cost.materials {
                        *materials.entry(mat.item_id.to_string()).or_insert(0) += mat.quantity;
                    }
                }
            }

            let mut loadout_p0 = EquipmentLoadout::default();
            let mut loadout_p5 = EquipmentLoadout::default();
            for slot in EquipmentSlot::ALL {
                if let Some(best) = ALL_EQUIPMENT
                    .iter()
                    .filter(|def| def.slot == slot && def.recipe.is_some() && def.tier <= tier)
                    .max_by_key(|def| (def.tier, def.base_stats.combat_power_score()))
                {
                    *loadout_p0.slot_mut(slot) = Some(EquippedItem::Standard(EquippedGear {
                        item_id: best.item_id.to_string(),
                        refine_level: 0,
                        enchantment: None,
                    }));
                    *loadout_p5.slot_mut(slot) = Some(EquippedItem::Standard(EquippedGear {
                        item_id: best.item_id.to_string(),
                        refine_level: 5,
                        enchantment: None,
                    }));
                }
            }

            let power_p0 = loadout_p0.total_stats().combat_power_score();
            let power_p5 = loadout_p5.total_stats().combat_power_score();
            let power_gain = power_p5.saturating_sub(power_p0);
            let orbs_per_power_point = if power_gain > 0 {
                (total_orbs as f64) / (power_gain as f64)
            } else {
                total_orbs as f64
            };

            RefineTierSummary {
                tier,
                total_orbs_0_to_5: total_orbs,
                total_materials_0_to_5: materials.into_iter().collect(),
                sample_loadout_power_plus0: power_p0,
                sample_loadout_power_plus5: power_p5,
                power_gain,
                orbs_per_power_point,
            }
        })
        .collect()
}

struct SimBuildArchetype {
    name: &'static str,
    food_item_id: &'static str,
    food_heal_amount: i32,
    snapshot: PlayerCombatSnapshot,
}

fn build_archetypes() -> [SimBuildArchetype; 5] {
    [
        SimBuildArchetype {
            name: "Iniciante (T1)",
            food_item_id: "slice_of_bread",
            food_heal_amount: 35,
            snapshot: PlayerCombatSnapshot {
                combat_style: CombatStyle::Melee,
                style_level: 5,
                attack_power: 28,
                defense: 8,
                damage_reduction_pct: 2,
                crit_chance_pct: 4,
                max_resistance: 120,
                max_vitality: 35,
                max_ether: 25,
                ether_regen_per_turn: 2,
                active_blessings: vec![],
                anomaly_protections: vec![],
                has_lifesteal_pct: 0,
                turn_resistance_regen: 0,
            },
        },
        SimBuildArchetype {
            name: "Intermediário (T2 +3)",
            food_item_id: "cooked_trout",
            food_heal_amount: 85,
            snapshot: PlayerCombatSnapshot {
                combat_style: CombatStyle::Ranged,
                style_level: 20,
                attack_power: 82,
                defense: 28,
                damage_reduction_pct: 10,
                crit_chance_pct: 10,
                max_resistance: 260,
                max_vitality: 75,
                max_ether: 70,
                ether_regen_per_turn: 4,
                active_blessings: vec![],
                anomaly_protections: vec![BattleAnomaly::ToxicMiasma],
                has_lifesteal_pct: 0,
                turn_resistance_regen: 0,
            },
        },
        SimBuildArchetype {
            name: "Campeão (T3 +3)",
            food_item_id: "vital_tonic",
            food_heal_amount: 125,
            snapshot: PlayerCombatSnapshot {
                combat_style: CombatStyle::Ranged,
                style_level: 32,
                attack_power: 130,
                defense: 48,
                damage_reduction_pct: 16,
                crit_chance_pct: 14,
                max_resistance: 400,
                max_vitality: 110,
                max_ether: 110,
                ether_regen_per_turn: 6,
                active_blessings: vec![],
                anomaly_protections: vec![BattleAnomaly::ToxicMiasma, BattleAnomaly::ScorchingHeat],
                has_lifesteal_pct: 0,
                turn_resistance_regen: 0,
            },
        },
        SimBuildArchetype {
            name: "Veterano (T4 +4)",
            food_item_id: "hunter_ration",
            food_heal_amount: 160,
            snapshot: PlayerCombatSnapshot {
                combat_style: CombatStyle::Ether,
                style_level: 45,
                attack_power: 175,
                defense: 68,
                damage_reduction_pct: 22,
                crit_chance_pct: 18,
                max_resistance: 540,
                max_vitality: 145,
                max_ether: 150,
                ether_regen_per_turn: 9,
                active_blessings: vec![],
                anomaly_protections: vec![
                    BattleAnomaly::ToxicMiasma,
                    BattleAnomaly::ScorchingHeat,
                    BattleAnomaly::FrostbiteAura,
                ],
                has_lifesteal_pct: 0,
                turn_resistance_regen: 0,
            },
        },
        SimBuildArchetype {
            name: "Endgame (T5 +5 + Relíquias)",
            food_item_id: "ether_feast",
            food_heal_amount: 260,
            snapshot: PlayerCombatSnapshot {
                combat_style: CombatStyle::Ranged,
                style_level: 75,
                attack_power: 310,
                defense: 118,
                damage_reduction_pct: 32,
                crit_chance_pct: 26,
                max_resistance: 980,
                max_vitality: 260,
                max_ether: 280,
                ether_regen_per_turn: 16,
                active_blessings: vec![],
                anomaly_protections: BattleAnomaly::ALL.to_vec(),
                has_lifesteal_pct: 18,
                turn_resistance_regen: 18,
            },
        },
    ]
}

struct BossSpec {
    boss_key: &'static str,
    boss_name: &'static str,
    dungeon_id: &'static str,
    dungeon_tier: u8,
    recommended_pl: i64,
    combat_style: CombatStyle,
    resistance: i32,
    vitality: i32,
    strength: i32,
    intelligence: i32,
    potential_mult: f64,
    defense: i32,
    orbs_range: (i64, i64),
    xp_range: (u32, u32),
}

const BOSS_SPECS: &[BossSpec] = &[
    BossSpec {
        boss_key: "garhyan",
        boss_name: "Garhyan",
        dungeon_id: "rat_catacombs",
        dungeon_tier: 1,
        recommended_pl: 60,
        combat_style: CombatStyle::Ether,
        resistance: 560,
        vitality: 160,
        strength: 28,
        intelligence: 52,
        potential_mult: 1.5,
        defense: 16,
        orbs_range: (300, 500),
        xp_range: (200, 300),
    },
    BossSpec {
        boss_key: "agorath",
        boss_name: "Agorath",
        dungeon_id: "sunken_bastion",
        dungeon_tier: 2,
        recommended_pl: 150,
        combat_style: CombatStyle::Melee,
        resistance: 980,
        vitality: 280,
        strength: 70,
        intelligence: 39,
        potential_mult: 1.5,
        defense: 24,
        orbs_range: (500, 800),
        xp_range: (250, 400),
    },
    BossSpec {
        boss_key: "orsinium",
        boss_name: "Orsinium",
        dungeon_id: "sunscar_citadel",
        dungeon_tier: 3,
        recommended_pl: 260,
        combat_style: CombatStyle::Melee,
        resistance: 1428,
        vitality: 515,
        strength: 112,
        intelligence: 25,
        potential_mult: 1.5,
        defense: 34,
        orbs_range: (650, 950),
        xp_range: (350, 500),
    },
    BossSpec {
        boss_key: "ethria",
        boss_name: "Ethria",
        dungeon_id: "evento_templo",
        dungeon_tier: 4,
        recommended_pl: 340,
        combat_style: CombatStyle::Ether,
        resistance: 1850,
        vitality: 520,
        strength: 62,
        intelligence: 145,
        potential_mult: 1.5,
        defense: 32,
        orbs_range: (750, 1100),
        xp_range: (400, 600),
    },
    BossSpec {
        boss_key: "microlord_diabolius",
        boss_name: "Microlorde Diabolius",
        dungeon_id: "glacial_sanctum",
        dungeon_tier: 4,
        recommended_pl: 400,
        combat_style: CombatStyle::Ether,
        resistance: 2350,
        vitality: 500,
        strength: 28,
        intelligence: 160,
        potential_mult: 1.0,
        defense: 38,
        orbs_range: (900, 1400),
        xp_range: (500, 750),
    },
    BossSpec {
        boss_key: "macrolord_vastorrant",
        boss_name: "Macrolorde Vastorránt",
        dungeon_id: "ethereal_abyss",
        dungeon_tier: 5,
        recommended_pl: 550,
        combat_style: CombatStyle::Melee,
        resistance: 2450,
        vitality: 1350,
        strength: 165,
        intelligence: 115,
        potential_mult: 2.0,
        defense: 48,
        orbs_range: (1400, 2200),
        xp_range: (700, 1100),
    },
    BossSpec {
        boss_key: "amelia_echo",
        boss_name: "Eco de Amelia",
        dungeon_id: "amelia_shattered_citadel",
        dungeon_tier: 6,
        recommended_pl: 680,
        combat_style: CombatStyle::Ether,
        resistance: 3100,
        vitality: 1650,
        strength: 120,
        intelligence: 190,
        potential_mult: 2.0,
        defense: 58,
        orbs_range: (2000, 3000),
        xp_range: (1100, 1600),
    },
    BossSpec {
        boss_key: "yiuricat",
        boss_name: "Yiuricat",
        dungeon_id: "abnegation_altar",
        dungeon_tier: 7,
        recommended_pl: 820,
        combat_style: CombatStyle::Ranged,
        resistance: 3900,
        vitality: 2100,
        strength: 175,
        intelligence: 185,
        potential_mult: 2.2,
        defense: 68,
        orbs_range: (2800, 4200),
        xp_range: (1500, 2200),
    },
];

fn estimate_boss_attack(spec: &BossSpec) -> i32 {
    let stat = match spec.combat_style {
        CombatStyle::Melee => spec.strength as f64,
        CombatStyle::Ranged => spec.strength as f64 * 0.6 + spec.intelligence as f64 * 0.4,
        CombatStyle::Ether => spec.intelligence as f64,
    };
    ((10.0 + stat * 2.0) * (spec.potential_mult * 0.65))
        .round()
        .max(6.0) as i32
}

fn boss_target_snapshot(spec: &BossSpec) -> AutoFarmTargetSnapshot {
    AutoFarmTargetSnapshot {
        target_kind: AutoFarmTargetKind::Enemy,
        target_key: spec.boss_key.to_string(),
        enemy_id_for_slayer: Some(spec.boss_key.to_string()),
        display_name: spec.boss_name.to_string(),
        combat_style: spec.combat_style,
        total_hp: spec.resistance + spec.vitality,
        barrier: default_barrier_for_boss(spec.boss_key),
        attack_power: estimate_boss_attack(spec),
        defense: spec.defense,
        anomaly: default_anomalies_for_boss(spec.boss_key).first().copied(),
        waves: 1,
        orbs_range: spec.orbs_range,
        xp_range: spec.xp_range,
        drops: vec![],
        relic_boss_key: Some(spec.boss_key.to_string()),
        relic_drop_chance_pct: 35,
    }
}

fn regular_target_snapshot(
    key: &str,
    name: &str,
    style: CombatStyle,
    hp: i32,
    atk: i32,
    def: i32,
    orbs_range: (i64, i64),
    xp_range: (u32, u32),
) -> AutoFarmTargetSnapshot {
    AutoFarmTargetSnapshot {
        target_kind: AutoFarmTargetKind::Enemy,
        target_key: key.to_string(),
        enemy_id_for_slayer: Some(key.to_string()),
        display_name: name.to_string(),
        combat_style: style,
        total_hp: hp,
        barrier: 0,
        attack_power: atk,
        defense: def,
        anomaly: None,
        waves: 1,
        orbs_range,
        xp_range,
        drops: vec![],
        relic_boss_key: None,
        relic_drop_chance_pct: 0,
    }
}

fn run_single_autofarm_12h(
    build: &SimBuildArchetype,
    target: &AutoFarmTargetSnapshot,
    risky_mode: bool,
) -> (u64, i64, usize, String, bool, i32) {
    let now = Utc::now();
    let mut account = AccountState::new("sim_af".to_string());
    record_bestiary_victory(&mut account, &target.target_key, now, &[], true);

    let mut res = build.snapshot.max_resistance;
    let mut vit = build.snapshot.max_vitality;
    let initial_vit = vit;
    let mut food_stock = 500usize;

    let session = match start_autofarm_session(
        &account,
        build.snapshot.clone(),
        target.clone(),
        res,
        vit,
        Some(build.food_item_id.to_string()),
        build.food_heal_amount,
        food_stock,
        DEFAULT_SAFETY_THRESHOLD_PCT,
        risky_mode,
        now,
    ) {
        Ok((session, _)) => session,
        Err(err) => return (0, 0, 0, format!("{err}"), false, 0),
    };

    let mut active = Some(session);
    let mut styles = CharacterCombatStyles::default();
    let report = settle_autofarm_session(
        &mut active,
        &mut styles,
        &mut account,
        &mut res,
        &mut vit,
        &mut food_stock,
        now + Duration::hours(12),
        AutoFarmSettleMode::Continue,
    )
    .expect("started autofarm session should settle");

    let reason = report
        .stop_reason
        .as_ref()
        .map(ToString::to_string)
        .unwrap_or_else(|| "12h concluídas".to_string());
    let vitality_lost = initial_vit.saturating_sub(report.ending_vitality);

    (
        report.kills_completed,
        report.orbs_gained,
        report.food_consumed,
        reason,
        report.died_in_risky_mode,
        vitality_lost,
    )
}

pub fn simulate_autofarm_matrix() -> Vec<AutoFarmScenarioReport> {
    let archetypes = build_archetypes();
    let rat = regular_target_snapshot(
        "giant_rat",
        "Rato Gigante",
        CombatStyle::Melee,
        85,
        8,
        2,
        (5, 9),
        (20, 40),
    );
    let bandit = regular_target_snapshot(
        "novice_bandit",
        "Bandido Novato",
        CombatStyle::Melee,
        105,
        14,
        4,
        (14, 22),
        (20, 30),
    );
    let mud_golem = regular_target_snapshot(
        "mud_golem",
        "Golem de Lama",
        CombatStyle::Melee,
        375,
        35,
        12,
        (45, 60),
        (50, 80),
    );
    let garhyan = boss_target_snapshot(&BOSS_SPECS[0]);
    let orsinium = boss_target_snapshot(&BOSS_SPECS[2]);
    let vastorrant = boss_target_snapshot(&BOSS_SPECS[5]);

    let pairs: [(&SimBuildArchetype, &AutoFarmTargetSnapshot); 7] = [
        (&archetypes[0], &rat),
        (&archetypes[0], &bandit),
        (&archetypes[0], &vastorrant),
        (&archetypes[1], &mud_golem),
        (&archetypes[1], &garhyan),
        (&archetypes[3], &orsinium),
        (&archetypes[4], &vastorrant),
    ];

    pairs
        .into_iter()
        .map(|(build, target)| {
            let (safe_kills, safe_orbs, safe_food, safe_reason, safe_died, safe_vitality_lost) =
                run_single_autofarm_12h(build, target, false);
            let (risky_kills, risky_orbs, _, _, risky_died, _) =
                run_single_autofarm_12h(build, target, true);

            AutoFarmScenarioReport {
                build_name: build.name.to_string(),
                target_name: target.display_name.clone(),
                safe_mode_kills_12h: safe_kills,
                safe_mode_orbs_per_hour: (safe_orbs as f64) / 12.0,
                safe_mode_food_per_hour: (safe_food as f64) / 12.0,
                safe_mode_stop_reason: safe_reason,
                safe_mode_died: safe_died,
                safe_mode_vitality_lost: safe_vitality_lost,
                risky_mode_kills_12h: risky_kills,
                risky_mode_orbs_per_hour: (risky_orbs as f64) / 12.0,
                risky_mode_died: risky_died,
            }
        })
        .collect()
}

pub fn simulate_boss_and_dungeon_scaling() -> Vec<BossScalingSummary> {
    let archetypes = build_archetypes();

    BOSS_SPECS
        .iter()
        .map(|spec| {
            let target = boss_target_snapshot(spec);
            let build_idx = (spec.dungeon_tier as usize).saturating_sub(1).min(4);
            let metrics = compute_autofarm_metrics(&archetypes[build_idx].snapshot, &target);
            let chest_avg_orbs = get_dungeon(spec.dungeon_id)
                .map(|d| (d.chest_orbs.0 + d.chest_orbs.1) / 2)
                .unwrap_or((spec.orbs_range.0 + spec.orbs_range.1) / 2);

            BossScalingSummary {
                boss_key: spec.boss_key.to_string(),
                boss_name: spec.boss_name.to_string(),
                dungeon_id: spec.dungeon_id.to_string(),
                dungeon_tier: spec.dungeon_tier,
                recommended_pl: spec.recommended_pl,
                effective_hp: spec.resistance
                    + spec.vitality
                    + default_barrier_for_boss(spec.boss_key),
                estimated_attack: estimate_boss_attack(spec),
                turns_to_kill_matching_build: metrics.turns_per_kill,
                chest_avg_orbs,
                has_relic_template: get_boss_relic_template(spec.boss_key).is_some(),
            }
        })
        .collect()
}

pub fn run_full_balance_simulation() -> BalanceReport {
    let professions = simulate_profession_curves();
    let refining = simulate_forging_and_refining();
    let autofarm_matrix = simulate_autofarm_matrix();
    let bosses = simulate_boss_and_dungeon_scaling();

    let mut warnings = Vec::new();

    for prof in &professions {
        if prof.hours_to_99_base < 1.0 || prof.hours_to_99_base > 2000.0 {
            warnings.push(format!(
                "Profissão {} fora da faixa esperada de 1h..2000h até nv 99: {:.1}h",
                prof.profession.display_name(),
                prof.hours_to_99_base
            ));
        }
    }

    for pair in refining.windows(2) {
        if pair[1].total_orbs_0_to_5 <= pair[0].total_orbs_0_to_5 {
            warnings.push(format!(
                "Custo de refino não monotônico entre Tier {} ({}) e Tier {} ({})",
                pair[0].tier, pair[0].total_orbs_0_to_5, pair[1].tier, pair[1].total_orbs_0_to_5
            ));
        }
    }

    for pair in ALL_DUNGEONS.windows(2) {
        if pair[1].recommended_pl <= pair[0].recommended_pl {
            warnings.push(format!(
                "PL recomendado de dungeon fora de ordem: {} ({}) vs {} ({})",
                pair[0].id, pair[0].recommended_pl, pair[1].id, pair[1].recommended_pl
            ));
        }
    }

    for row in &autofarm_matrix {
        if row.safe_mode_died || row.safe_mode_vitality_lost > 0 {
            warnings.push(format!(
                "FALHA DE SEGURANÇA Auto-Farm: {} vs {} causou perda de vitalidade ({}) ou morte ({})",
                row.build_name, row.target_name, row.safe_mode_vitality_lost, row.safe_mode_died
            ));
        }
    }

    for boss in &bosses {
        if !boss.has_relic_template {
            warnings.push(format!(
                "Boss '{}' sem RelicTemplate definido",
                boss.boss_key
            ));
        }
    }

    for pair in bosses.windows(2) {
        if pair[1].effective_hp <= pair[0].effective_hp {
            warnings.push(format!(
                "HP efetivo dos bosses fora de ordem: {} ({}) vs {} ({})",
                pair[0].boss_key, pair[0].effective_hp, pair[1].boss_key, pair[1].effective_hp
            ));
        }
    }

    BalanceReport {
        professions,
        refining,
        autofarm_matrix,
        bosses,
        warnings,
    }
}

pub fn format_balance_report(report: &BalanceReport) -> String {
    let mut out = String::new();
    out.push_str("# Relatório de Simulação de Balanceamento — Etheris Next\n\n");

    out.push_str("## 1. Curva das 9 Profissões (1 -> 99)\n\n");
    out.push_str("| Profissão | Nós | XP/h Nv1 | XP/h Nv99 | Ações 1->99 | Horas Nv50 | Horas Nv99 (Base) | Horas Nv99 (Maestria) |\n");
    out.push_str("|---|---:|---:|---:|---:|---:|---:|---:|\n");
    for p in &report.professions {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {:.1}h | {:.1}h | {:.1}h |\n",
            p.profession.display_name(),
            p.action_count,
            p.xp_per_hour_lv1,
            p.xp_per_hour_lv99,
            p.actions_to_99_base,
            p.hours_to_50_base,
            p.hours_to_99_base,
            p.hours_to_99_mastered
        ));
    }

    out.push_str("\n## 2. Economia de Refino (+0 -> +5 por Tier)\n\n");
    out.push_str("| Tier | Orbs (+0..+5) | Poder +0 | Poder +5 | Ganho | Orbs / Ponto de Poder | Materiais |\n");
    out.push_str("|---:|---:|---:|---:|---:|---:|---|\n");
    for r in &report.refining {
        let mats = r
            .total_materials_0_to_5
            .iter()
            .map(|(id, qty)| format!("{qty}x {id}"))
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!(
            "| T{} | {} | {} | {} | +{} | {:.1} | {} |\n",
            r.tier,
            r.total_orbs_0_to_5,
            r.sample_loadout_power_plus0,
            r.sample_loadout_power_plus5,
            r.power_gain,
            r.orbs_per_power_point,
            mats
        ));
    }

    out.push_str("\n## 3. Matriz de Auto-Farm (12h Seguro vs Arriscado)\n\n");
    out.push_str("| Arquétipo | Alvo | Kills Seguro | Orbs/h | Comida/h | Morte Seguro | Status Seguro | Kills Arriscado | Morte Arriscado |\n");
    out.push_str("|---|---|---:|---:|---:|:---:|---|---:|:---:|\n");
    for a in &report.autofarm_matrix {
        out.push_str(&format!(
            "| {} | {} | {} | {:.1} | {:.1} | {} | {} | {} | {} |\n",
            a.build_name,
            a.target_name,
            a.safe_mode_kills_12h,
            a.safe_mode_orbs_per_hour,
            a.safe_mode_food_per_hour,
            if a.safe_mode_died { "SIM" } else { "não" },
            a.safe_mode_stop_reason,
            a.risky_mode_kills_12h,
            if a.risky_mode_died { "SIM" } else { "não" },
        ));
    }

    out.push_str("\n## 4. Escalonamento dos 8 Bosses & Dungeons\n\n");
    out.push_str("| Boss | Origem | Tier | PL Rec. | HP Efetivo | ATK Est. | Turnos (Build Equiv.) | Baú Orbs Méd. | Relíquia |\n");
    out.push_str("|---|---|---:|---:|---:|---:|---:|---:|:---:|\n");
    for b in &report.bosses {
        out.push_str(&format!(
            "| {} | {} | T{} | {} | {} | {} | {} | {} | {} |\n",
            b.boss_name,
            b.dungeon_id,
            b.dungeon_tier,
            b.recommended_pl,
            b.effective_hp,
            b.estimated_attack,
            b.turns_to_kill_matching_build,
            b.chest_avg_orbs,
            if b.has_relic_template { "sim" } else { "NÃO" }
        ));
    }

    out.push_str("\n## 5. Alertas\n\n");
    if report.warnings.is_empty() {
        out.push_str("- Nenhum alerta crítico detectado.\n");
    } else {
        for warning in &report.warnings {
            out.push_str(&format!("- {warning}\n"));
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_profession_curves_converge_and_mastery_accelerates() {
        let curves = simulate_profession_curves();
        assert_eq!(curves.len(), 9);
        for curve in curves {
            assert!(curve.action_count > 0);
            assert!(curve.hours_to_50_base > 0.0);
            assert!(curve.hours_to_99_base > curve.hours_to_50_base);
            assert!(
                curve.hours_to_99_mastered < curve.hours_to_99_base,
                "mastery should accelerate {}",
                curve.profession.display_name()
            );
            assert!(curve.xp_per_hour_lv99 >= curve.xp_per_hour_lv1);
        }
    }

    #[test]
    fn test_refine_costs_and_power_scale_monotonically_across_tiers() {
        let tiers = simulate_forging_and_refining();
        assert_eq!(tiers.len(), 5);
        for item in &tiers {
            assert!(item.total_orbs_0_to_5 > 0);
            assert!(!item.total_materials_0_to_5.is_empty());
            assert!(item.sample_loadout_power_plus5 > item.sample_loadout_power_plus0);
        }
        for pair in tiers.windows(2) {
            assert!(pair[1].total_orbs_0_to_5 > pair[0].total_orbs_0_to_5);
            assert!(pair[1].sample_loadout_power_plus5 >= pair[0].sample_loadout_power_plus5);
        }
    }

    #[test]
    fn test_autofarm_safe_mode_never_causes_permadeath_or_vitality_loss() {
        let matrix = simulate_autofarm_matrix();
        assert!(!matrix.is_empty());
        for row in matrix {
            assert!(
                !row.safe_mode_died,
                "safe mode must never kill: {} vs {}",
                row.build_name, row.target_name
            );
            assert_eq!(
                row.safe_mode_vitality_lost, 0,
                "safe mode must never lose vitality: {} vs {}",
                row.build_name, row.target_name
            );
        }
    }

    #[test]
    fn test_dungeons_and_eight_bosses_scaling_and_relics() {
        for pair in ALL_DUNGEONS.windows(2) {
            assert!(pair[1].recommended_pl > pair[0].recommended_pl);
            assert!(pair[1].chest_orbs.0 > pair[0].chest_orbs.0);
        }

        let bosses = simulate_boss_and_dungeon_scaling();
        assert_eq!(bosses.len(), 8);
        for boss in bosses {
            assert!(
                boss.has_relic_template,
                "missing relic for {}",
                boss.boss_key
            );
            assert!(boss.effective_hp > 0);
            assert!(boss.estimated_attack > 0);
        }
    }

    #[test]
    fn test_boss_effective_hp_scales_strictly_across_eight_bosses() {
        let bosses = simulate_boss_and_dungeon_scaling();
        assert_eq!(bosses.len(), 8);
        for pair in bosses.windows(2) {
            assert!(
                pair[1].effective_hp > pair[0].effective_hp,
                "expected {} ({}) > {} ({})",
                pair[1].boss_key,
                pair[1].effective_hp,
                pair[0].boss_key,
                pair[0].effective_hp
            );
        }
    }

    #[test]
    fn test_autofarm_orbs_per_hour_scales_up_from_rat_to_mid_and_endgame() {
        let report = run_full_balance_simulation();
        assert!(
            report.warnings.is_empty(),
            "unexpected balance warnings: {:?}",
            report.warnings
        );

        let find = |target: &str| {
            report
                .autofarm_matrix
                .iter()
                .find(|r| r.target_name == target && r.safe_mode_kills_12h > 0)
                .unwrap_or_else(|| panic!("missing active scenario for {target}"))
        };

        let rat = find("Rato Gigante");
        let bandit = find("Bandido Novato");
        let mud = find("Golem de Lama");
        let garhyan = find("Garhyan");
        let orsinium = find("Orsinium");
        let vastorrant = find("Macrolorde Vastorránt");

        assert!(bandit.safe_mode_orbs_per_hour > rat.safe_mode_orbs_per_hour);
        assert!(mud.safe_mode_orbs_per_hour > rat.safe_mode_orbs_per_hour);
        assert!(garhyan.safe_mode_orbs_per_hour > rat.safe_mode_orbs_per_hour);
        assert!(orsinium.safe_mode_orbs_per_hour > garhyan.safe_mode_orbs_per_hour);
        assert!(vastorrant.safe_mode_orbs_per_hour > orsinium.safe_mode_orbs_per_hour);
    }
}
