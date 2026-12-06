use std::{collections::BTreeMap, fmt::Display};

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    account::AccountState,
    event_log::EventLogKind,
    mastery::{
        add_mastery_xp, compute_action_modifiers, effective_offline_cap_hours, MasteryGainReport,
    },
    professions::{get_action, CharacterProfessions, ProfessionKind},
    world::RegionId,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveIdleSession {
    pub profession: ProfessionKind,
    pub action_id: String,
    pub region: RegionId,
    pub started_at: DateTime<Utc>,
    pub last_settled_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdleError {
    UnknownAction(String),
    LevelTooLow {
        required: u32,
        current: u32,
        profession: ProfessionKind,
    },
    BiomeIncompatible {
        region: RegionId,
        action_name: String,
    },
    MissingIngredients {
        item_id: String,
        required: usize,
        available: usize,
    },
    NoActiveSession,
}

impl Display for IdleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownAction(id) => write!(f, "Ação de profissão desconhecida: '{id}'."),
            Self::LevelTooLow {
                required,
                current,
                profession,
            } => write!(
                f,
                "Nível insuficiente em {}: requer nível {required} (atual: {current}).",
                profession.display_name()
            ),
            Self::BiomeIncompatible {
                region,
                action_name,
            } => write!(
                f,
                "'{action_name}' não está disponível em {} ({}).",
                region.display_name(),
                region.biome().display_name()
            ),
            Self::MissingIngredients {
                item_id,
                required,
                available,
            } => write!(
                f,
                "Insumo insuficiente ('{item_id}'): requer {required}, você possui {available}."
            ),
            Self::NoActiveSession => write!(f, "Você não possui nenhuma atividade idle ativa."),
        }
    }
}

impl std::error::Error for IdleError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum IdleStopReason {
    ManualStop,
    SwitchedActivity,
    OutOfResources { missing_item_id: String },
    BiomeIncompatible { from: RegionId, to: RegionId },
}

impl Display for IdleStopReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ManualStop => write!(f, "Encerrado manualmente"),
            Self::SwitchedActivity => write!(f, "Atividade alterada"),
            Self::OutOfResources { missing_item_id } => {
                write!(f, "Falta de insumos ({missing_item_id})")
            }
            Self::BiomeIncompatible { from, to } => write!(
                f,
                "Viagem de {} para {} (bioma incompatível)",
                from.display_name(),
                to.display_name()
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdleSettleMode {
    Continue,
    Stop(IdleStopReason),
    RegionChanged { new_region: RegionId },
}

#[derive(Debug, Clone, PartialEq)]
pub struct IdleSettlementReport {
    pub profession: ProfessionKind,
    pub action_id: String,
    pub action_name: String,
    pub region: RegionId,
    pub elapsed_seconds: i64,
    pub effective_elapsed_seconds: i64,
    pub offline_cap_hours: u32,
    pub hit_offline_cap: bool,
    pub cycles_completed: u64,
    pub preserved_cycles: u64,
    pub doubled_cycles: u64,
    pub consumed_items: BTreeMap<String, usize>,
    pub produced_items: BTreeMap<String, usize>,
    pub xp_gained: u64,
    pub level_before: u32,
    pub level_after: u32,
    pub mastery_report: MasteryGainReport,
    pub stop_reason: Option<IdleStopReason>,
    pub session_still_active: bool,
}

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn from_seed(started_ms: i64, settled_ms: i64, action_id: &str) -> Self {
        let mut seed = (started_ms as u64).rotate_left(17)
            ^ (settled_ms as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ fnv1a_64(action_id.as_bytes());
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
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01B3);
    }
    hash
}

