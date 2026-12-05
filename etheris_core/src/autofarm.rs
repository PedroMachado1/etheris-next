use std::{collections::BTreeMap, fmt::Display};

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    account::AccountState,
    combat_v2::{
        record_bestiary_victory, BattleAnomaly, CharacterCombatStyles, EtherBlessingKind,
        TriangleRelation,
    },
    equipment::CombatStyle,
    event_log::EventLogKind,
    mastery::effective_offline_cap_hours,
};

pub const MIN_SAFETY_THRESHOLD_PCT: u8 = 15;
pub const MAX_SAFETY_THRESHOLD_PCT: u8 = 80;
pub const DEFAULT_SAFETY_THRESHOLD_PCT: u8 = 30;
pub const RISKY_ORBS_BONUS_MULTIPLIER: f64 = 1.25;
pub const RISKY_DROP_BONUS_PCT: u8 = 20;
pub const MAX_SIM_TURNS_PER_KILL: u32 = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AutoFarmTargetKind {
    Enemy,
    Dungeon,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoFarmDropSpec {
    pub item_id: String,
    pub min_qty: usize,
    pub max_qty: usize,
    pub chance_pct: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoFarmTargetSnapshot {
    pub target_kind: AutoFarmTargetKind,
    pub target_key: String,
    #[serde(default)]
    pub enemy_id_for_slayer: Option<String>,
    pub display_name: String,
    pub combat_style: CombatStyle,
    pub total_hp: i32,
    pub barrier: i32,
    pub attack_power: i32,
    pub defense: i32,
    #[serde(default)]
    pub anomaly: Option<BattleAnomaly>,
    pub waves: u8,
    pub orbs_range: (i64, i64),
    pub xp_range: (u32, u32),
    #[serde(default)]
    pub drops: Vec<AutoFarmDropSpec>,
    #[serde(default)]
    pub relic_boss_key: Option<String>,
    #[serde(default)]
    pub relic_drop_chance_pct: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerCombatSnapshot {
    pub combat_style: CombatStyle,
    pub style_level: u32,
    pub attack_power: i32,
    pub defense: i32,
    pub damage_reduction_pct: i32,
    pub crit_chance_pct: i32,
    pub max_resistance: i32,
    pub max_vitality: i32,
    pub max_ether: i32,
    pub ether_regen_per_turn: i32,
    #[serde(default)]
    pub active_blessings: Vec<EtherBlessingKind>,
    #[serde(default)]
    pub anomaly_protections: Vec<BattleAnomaly>,
    #[serde(default)]
    pub has_lifesteal_pct: u8,
    #[serde(default)]
    pub turn_resistance_regen: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveAutoFarmSession {
    pub target: AutoFarmTargetSnapshot,
    pub player_snapshot: PlayerCombatSnapshot,
    #[serde(default)]
    pub food_item_id: Option<String>,
    pub food_heal_amount: i32,
    pub safety_threshold_pct: u8,
    pub risky_mode: bool,
    pub started_at: DateTime<Utc>,
    pub last_settled_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AutoFarmStopReason {
    ManualStop,
    OutOfFood,
    SafetyRetreat,
    LethalThreatDetected { enemy_max_hit: i32, safe_floor: i32 },
    TargetTooStrong,
    KilledInRiskyMode,
}

impl Display for AutoFarmStopReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ManualStop => write!(f, "Encerrado manualmente"),
            Self::OutOfFood => write!(
                f,
                "Pausado com segurança ao esgotar a comida de Auto-Eat"
            ),
            Self::SafetyRetreat => write!(
                f,
                "Fuga automática de segurança ativada antes de zerar Resistência"
            ),
            Self::LethalThreatDetected {
                enemy_max_hit,
                safe_floor,
            } => write!(
                f,
                "Pausado por risco letal (dano máx. `{enemy_max_hit}` incompatível com limiar `{safe_floor}`)"
            ),
            Self::TargetTooStrong => write!(
                f,
                "Alvo forte demais para simulação segura (> {MAX_SIM_TURNS_PER_KILL} turnos/abate)"
            ),
            Self::KilledInRiskyMode => {
                write!(f, "Personagem morreu no modo Auto-Farm Arriscado")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutoFarmSettleMode {
    Continue,
    Stop(AutoFarmStopReason),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutoFarmError {
    TargetNotUnlocked(String),
    InvalidSafetyThreshold(u8),
    LethalThreatOnStart {
        enemy_max_hit: i32,
        max_resistance: i32,
        safe_floor: i32,
    },
    TargetTooStrong(String),
    MissingFoodStock(String),
    NoActiveSession,
    CharacterDead,
}

impl Display for AutoFarmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TargetNotUnlocked(name) => write!(
                f,
                "Auto-Farm bloqueado para **{name}**! Você precisa obter ao menos **1 vitória tática manual** contra este alvo primeiro (Bestiário)."
            ),
            Self::InvalidSafetyThreshold(pct) => write!(
                f,
                "Limiar de segurança inválido (`{pct}%`). Informe um valor entre `{MIN_SAFETY_THRESHOLD_PCT}%` e `{MAX_SAFETY_THRESHOLD_PCT}%`."
            ),
            Self::LethalThreatOnStart {
                enemy_max_hit,
                max_resistance,
                safe_floor,
            } => write!(
                f,
                "Auto-Farm Seguro recusado para evitar Permadeath! O golpe máximo simulado do alvo (`{enemy_max_hit}`) é alto demais para sua Resistência (`{max_resistance}`) com limiar de segurança em `{safe_floor}`. Melhore seu equipamento, use proteção ambiental, leve comida melhor ou ative o modo arriscado."
            ),
            Self::TargetTooStrong(name) => write!(
                f,
                "**{name}** é forte demais para o Auto-Farm no momento (supera {MAX_SIM_TURNS_PER_KILL} turnos por abate)."
            ),
            Self::MissingFoodStock(food_id) => write!(
                f,
                "Você não possui nenhuma unidade da comida `{food_id}` no inventário!"
            ),
            Self::NoActiveSession => write!(f, "Você não possui nenhuma sessão de Auto-Farm ativa."),
            Self::CharacterDead => write!(f, "Seu personagem está morto e não pode executar Auto-Farm."),
        }
    }
}

impl std::error::Error for AutoFarmError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutoFarmSimulationMetrics {
    pub player_dpt: i32,
    pub enemy_avg_hit: i32,
    pub enemy_max_hit: i32,
    pub turns_per_kill: u32,
    pub seconds_per_kill: u64,
    pub triangle: TriangleRelation,
    pub anomaly_mitigated: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AutoFarmSettlementReport {
    pub target_name: String,
    pub target_key: String,
    pub target_kind: AutoFarmTargetKind,
    pub risky_mode: bool,
    pub elapsed_seconds: i64,
    pub effective_elapsed_seconds: i64,
    pub offline_cap_hours: u32,
    pub hit_offline_cap: bool,
    pub kills_completed: u64,
    pub orbs_gained: i64,
    pub xp_gained: u64,
    pub style_xp_gained: u64,
    pub combat_style: CombatStyle,
    pub style_level_before: u32,
    pub style_level_after: u32,
    pub items_looted: BTreeMap<String, usize>,
    pub relics_rolled: Vec<String>,
    pub food_item_id: Option<String>,
    pub food_consumed: usize,
    pub ending_resistance: i32,
    pub ending_vitality: i32,
    pub stop_reason: Option<AutoFarmStopReason>,
    pub session_still_active: bool,
    pub died_in_risky_mode: bool,
    pub metrics: AutoFarmSimulationMetrics,
}

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn from_seed(started_ms: i64, settled_ms: i64, target_key: &str) -> Self {
        let mut seed = (started_ms as u64)
            .rotate_left(13)
            ^ (settled_ms as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ fnv1a_64(target_key.as_bytes());
        if seed == 0 {
            seed = 0xD6E8_FEB8_6659_FD93;
        }
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn next_f64(&mut self) -> f64 {
        const SCALE: f64 = 1.0 / ((1u64 << 53) as f64);
        ((self.next_u64() >> 11) as f64) * SCALE
    }

    fn range_i64(&mut self, min: i64, max: i64) -> i64 {
        if max <= min {
            return min;
        }
        let span = (max - min + 1) as u64;
        min + ((self.next_u64() % span) as i64)
    }

    fn range_usize(&mut self, min: usize, max: usize) -> usize {
        if max <= min {
            return min;
        }
        let span = (max - min + 1) as u64;
        min + ((self.next_u64() % span) as usize)
    }
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01B3);
    }
    hash
}

pub fn compute_autofarm_metrics(
    player: &PlayerCombatSnapshot,
    target: &AutoFarmTargetSnapshot,
) -> AutoFarmSimulationMetrics {
    let triangle = player.combat_style.triangle_against(target.combat_style);
    let anomaly_mitigated = match target.anomaly {
        None => true,
        Some(anom) => {
            anom.protection_item_id().is_none() || player.anomaly_protections.contains(&anom)
        }
    };

    let has_fury = player.active_blessings.contains(&EtherBlessingKind::Fury);
    let has_precision = player
        .active_blessings
        .contains(&EtherBlessingKind::Precision);
    let has_arcane = player
        .active_blessings
        .contains(&EtherBlessingKind::ArcaneSurge);
    let has_aegis = player
        .active_blessings
        .contains(&EtherBlessingKind::IronAegis);
    let has_breaker = player
        .active_blessings
        .contains(&EtherBlessingKind::BarrierBreaker);

    let mut atk = (player.attack_power.max(6) as f64)
        * CharacterCombatStyles::style_damage_multiplier(player.style_level)
        * triangle.damage_multiplier();

    if has_fury && player.combat_style != CombatStyle::Ether {
        atk *= 1.15;
    }
    if has_arcane && player.combat_style == CombatStyle::Ether {
        atk *= 1.18;
    }
    if has_breaker {
        atk *= 1.10;
    }
    if target.anomaly == Some(BattleAnomaly::OverloadedArena)
        && player.combat_style == CombatStyle::Ether
    {
        atk *= 1.15;
    }

    let eff_crit = (player.crit_chance_pct
        + if has_precision { 8 } else { 0 }
        + if target.anomaly == Some(BattleAnomaly::EtherealInstability) {
            10
        } else {
            0
        })
    .clamp(0, 75);
    let expected_crit_mul = 1.0 + (eff_crit as f64 / 100.0) * 0.5;
    atk *= expected_crit_mul;

    let target_mit = (target.defense.max(0) as f64) * 0.30;
    let player_dpt = (atk - target_mit).max(4.0).round() as i32;

    let effective_barrier = if target.barrier <= 0 {
        0
    } else if has_breaker {
        ((target.barrier as f64) / 1.5).ceil() as i32
    } else {
        target.barrier
    };

    let carapace_extra = if target.anomaly == Some(BattleAnomaly::RegenerativeCarapace) {
        ((effective_barrier.max(target.total_hp / 4)) as f64 * 0.12).round() as i32
    } else {
        0
    };

    let effective_hp = target.total_hp.max(1) + effective_barrier + carapace_extra;
    let turns_per_kill = ((effective_hp as f64) / (player_dpt.max(1) as f64))
        .ceil()
        .max(1.0) as u32;
    let seconds_per_kill =
        (turns_per_kill as u64 * 4 + (target.waves.saturating_sub(1) as u64 * 8)).clamp(12, 180);

    let enemy_tri = target.combat_style.triangle_against(player.combat_style);
    let eff_def = player.defense.max(0) + if has_aegis { 12 } else { 0 };
    let eff_dr = (player.damage_reduction_pct + if has_aegis { 12 } else { 0 }).clamp(0, 75);
    let raw_enemy = (target.attack_power.max(4) as f64) * enemy_tri.damage_multiplier();
    let after_def = (raw_enemy - (eff_def as f64) * 0.45).max(2.0);
    let mitigated = (after_def * (1.0 - (eff_dr as f64) / 100.0)).max(1.0);

    let (enemy_avg_hit, enemy_max_hit) = if !anomaly_mitigated {
        let avg = (mitigated * 1.25).round().max(1.0) as i32;
        let max_h = (mitigated * 1.30 * 1.10).round().max(avg as f64) as i32;
        (avg, max_h)
    } else {
        let avg = mitigated.round().max(1.0) as i32;
        let max_h = (mitigated * 1.10).round().max(avg as f64) as i32;
        (avg, max_h)
    };

    AutoFarmSimulationMetrics {
        player_dpt,
        enemy_avg_hit,
        enemy_max_hit,
        turns_per_kill,
        seconds_per_kill,
        triangle,
        anomaly_mitigated,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn start_autofarm_session(
    account: &AccountState,
    player: PlayerCombatSnapshot,
    target: AutoFarmTargetSnapshot,
    current_resistance: i32,
    current_vitality: i32,
    food_item_id: Option<String>,
    food_heal_amount: i32,
    food_stock: usize,
    safety_threshold_pct: u8,
    risky_mode: bool,
    now: DateTime<Utc>,
) -> Result<(ActiveAutoFarmSession, AutoFarmSimulationMetrics), AutoFarmError> {
    if current_vitality <= 0 {
        return Err(AutoFarmError::CharacterDead);
    }

    if !account
        .bestiary
        .get(&target.target_key)
        .is_some_and(|e| e.auto_farm_unlocked)
    {
        return Err(AutoFarmError::TargetNotUnlocked(target.display_name));
    }

    if !(MIN_SAFETY_THRESHOLD_PCT..=MAX_SAFETY_THRESHOLD_PCT).contains(&safety_threshold_pct) {
        return Err(AutoFarmError::InvalidSafetyThreshold(safety_threshold_pct));
    }

    if let Some(ref food_id) = food_item_id {
        if food_stock == 0 {
            return Err(AutoFarmError::MissingFoodStock(food_id.clone()));
        }
    }

    let metrics = compute_autofarm_metrics(&player, &target);
    if metrics.turns_per_kill > MAX_SIM_TURNS_PER_KILL {
        return Err(AutoFarmError::TargetTooStrong(target.display_name));
    }

    if !risky_mode {
        let safe_floor =
            ((player.max_resistance as f64) * (safety_threshold_pct as f64 / 100.0)).round() as i32;
        let max_buffer = (player.max_resistance - safe_floor).max(1);
        let can_heal_above_hit = food_item_id.is_some()
            && food_stock > 0
            && (current_resistance + food_heal_amount.max(0)).min(player.max_resistance)
                > metrics.enemy_max_hit;

        if metrics.enemy_max_hit >= max_buffer
            || (metrics.enemy_max_hit >= current_resistance.max(1) && !can_heal_above_hit)
        {
            return Err(AutoFarmError::LethalThreatOnStart {
                enemy_max_hit: metrics.enemy_max_hit,
                max_resistance: player.max_resistance,
                safe_floor,
            });
        }
    }

    let session = ActiveAutoFarmSession {
        target,
        player_snapshot: player,
        food_item_id,
        food_heal_amount: food_heal_amount.max(0),
        safety_threshold_pct,
        risky_mode,
        started_at: now,
        last_settled_at: now,
    };

    Ok((session, metrics))
}

pub fn preview_autofarm_session(
    session: &ActiveAutoFarmSession,
    combat_styles: &CharacterCombatStyles,
    account: &AccountState,
    current_resistance: i32,
    current_vitality: i32,
    food_stock: usize,
    now: DateTime<Utc>,
) -> Result<AutoFarmSettlementReport, AutoFarmError> {
    let mut active_clone = Some(session.clone());
    let mut styles_clone = combat_styles.clone();
    let mut acc_clone = account.clone();
    let mut res_clone = current_resistance;
    let mut vit_clone = current_vitality;
    let mut stock_clone = food_stock;

    settle_autofarm_session(
        &mut active_clone,
        &mut styles_clone,
        &mut acc_clone,
        &mut res_clone,
        &mut vit_clone,
        &mut stock_clone,
        now,
        AutoFarmSettleMode::Continue,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn settle_autofarm_session(
    active: &mut Option<ActiveAutoFarmSession>,
    combat_styles: &mut CharacterCombatStyles,
    account: &mut AccountState,
    current_resistance: &mut i32,
    current_vitality: &mut i32,
    food_stock: &mut usize,
    now: DateTime<Utc>,
    mode: AutoFarmSettleMode,
) -> Result<AutoFarmSettlementReport, AutoFarmError> {
    let session_snapshot = active.clone().ok_or(AutoFarmError::NoActiveSession)?;
    if *current_vitality <= 0 {
        return Err(AutoFarmError::CharacterDead);
    }

    let elapsed_seconds = (now - session_snapshot.last_settled_at)
        .num_seconds()
        .max(0);
    let offline_cap_hours = effective_offline_cap_hours(account);
    let cap_seconds = (offline_cap_hours as i64) * 3600;
    let effective_elapsed_seconds = elapsed_seconds.min(cap_seconds);
    let hit_offline_cap = elapsed_seconds > cap_seconds;

    let player = &session_snapshot.player_snapshot;
    let target = &session_snapshot.target;
    let metrics = compute_autofarm_metrics(player, target);

    let safe_floor =
        (((player.max_resistance as f64) * (session_snapshot.safety_threshold_pct as f64 / 100.0))
            .round() as i32)
            .max(1);

    let mut rng = SplitMix64::from_seed(
        session_snapshot.started_at.timestamp_millis(),
        now.timestamp_millis(),
        &target.target_key,
    );

    let mut kills_completed: u64 = 0;
    let mut orbs_gained: i64 = 0;
    let mut xp_gained: u64 = 0;
    let mut total_style_xp: u64 = 0;
    let mut items_looted: BTreeMap<String, usize> = BTreeMap::new();
    let mut relics_rolled: Vec<String> = Vec::new();
    let mut food_consumed: usize = 0;
    let mut stop_reason: Option<AutoFarmStopReason> = None;
    let mut died_in_risky_mode = false;

    let blessing_cost: i32 = player
        .active_blessings
        .iter()
        .map(|b| b.ether_per_turn())
        .sum();
    let mut sim_ether = player.max_ether;

    if metrics.turns_per_kill > MAX_SIM_TURNS_PER_KILL {
        stop_reason = Some(AutoFarmStopReason::TargetTooStrong);
    } else if !session_snapshot.risky_mode
        && metrics.enemy_max_hit >= (player.max_resistance - safe_floor).max(1)
    {
        stop_reason = Some(AutoFarmStopReason::LethalThreatDetected {
            enemy_max_hit: metrics.enemy_max_hit,
            safe_floor,
        });
    } else {
        let max_kills =
            (effective_elapsed_seconds as u64) / metrics.seconds_per_kill.max(1);

        'kills: for _ in 0..max_kills {
            for _turn in 0..metrics.turns_per_kill {
                if !session_snapshot.risky_mode {
                    while *current_resistance <= safe_floor
                        || *current_resistance <= metrics.enemy_max_hit
                    {
                        if session_snapshot.food_item_id.is_some()
                            && *food_stock > 0
                            && session_snapshot.food_heal_amount > 0
                            && *current_resistance < player.max_resistance
                        {
                            *food_stock -= 1;
                            food_consumed += 1;
                            *current_resistance = (*current_resistance
                                + session_snapshot.food_heal_amount)
                                .min(player.max_resistance);
                        } else {
                            *current_resistance = (*current_resistance).max(1);
                            stop_reason = Some(
                                if *current_resistance <= metrics.enemy_max_hit
                                    && (*food_stock > 0 || session_snapshot.food_item_id.is_none())
                                {
                                    AutoFarmStopReason::LethalThreatDetected {
                                        enemy_max_hit: metrics.enemy_max_hit,
                                        safe_floor,
                                    }
                                } else if session_snapshot.food_item_id.is_some() {
                                    AutoFarmStopReason::OutOfFood
                                } else {
                                    AutoFarmStopReason::SafetyRetreat
                                },
                            );
                            break 'kills;
                        }
                    }
                } else if *current_resistance <= safe_floor
                    && session_snapshot.food_item_id.is_some()
                    && *food_stock > 0
                    && session_snapshot.food_heal_amount > 0
                    && *current_resistance < player.max_resistance
                {
                    *food_stock -= 1;
                    food_consumed += 1;
                    *current_resistance = (*current_resistance + session_snapshot.food_heal_amount)
                        .min(player.max_resistance);
                }

                // Roll enemy turn damage in [0.9 * avg ..= max_hit]
                let min_hit = ((metrics.enemy_avg_hit as f64) * 0.90).floor().max(1.0) as i64;
                let max_hit = (metrics.enemy_max_hit as i64).max(min_hit);
                let dmg = rng.range_i64(min_hit, max_hit) as i32;

                if !session_snapshot.risky_mode {
                    if *current_resistance - dmg <= 0 {
                        *current_resistance = (*current_resistance).max(1);
                        stop_reason = Some(AutoFarmStopReason::SafetyRetreat);
                        break 'kills;
                    }
                    *current_resistance -= dmg;
                } else if dmg <= *current_resistance {
                    *current_resistance -= dmg;
                } else {
                    let vital_dmg = dmg - *current_resistance;
                    *current_resistance = 0;
                    *current_vitality = (*current_vitality - vital_dmg).max(0);
                    if *current_vitality <= 0 {
                        died_in_risky_mode = true;
                        stop_reason = Some(AutoFarmStopReason::KilledInRiskyMode);
                        break 'kills;
                    }
                }

                // Blessings & turn sustain
                let blessings_active = blessing_cost == 0 || sim_ether >= blessing_cost;
                if blessings_active {
                    sim_ether -= blessing_cost;
                }
                sim_ether = (sim_ether + player.ether_regen_per_turn).min(player.max_ether);

                let vital_pulse = if blessings_active
                    && player
                        .active_blessings
                        .contains(&EtherBlessingKind::VitalPulse)
                {
                    ((player.max_resistance as f64 * 0.05).round() as i32).max(10)
                } else {
                    0
                };
                let lifesteal = if player.has_lifesteal_pct > 0 {
                    ((metrics.player_dpt as f64)
                        * (player.has_lifesteal_pct.min(100) as f64 / 100.0))
                        .round() as i32
                } else {
                    0
                };
                let turn_heal = player.turn_resistance_regen.max(0) + vital_pulse + lifesteal;
                if turn_heal > 0 && *current_resistance > 0 {
                    *current_resistance =
                        (*current_resistance + turn_heal).min(player.max_resistance);
                }
            }

            kills_completed += 1;

            let raw_orbs = rng.range_i64(target.orbs_range.0, target.orbs_range.1);
            let kill_orbs = if session_snapshot.risky_mode {
                ((raw_orbs as f64) * RISKY_ORBS_BONUS_MULTIPLIER).round() as i64
            } else {
                raw_orbs
            };
            orbs_gained = orbs_gained.saturating_add(kill_orbs.max(0));

            let kill_xp = rng.range_i64(target.xp_range.0 as i64, target.xp_range.1 as i64).max(0) as u64;
            xp_gained = xp_gained.saturating_add(kill_xp);
            total_style_xp = total_style_xp.saturating_add(kill_xp.max(10));

            for drop in &target.drops {
                let effective_chance = if session_snapshot.risky_mode {
                    drop.chance_pct.saturating_add(RISKY_DROP_BONUS_PCT).min(100)
                } else {
                    drop.chance_pct.min(100)
                };
                if rng.next_f64() * 100.0 < effective_chance as f64 {
                    let qty = rng.range_usize(drop.min_qty, drop.max_qty);
                    if qty > 0 {
                        *items_looted.entry(drop.item_id.clone()).or_insert(0) += qty;
                    }
                }
            }

            if let Some(boss_key) = &target.relic_boss_key {
                let relic_chance = if session_snapshot.risky_mode {
                    target
                        .relic_drop_chance_pct
                        .saturating_add(5)
                        .min(100)
                } else {
                    target.relic_drop_chance_pct.min(100)
                };
                if relic_chance > 0 && rng.next_f64() * 100.0 < relic_chance as f64 {
                    relics_rolled.push(boss_key.clone());
                }
            }

            // Light recovery between hunts
            if *current_resistance > 0 && target.target_kind == AutoFarmTargetKind::Enemy {
                let rest = (player.max_resistance / 10).max(5);
                *current_resistance = (*current_resistance + rest).min(player.max_resistance);
            }
            sim_ether = (sim_ether + (player.max_ether / 4).max(5)).min(player.max_ether);
        }
    }

    if stop_reason.is_none() {
        if let AutoFarmSettleMode::Stop(reason) = mode {
            stop_reason = Some(reason);
        }
    }

    let (style_level_before, style_level_after) =
        combat_styles.add_xp(player.combat_style, total_style_xp);

    if kills_completed > 0 {
        let looted_ids: Vec<String> = items_looted.keys().cloned().collect();
        record_bestiary_victory(account, &target.target_key, now, &looted_ids, false);
        if kills_completed > 1 {
            if let Some(entry) = account.bestiary.get_mut(&target.target_key) {
                entry.kills = entry.kills.saturating_add(kills_completed - 1);
            }
        }
    }

    let session_still_active = if stop_reason.is_some() {
        *active = None;
        false
    } else {
        if let Some(sess) = active.as_mut() {
            if hit_offline_cap {
                sess.last_settled_at = now;
            } else if kills_completed > 0 {
                let consumed_secs =
                    (kills_completed as i64).saturating_mul(metrics.seconds_per_kill as i64);
                sess.last_settled_at = sess
                    .last_settled_at
                    .checked_add_signed(Duration::seconds(consumed_secs))
                    .unwrap_or(now);
            }
        }
        true
    };

    if died_in_risky_mode {
        account.event_log.push(
            EventLogKind::Death,
            format!(
                "Morte no Auto-Farm Arriscado contra {} após {} abates.",
                target.display_name, kills_completed
            ),
        );
    } else if kills_completed > 0 || stop_reason.is_some() {
        let stop_note = match &stop_reason {
            Some(reason) => format!(" · {reason}"),
            None => String::new(),
        };
        account.event_log.push(
            EventLogKind::Combat,
            format!(
                "Auto-Farm ({}) concluiu {} abate(s): +{} ◎, +{} XP{stop_note}.",
                target.display_name, kills_completed, orbs_gained, xp_gained
            ),
        );
    }

    Ok(AutoFarmSettlementReport {
        target_name: target.display_name.clone(),
        target_key: target.target_key.clone(),
        target_kind: target.target_kind,
        risky_mode: session_snapshot.risky_mode,
        elapsed_seconds,
        effective_elapsed_seconds,
        offline_cap_hours,
        hit_offline_cap,
        kills_completed,
        orbs_gained,
        xp_gained,
        style_xp_gained: total_style_xp,
        combat_style: player.combat_style,
        style_level_before,
        style_level_after,
        items_looted,
        relics_rolled,
        food_item_id: session_snapshot.food_item_id,
        food_consumed,
        ending_resistance: *current_resistance,
        ending_vitality: *current_vitality,
        stop_reason,
        session_still_active,
        died_in_risky_mode,
        metrics,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_player(max_res: i32, atk: i32) -> PlayerCombatSnapshot {
        PlayerCombatSnapshot {
            combat_style: CombatStyle::Melee,
            style_level: 10,
            attack_power: atk,
            defense: 12,
            damage_reduction_pct: 10,
            crit_chance_pct: 10,
            max_resistance: max_res,
            max_vitality: 50,
            max_ether: 40,
            ether_regen_per_turn: 4,
            active_blessings: vec![],
            anomaly_protections: vec![],
            has_lifesteal_pct: 0,
            turn_resistance_regen: 0,
        }
    }

    fn mock_target(key: &str, atk: i32, hp: i32) -> AutoFarmTargetSnapshot {
        AutoFarmTargetSnapshot {
            target_kind: AutoFarmTargetKind::Enemy,
            target_key: key.to_string(),
            enemy_id_for_slayer: Some(key.to_string()),
            display_name: "Rato Gigante".to_string(),
            combat_style: CombatStyle::Ranged,
            total_hp: hp,
            barrier: 0,
            attack_power: atk,
            defense: 4,
            anomaly: None,
            waves: 1,
            orbs_range: (10, 15),
            xp_range: (20, 30),
            drops: vec![AutoFarmDropSpec {
                item_id: "paper".to_string(),
                min_qty: 1,
                max_qty: 2,
                chance_pct: 50,
            }],
            relic_boss_key: None,
            relic_drop_chance_pct: 0,
        }
    }

    #[test]
    fn test_autofarm_requires_bestiary_unlock_and_refuses_lethal_start() {
        let mut acc = AccountState::new("u1".into());
        let now = Utc::now();
        let player = mock_player(100, 35);
        let weak_target = mock_target("giant_rat", 14, 80);

        // Locked without first manual kill
        let err = start_autofarm_session(
            &acc,
            player.clone(),
            weak_target.clone(),
            100,
            50,
            None,
            0,
            0,
            30,
            false,
            now,
        )
        .unwrap_err();
        assert!(matches!(err, AutoFarmError::TargetNotUnlocked(_)));

        record_bestiary_victory(&mut acc, "giant_rat", now, &[], true);

        // Lethal enemy fails in safe mode
        let lethal = mock_target("dragon", 180, 300);
        record_bestiary_victory(&mut acc, "dragon", now, &[], true);
        let err_lethal = start_autofarm_session(
            &acc,
            player,
            lethal,
            100,
            50,
            None,
            0,
            0,
            30,
            false,
            now,
        )
        .unwrap_err();
        assert!(matches!(err_lethal, AutoFarmError::LethalThreatOnStart { .. }));
    }

    #[test]
    fn test_autofarm_safe_mode_auto_eats_and_pauses_without_touching_vitality() {
        let mut acc = AccountState::new("u1".into());
        let t0 = Utc::now();
        record_bestiary_victory(&mut acc, "strong_rat", t0, &[], true);

        let player = mock_player(120, 22);
        // Hits ~25-30 damage over ~5 turns per kill, exhausting food after a while
        let target = mock_target("strong_rat", 40, 120);
        let (session, _metrics) = start_autofarm_session(
            &acc,
            player,
            target,
            120,
            50,
            Some("bread".into()),
            60,
            3,
            30,
            false,
            t0,
        )
        .unwrap();

        let mut active = Some(session);
        let mut styles = CharacterCombatStyles::default();
        let mut res = 120;
        let mut vit = 50;
        let mut food = 3;

        let report = settle_autofarm_session(
            &mut active,
            &mut styles,
            &mut acc,
            &mut res,
            &mut vit,
            &mut food,
            t0 + Duration::hours(1),
            AutoFarmSettleMode::Continue,
        )
        .unwrap();

        assert_eq!(report.stop_reason, Some(AutoFarmStopReason::OutOfFood));
        assert!(!report.died_in_risky_mode);
        assert!(res >= 1, "Safe mode must never drop resistance to 0");
        assert_eq!(vit, 50, "Safe mode must never touch vitality");
        assert_eq!(food, 0);
        assert_eq!(report.food_consumed, 3);
        assert!(active.is_none());
    }

    #[test]
    fn test_autofarm_risky_mode_grants_bonus_orbs_and_can_die() {
        let mut acc = AccountState::new("u2".into());
        let t0 = Utc::now();
        record_bestiary_victory(&mut acc, "giant_rat", t0, &[], true);

        // Safe run vs risky run comparison on orbs multiplier
        let p = mock_player(300, 45);
        let t = mock_target("giant_rat", 10, 60);

        let (s_safe, _) = start_autofarm_session(
            &acc,
            p.clone(),
            t.clone(),
            300,
            50,
            None,
            0,
            0,
            30,
            false,
            t0,
        )
        .unwrap();
        let (s_risky, _) = start_autofarm_session(
            &acc,
            p,
            t,
            300,
            50,
            None,
            0,
            0,
            30,
            true,
            t0,
        )
        .unwrap();

        let mut a1 = Some(s_safe);
        let mut st1 = CharacterCombatStyles::default();
        let mut acc1 = acc.clone();
        let (mut r1, mut v1, mut f1) = (300, 50, 0);
        let rep_safe = settle_autofarm_session(
            &mut a1,
            &mut st1,
            &mut acc1,
            &mut r1,
            &mut v1,
            &mut f1,
            t0 + Duration::hours(15), // also checks offline cap (> 12h)
            AutoFarmSettleMode::Continue,
        )
        .unwrap();
        assert!(rep_safe.hit_offline_cap);
        assert_eq!(rep_safe.offline_cap_hours, 12);

        let mut a2 = Some(s_risky);
        let mut st2 = CharacterCombatStyles::default();
        let mut acc2 = acc.clone();
        let (mut r2, mut v2, mut f2) = (300, 50, 0);
        let rep_risky = settle_autofarm_session(
            &mut a2,
            &mut st2,
            &mut acc2,
            &mut r2,
            &mut v2,
            &mut f2,
            t0 + Duration::hours(15),
            AutoFarmSettleMode::Continue,
        )
        .unwrap();
        assert!(rep_risky.orbs_gained > rep_safe.orbs_gained);

        // Lethal fight in risky mode actually kills when vitality reaches 0
        let lethal = mock_target("boss_test", 140, 200);
        record_bestiary_victory(&mut acc, "boss_test", t0, &[], true);
        let (s_lethal, _) = start_autofarm_session(
            &acc,
            mock_player(100, 35),
            lethal,
            100,
            40,
            None,
            0,
            0,
            30,
            true,
            t0,
        )
        .unwrap();
        let mut al = Some(s_lethal);
        let mut stl = CharacterCombatStyles::default();
        let (mut rl, mut vl, mut fl) = (100, 40, 0);
        let rep_dead = settle_autofarm_session(
            &mut al,
            &mut stl,
            &mut acc,
            &mut rl,
            &mut vl,
            &mut fl,
            t0 + Duration::minutes(10),
            AutoFarmSettleMode::Continue,
        )
        .unwrap();
        assert!(rep_dead.died_in_risky_mode);
        assert_eq!(vl, 0);
        assert_eq!(
            rep_dead.stop_reason,
            Some(AutoFarmStopReason::KilledInRiskyMode)
        );
    }
}