pub fn start_idle_session(
    professions: &CharacterProfessions,
    stock: &BTreeMap<String, usize>,
    action_id: &str,
    region: RegionId,
    now: DateTime<Utc>,
) -> Result<ActiveIdleSession, IdleError> {
    let action =
        get_action(action_id).ok_or_else(|| IdleError::UnknownAction(action_id.to_string()))?;

    let current_level = professions.level(action.profession);
    if current_level < action.required_level {
        return Err(IdleError::LevelTooLow {
            required: action.required_level,
            current: current_level,
            profession: action.profession,
        });
    }

    if !action.is_available_in_region(region) {
        return Err(IdleError::BiomeIncompatible {
            region,
            action_name: action.display_name.to_string(),
        });
    }

    for input in action.inputs {
        let available = stock.get(input.item_id).copied().unwrap_or(0);
        if available < input.quantity {
            return Err(IdleError::MissingIngredients {
                item_id: input.item_id.to_string(),
                required: input.quantity,
                available,
            });
        }
    }

    Ok(ActiveIdleSession {
        profession: action.profession,
        action_id: action.id.to_string(),
        region,
        started_at: now,
        last_settled_at: now,
    })
}

pub fn preview_idle_session(
    session: &ActiveIdleSession,
    professions: &CharacterProfessions,
    account: &AccountState,
    stock: &BTreeMap<String, usize>,
    now: DateTime<Utc>,
) -> Result<IdleSettlementReport, IdleError> {
    let mut active_clone = Some(session.clone());
    let mut profs_clone = professions.clone();
    let mut acc_clone = account.clone();
    let mut stock_clone = stock.clone();

    settle_idle_session(
        &mut active_clone,
        &mut profs_clone,
        &mut acc_clone,
        &mut stock_clone,
        now,
        IdleSettleMode::Continue,
    )
}

pub fn settle_idle_session(
    active_idle: &mut Option<ActiveIdleSession>,
    professions: &mut CharacterProfessions,
    account: &mut AccountState,
    stock: &mut BTreeMap<String, usize>,
    now: DateTime<Utc>,
    mode: IdleSettleMode,
) -> Result<IdleSettlementReport, IdleError> {
    let session_snapshot = active_idle.clone().ok_or(IdleError::NoActiveSession)?;
    let action = get_action(&session_snapshot.action_id)
        .ok_or_else(|| IdleError::UnknownAction(session_snapshot.action_id.clone()))?;

    let raw_elapsed_ms = (now - session_snapshot.last_settled_at)
        .num_milliseconds()
        .max(0) as u64;
    let elapsed_seconds = (raw_elapsed_ms / 1000) as i64;

    let offline_cap_hours = effective_offline_cap_hours(account);
    let cap_ms = (offline_cap_hours as u64)
        .saturating_mul(3_600)
        .saturating_mul(1_000);
    let hit_offline_cap = raw_elapsed_ms > cap_ms;
    let effective_ms = raw_elapsed_ms.min(cap_ms);
    let effective_elapsed_seconds = (effective_ms / 1000) as i64;

    let modifiers = compute_action_modifiers(account, action, session_snapshot.region);
    let max_time_cycles = effective_ms / modifiers.effective_interval_ms;

    let mut rng = SplitMix64::from_seed(
        session_snapshot.started_at.timestamp_millis(),
        session_snapshot.last_settled_at.timestamp_millis(),
        action.id,
    );

    let mut working_stock = stock.clone();
    let mut consumed_items: BTreeMap<String, usize> = BTreeMap::new();
    let mut produced_items: BTreeMap<String, usize> = BTreeMap::new();
    let mut cycles_completed: u64 = 0;
    let mut preserved_cycles: u64 = 0;
    let mut doubled_cycles: u64 = 0;
    let mut out_of_resources_item: Option<String> = None;

    for _ in 0..max_time_cycles {
        if let Some(missing) = action
            .inputs
            .iter()
            .find(|inp| working_stock.get(inp.item_id).copied().unwrap_or(0) < inp.quantity)
        {
            out_of_resources_item = Some(missing.item_id.to_string());
            break;
        }

        if !action.inputs.is_empty() {
            let preserved = modifiers.preservation_chance > 0.0
                && rng.next_f64() < modifiers.preservation_chance;
            if preserved {
                preserved_cycles += 1;
            } else {
                for inp in action.inputs {
                    if let Some(avail) = working_stock.get_mut(inp.item_id) {
                        *avail = avail.saturating_sub(inp.quantity);
                    }
                    *consumed_items.entry(inp.item_id.to_string()).or_insert(0) += inp.quantity;
                }
            }
        }

        let doubled = modifiers.double_chance > 0.0 && rng.next_f64() < modifiers.double_chance;
        if doubled {
            doubled_cycles += 1;
        }

        let produced_qty = action.output_quantity * if doubled { 2 } else { 1 };
        *produced_items
            .entry(action.output_item_id.to_string())
            .or_insert(0) += produced_qty;

        if let Some(sec) = action.secondary_drop {
            if rng.next_f64() < sec.chance {
                *produced_items.entry(sec.item_id.to_string()).or_insert(0) += 1;
            }
        }

        cycles_completed += 1;
    }

    for (item_id, qty) in produced_items.iter() {
        *working_stock.entry(item_id.clone()).or_insert(0) += *qty;
    }
    *stock = working_stock;

    let xp_gained = if cycles_completed == 0 {
        0
    } else {
        ((cycles_completed as f64 * action.base_xp as f64) * modifiers.xp_multiplier)
            .floor()
            .max(cycles_completed as f64) as u64
    };
    let (level_before, level_after) = professions.add_xp(action.profession, xp_gained);

    let mastery_xp_gain = if cycles_completed == 0 {
        0
    } else {
        ((cycles_completed as f64 * action.base_mastery_xp as f64)
            * modifiers.mastery_xp_multiplier)
            .floor()
            .max(cycles_completed as f64) as u64
    };
    let mastery_report = add_mastery_xp(account, action.profession, action.id, mastery_xp_gain);

    // Advance session timestamp & handle stop/region change
    let mut stop_reason: Option<IdleStopReason> = None;
    let mut session_still_active = true;

    if let Some(session) = active_idle.as_mut() {
        if hit_offline_cap {
            session.last_settled_at = now;
        } else if cycles_completed > 0 {
            let interval = i64::try_from(modifiers.effective_interval_ms).unwrap_or(i64::MAX);
            let cycles_i64 = i64::try_from(cycles_completed).unwrap_or(i64::MAX);
            let adv_ms = cycles_i64.saturating_mul(interval);
            session.last_settled_at = session.last_settled_at + Duration::milliseconds(adv_ms);
        }
    }

    if let Some(missing_item_id) = out_of_resources_item {
        stop_reason = Some(IdleStopReason::OutOfResources { missing_item_id });
        session_still_active = false;
        *active_idle = None;
    } else {
        match mode {
            IdleSettleMode::Continue => {}
            IdleSettleMode::Stop(reason) => {
                stop_reason = Some(reason);
                session_still_active = false;
                *active_idle = None;
            }
            IdleSettleMode::RegionChanged { new_region } => {
                if !action.is_available_in_region(new_region) {
                    stop_reason = Some(IdleStopReason::BiomeIncompatible {
                        from: session_snapshot.region,
                        to: new_region,
                    });
                    session_still_active = false;
                    *active_idle = None;
                } else if let Some(session) = active_idle.as_mut() {
                    if cycles_completed == 0 && now > session.last_settled_at {
                        session.last_settled_at = now;
                    }
                    session.region = new_region;
                }
            }
        }
    }

    if cycles_completed > 0 || stop_reason.is_some() {
        let primary_out = produced_items
            .get(action.output_item_id)
            .copied()
            .unwrap_or(0);
        let mut summary = format!(
            "Idle [{} — {} em {}]: {} ciclo(s), +{}x {}, +{} XP",
            action.profession.display_name(),
            action.display_name,
            session_snapshot.region.display_name(),
            cycles_completed,
            primary_out,
            action.output_item_id,
            xp_gained,
        );
        if hit_offline_cap {
            summary.push_str(&format!(" (teto offline {offline_cap_hours}h)"));
        }
        if let Some(reason) = &stop_reason {
            summary.push_str(&format!(" — Encerrado: {reason}"));
        }
        account.event_log.push(EventLogKind::Idle, summary);
        account.updated_at = Utc::now();
    }

    Ok(IdleSettlementReport {
        profession: action.profession,
        action_id: action.id.to_string(),
        action_name: action.display_name.to_string(),
        region: session_snapshot.region,
        elapsed_seconds,
        effective_elapsed_seconds,
        offline_cap_hours,
        hit_offline_cap,
        cycles_completed,
        preserved_cycles,
        doubled_cycles,
        consumed_items,
        produced_items,
        xp_gained,
        level_before,
        level_after,
        mastery_report,
        stop_reason,
        session_still_active,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mastery::{mastery_xp_for_level, MasteryCheckpoint};

    #[test]
    fn test_idle_respects_default_12h_offline_cap() {
        let t0 = Utc::now();
        let t_20h = t0 + Duration::hours(20);
        let mut profs = CharacterProfessions::default();
        let mut acc = AccountState::new("u1".into());
        let mut stock = BTreeMap::new();

        let mut active = Some(
            start_idle_session(&profs, &stock, "mine_copper", RegionId::Greenagis, t0).unwrap(),
        );
        let report = settle_idle_session(
            &mut active,
            &mut profs,
            &mut acc,
            &mut stock,
            t_20h,
            IdleSettleMode::Continue,
        )
        .unwrap();

        assert_eq!(report.offline_cap_hours, 12);
        assert!(report.hit_offline_cap);
        assert_eq!(report.effective_elapsed_seconds, 12 * 3600);
        // base_interval = 4000ms => 12 * 3600 / 4 = 10_800 cycles
        assert_eq!(report.cycles_completed, 10_800);
        assert!(report.session_still_active);
        assert_eq!(active.as_ref().unwrap().last_settled_at, t_20h);
    }

    #[test]
    fn test_idle_expanded_offline_cap_up_to_24h() {
        let t0 = Utc::now();
        let t_24h = t0 + Duration::hours(24);
        let mut profs = CharacterProfessions::default();
        let mut acc = AccountState::new("u1".into());
        let mut stock = BTreeMap::new();

        // Expand cap to 24h using Astrology + Lineage
        let max_node = mastery_xp_for_level(99);
        for id in [
            "constellation_vela",
            "constellation_fenix",
            "constellation_eclipse",
        ] {
            add_mastery_xp(&mut acc, ProfessionKind::Astrology, id, max_node);
        }
        acc.lineage_bonuses.extra_offline_hours = 4;

        let mut active = Some(
            start_idle_session(&profs, &stock, "mine_copper", RegionId::Greenagis, t0).unwrap(),
        );
        let report = settle_idle_session(
            &mut active,
            &mut profs,
            &mut acc,
            &mut stock,
            t_24h,
            IdleSettleMode::Continue,
        )
        .unwrap();

        assert_eq!(report.offline_cap_hours, 24);
        assert!(!report.hit_offline_cap);
        assert_eq!(report.effective_elapsed_seconds, 24 * 3600);
        assert!(report.cycles_completed > 10_800);
    }

    #[test]
    fn test_idle_production_pauses_on_out_of_resources_and_tracks_preservation() {
        let t0 = Utc::now();
        let t_1h = t0 + Duration::hours(1);
        let mut profs = CharacterProfessions::default();
        let mut acc = AccountState::new("u1".into());
        let max_smith = crate::mastery::max_pool_xp(ProfessionKind::Smithing);
        acc.mastery.insert(
            ProfessionKind::Smithing.key().to_string(),
            crate::account::MasteryProgress {
                pool_xp: (max_smith * 60) / 100, // unlocks 50% preservation (+10%)
                node_xp: BTreeMap::new(),
            },
        );
        assert!(crate::mastery::has_checkpoint(
            &acc,
            ProfessionKind::Smithing,
            MasteryCheckpoint::Pct50
        ));

        let mut stock = BTreeMap::new();
        stock.insert("copper_ore".to_string(), 40);

        let mut active = Some(
            start_idle_session(&profs, &stock, "smith_copper_bar", RegionId::SwordTown, t0)
                .unwrap(),
        );
        let report = settle_idle_session(
            &mut active,
            &mut profs,
            &mut acc,
            &mut stock,
            t_1h,
            IdleSettleMode::Continue,
        )
        .unwrap();

        assert_eq!(
            report.stop_reason,
            Some(IdleStopReason::OutOfResources {
                missing_item_id: "copper_ore".to_string()
            })
        );
        assert!(!report.session_still_active);
        assert!(active.is_none());
        // With 40 ore (2 per cycle), base = 20 cycles; with preservation (city 8% + pool 10% = 18%), cycles >= 20
        assert!(report.cycles_completed >= 20);
        assert_eq!(
            report
                .consumed_items
                .get("copper_ore")
                .copied()
                .unwrap_or(0)
                + stock.get("copper_ore").copied().unwrap_or(0),
            40
        );
        assert!(
            report
                .produced_items
                .get("copper_bar")
                .copied()
                .unwrap_or(0)
                >= 20
        );
    }

    #[test]
    fn test_preview_and_settle_are_identical_and_deterministic() {
        let t0 = Utc::now();
        let t_2h = t0 + Duration::hours(2);
        let mut profs = CharacterProfessions::default();
        let mut acc = AccountState::new("u1".into());
        let mut stock = BTreeMap::new();
        stock.insert("wheat".to_string(), 90);

        let mut active =
            Some(start_idle_session(&profs, &stock, "cook_bread", RegionId::Metrolis, t0).unwrap());

        let preview =
            preview_idle_session(active.as_ref().unwrap(), &profs, &acc, &stock, t_2h).unwrap();
        let settled = settle_idle_session(
            &mut active,
            &mut profs,
            &mut acc,
            &mut stock,
            t_2h,
            IdleSettleMode::Continue,
        )
        .unwrap();

        assert_eq!(preview.cycles_completed, settled.cycles_completed);
        assert_eq!(preview.preserved_cycles, settled.preserved_cycles);
        assert_eq!(preview.doubled_cycles, settled.doubled_cycles);
        assert_eq!(preview.consumed_items, settled.consumed_items);
        assert_eq!(preview.produced_items, settled.produced_items);
        assert_eq!(preview.xp_gained, settled.xp_gained);
        assert_eq!(preview.stop_reason, settled.stop_reason);
    }

    #[test]
    fn test_travel_to_incompatible_biome_auto_claims_and_stops() {
        let t0 = Utc::now();
        let t_30m = t0 + Duration::minutes(30);
        let mut profs = CharacterProfessions::default();
        let mut acc = AccountState::new("u1".into());
        let mut stock = BTreeMap::new();

        // herb_wheat only in Plains
        let mut active = Some(
            start_idle_session(&profs, &stock, "herb_wheat", RegionId::Greenagis, t0).unwrap(),
        );

        let report = settle_idle_session(
            &mut active,
            &mut profs,
            &mut acc,
            &mut stock,
            t_30m,
            IdleSettleMode::RegionChanged {
                new_region: RegionId::Tenypt,
            },
        )
        .unwrap();

        assert!(report.cycles_completed > 0);
        assert_eq!(
            report.stop_reason,
            Some(IdleStopReason::BiomeIncompatible {
                from: RegionId::Greenagis,
                to: RegionId::Tenypt
            })
        );
        assert!(!report.session_still_active);
        assert!(active.is_none());
        assert!(stock.get("wheat").copied().unwrap_or(0) > 0);
    }

    #[test]
    fn test_travel_to_city_updates_future_bonuses_without_retroactivity() {
        let t0 = Utc::now();
        let t_100s = t0 + Duration::seconds(100);
        let mut profs = CharacterProfessions::default();
        let mut acc = AccountState::new("u1".into());
        let mut stock = BTreeMap::new();
        stock.insert("wheat".to_string(), 1000);

        // Start in Greenagis (no city bonus => 3500ms interval -> 28 cycles in 100s)
        let mut active = Some(
            start_idle_session(&profs, &stock, "cook_bread", RegionId::Greenagis, t0).unwrap(),
        );

        let report = settle_idle_session(
            &mut active,
            &mut profs,
            &mut acc,
            &mut stock,
            t_100s,
            IdleSettleMode::RegionChanged {
                new_region: RegionId::SwordTown,
            },
        )
        .unwrap();

        assert_eq!(report.cycles_completed, 28);
        assert!(report.session_still_active);
        let session = active.as_ref().unwrap();
        assert_eq!(session.region, RegionId::SwordTown);

        // Next 100s in SwordTown uses 15% city speed bonus (without modifying the earlier 28 cycles)
        let greenagis_mods = compute_action_modifiers(
            &acc,
            crate::get_action("cook_bread").unwrap(),
            RegionId::Greenagis,
        );
        let sword_mods = compute_action_modifiers(
            &acc,
            crate::get_action("cook_bread").unwrap(),
            RegionId::SwordTown,
        );
        assert!(sword_mods.effective_interval_ms < greenagis_mods.effective_interval_ms);

        let next_preview = preview_idle_session(
            session,
            &profs,
            &acc,
            &stock,
            session.last_settled_at + Duration::seconds(100),
        )
        .unwrap();
        assert_eq!(
            next_preview.cycles_completed,
            100_000 / sword_mods.effective_interval_ms
        );
        assert!(next_preview.cycles_completed > 100_000 / greenagis_mods.effective_interval_ms);
    }

    #[test]
    fn test_clock_skew_returns_zero_cycles_safely() {
        let t0 = Utc::now();
        let t_past = t0 - Duration::minutes(15);
        let mut profs = CharacterProfessions::default();
        let mut acc = AccountState::new("u1".into());
        let mut stock = BTreeMap::new();

        let mut active = Some(
            start_idle_session(&profs, &stock, "mine_copper", RegionId::Greenagis, t0).unwrap(),
        );
        let report = settle_idle_session(
            &mut active,
            &mut profs,
            &mut acc,
            &mut stock,
            t_past,
            IdleSettleMode::Continue,
        )
        .unwrap();

        assert_eq!(report.cycles_completed, 0);
        assert_eq!(report.elapsed_seconds, 0);
        assert!(report.session_still_active);
        assert_eq!(active.as_ref().unwrap().last_settled_at, t0);
    }

    #[test]
    fn test_start_idle_session_validates_errors() {
        let profs = CharacterProfessions::default();
        let stock = BTreeMap::new();
        let now = Utc::now();

        assert!(matches!(
            start_idle_session(&profs, &stock, "invalid_action", RegionId::Greenagis, now),
            Err(IdleError::UnknownAction(_))
        ));
        assert!(matches!(
            start_idle_session(&profs, &stock, "mine_diamond", RegionId::Wornpeaks, now),
            Err(IdleError::LevelTooLow { required: 75, .. })
        ));
        assert!(matches!(
            start_idle_session(&profs, &stock, "mine_copper", RegionId::Metrolis, now),
            Err(IdleError::BiomeIncompatible { .. })
        ));
        assert!(matches!(
            start_idle_session(&profs, &stock, "cook_bread", RegionId::Greenagis, now),
            Err(IdleError::MissingIngredients { .. })
        ));
    }

    #[test]
    fn test_endgame_citadel_and_rift_gathering_nodes() {
        let mut profs = CharacterProfessions::default();
        profs.add_xp(ProfessionKind::Mining, crate::professions::xp_for_level(90));
        profs.add_xp(
            ProfessionKind::Hunting,
            crate::professions::xp_for_level(90),
        );
        let stock = BTreeMap::new();
        let now = Utc::now();

        assert!(start_idle_session(
            &profs,
            &stock,
            "mine_citadel_relics",
            RegionId::AmeliaCitadel,
            now
        )
        .is_ok());
        assert!(matches!(
            start_idle_session(
                &profs,
                &stock,
                "mine_citadel_relics",
                RegionId::AbnegationVeil,
                now
            ),
            Err(IdleError::BiomeIncompatible { .. })
        ));
        assert!(start_idle_session(
            &profs,
            &stock,
            "mine_rift_essence",
            RegionId::PrimordialRift,
            now
        )
        .is_ok());
        assert!(start_idle_session(
            &profs,
            &stock,
            "hunt_veil_prowler",
            RegionId::AbnegationVeil,
            now
        )
        .is_ok());
    }
}
