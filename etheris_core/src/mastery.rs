use std::fmt::Display;

use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::{
    account::{AccountState, MasteryProgress},
    event_log::EventLogKind,
    professions::{
        actions_for_profession, get_action, level_for_xp, xp_for_level, ProfessionAction,
        ProfessionCategory, ProfessionKind,
    },
    world::RegionId,
};

pub const MAX_MASTERY_LEVEL: u32 = 99;
pub const MAX_POOL_XP_PER_ACTION: u64 = 250_000;
pub const BASE_OFFLINE_HOURS: u32 = 12;
pub const MAX_OFFLINE_HOURS: u32 = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum MasteryCheckpoint {
    Pct10,
    Pct25,
    Pct50,
    Pct95,
}

impl MasteryCheckpoint {
    pub const ALL: [MasteryCheckpoint; 4] = [Self::Pct10, Self::Pct25, Self::Pct50, Self::Pct95];

    pub const fn percent(self) -> u8 {
        match self {
            Self::Pct10 => 10,
            Self::Pct25 => 25,
            Self::Pct50 => 50,
            Self::Pct95 => 95,
        }
    }

    pub const fn ratio(self) -> f64 {
        match self {
            Self::Pct10 => 0.10,
            Self::Pct25 => 0.25,
            Self::Pct50 => 0.50,
            Self::Pct95 => 0.95,
        }
    }

    pub const fn description(self, profession: ProfessionKind) -> &'static str {
        match self {
            Self::Pct10 => "+5% de XP na profissão",
            Self::Pct25 => "+5% de velocidade nas ações da profissão",
            Self::Pct50 => match profession.category() {
                ProfessionCategory::Production => "+10% de chance de preservar insumos na produção",
                ProfessionCategory::Gathering | ProfessionCategory::Support => {
                    "+10% de chance de drop dobrado"
                }
            },
            Self::Pct95 => match profession {
                ProfessionKind::Mining => "Sinergia: +10% preservação de insumos em Ferraria",
                ProfessionKind::Woodcutting => {
                    "Sinergia: +10% preservação de insumos em Alquimia & Artesanato"
                }
                ProfessionKind::Fishing => "Sinergia: +15% chance de item dobrado em Culinária",
                ProfessionKind::Herbalism => {
                    "Sinergia: +10% preservação de insumos em Alquimia & Artesanato"
                }
                ProfessionKind::Hunting => {
                    "Sinergia: +10% velocidade em Culinária e Alquimia & Artesanato"
                }
                ProfessionKind::Smithing => {
                    "Sinergia: +10% velocidade em Mineração e Corte de Madeira"
                }
                ProfessionKind::Cooking => "Sinergia: +10% velocidade em Pesca e Rastreio & Caça",
                ProfessionKind::AlchemyCrafting => {
                    "Sinergia: +15% XP de Maestria em Herborismo e Astrologia"
                }
                ProfessionKind::Astrology => {
                    "Sinergia: +2h no teto offline e +5% velocidade global em todas as profissões"
                }
            },
        }
    }
}

impl Display for MasteryCheckpoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}%", self.percent())
    }
}

pub fn mastery_xp_for_level(level: u32) -> u64 {
    xp_for_level(level) / 2
}

pub fn mastery_level_for_xp(xp: u64) -> u32 {
    level_for_xp(xp.saturating_mul(2))
}

pub fn max_pool_xp(profession: ProfessionKind) -> u64 {
    let action_count = actions_for_profession(profession).len().max(1) as u64;
    action_count.saturating_mul(MAX_POOL_XP_PER_ACTION)
}

pub fn pool_xp(account: &AccountState, profession: ProfessionKind) -> u64 {
    account
        .mastery
        .get(profession.key())
        .map(|m| m.pool_xp)
        .unwrap_or(0)
        .min(max_pool_xp(profession))
}

pub fn pool_percent(account: &AccountState, profession: ProfessionKind) -> f64 {
    let max = max_pool_xp(profession);
    if max == 0 {
        return 0.0;
    }
    ((pool_xp(account, profession) as f64 / max as f64) * 100.0).clamp(0.0, 100.0)
}

pub fn unlocked_checkpoints(
    account: &AccountState,
    profession: ProfessionKind,
) -> Vec<MasteryCheckpoint> {
    let pct = pool_percent(account, profession);
    MasteryCheckpoint::ALL
        .iter()
        .copied()
        .filter(|cp| pct + 1e-9 >= cp.percent() as f64)
        .collect()
}

pub fn has_checkpoint(
    account: &AccountState,
    profession: ProfessionKind,
    checkpoint: MasteryCheckpoint,
) -> bool {
    pool_percent(account, profession) + 1e-9 >= checkpoint.percent() as f64
}

pub fn node_mastery_xp(account: &AccountState, profession: ProfessionKind, action_id: &str) -> u64 {
    account
        .mastery
        .get(profession.key())
        .and_then(|m| m.node_xp.get(action_id).copied())
        .unwrap_or(0)
}

pub fn node_mastery_level(
    account: &AccountState,
    profession: ProfessionKind,
    action_id: &str,
) -> u32 {
    mastery_level_for_xp(node_mastery_xp(account, profession, action_id))
}

#[derive(Debug, Clone, PartialEq)]
pub struct MasteryGainReport {
    pub profession: ProfessionKind,
    pub action_id: String,
    pub node_xp_gained: u64,
    pub pool_xp_gained: u64,
    pub node_level_before: u32,
    pub node_level_after: u32,
    pub pool_percent_before: f64,
    pub pool_percent_after: f64,
    pub newly_unlocked_checkpoints: Vec<MasteryCheckpoint>,
}

pub fn add_mastery_xp(
    account: &mut AccountState,
    profession: ProfessionKind,
    action_id: &str,
    node_xp_gain: u64,
) -> MasteryGainReport {
    let pool_pct_before = pool_percent(account, profession);
    let node_level_before = node_mastery_level(account, profession, action_id);
    let max_pool = max_pool_xp(profession);

    let pool_gain = if node_xp_gain == 0 {
        0
    } else {
        (node_xp_gain / 4).max(1)
    };

    let progress = account
        .mastery
        .entry(profession.key().to_string())
        .or_insert_with(MasteryProgress::default);

    let current_node_xp = progress.node_xp.get(action_id).copied().unwrap_or(0);
    let new_node_xp = current_node_xp.saturating_add(node_xp_gain);
    progress.node_xp.insert(action_id.to_string(), new_node_xp);

    let old_pool = progress.pool_xp.min(max_pool);
    let new_pool = old_pool.saturating_add(pool_gain).min(max_pool);
    let actual_pool_gained = new_pool.saturating_sub(old_pool);
    progress.pool_xp = new_pool;

    let node_level_after = mastery_level_for_xp(new_node_xp);
    let pool_pct_after = pool_percent(account, profession);

    let mut newly_unlocked = Vec::new();
    for cp in MasteryCheckpoint::ALL {
        let threshold = cp.percent() as f64;
        if pool_pct_before + 1e-9 < threshold && pool_pct_after + 1e-9 >= threshold {
            newly_unlocked.push(cp);
            account.event_log.push(
                EventLogKind::Idle,
                format!(
                    "Marco de {} no Pool de Maestria de {} desbloqueado: {}.",
                    cp,
                    profession.display_name(),
                    cp.description(profession)
                ),
            );
        }
    }

    if node_xp_gain > 0 || actual_pool_gained > 0 {
        account.updated_at = Utc::now();
    }

    MasteryGainReport {
        profession,
        action_id: action_id.to_string(),
        node_xp_gained: node_xp_gain,
        pool_xp_gained: actual_pool_gained,
        node_level_before,
        node_level_after,
        pool_percent_before: pool_pct_before,
        pool_percent_after: pool_pct_after,
        newly_unlocked_checkpoints: newly_unlocked,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MasteryError {
    ActionMismatch,
    ZeroAmount,
    InsufficientPoolXp { available: u64, requested: u64 },
    NodeAlreadyMaxed,
}

impl Display for MasteryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ActionMismatch => write!(f, "Ação não encontrada ou não pertence à profissão."),
            Self::ZeroAmount => write!(f, "A quantidade de XP a investir deve ser maior que zero."),
            Self::InsufficientPoolXp {
                available,
                requested,
            } => write!(
                f,
                "Pool de Maestria insuficiente (disponível: {available} XP, solicitado: {requested} XP)."
            ),
            Self::NodeAlreadyMaxed => {
                write!(f, "A maestria desse nó já atingiu o nível máximo (99).")
            }
        }
    }
}

impl std::error::Error for MasteryError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MasterySpendReport {
    pub profession: ProfessionKind,
    pub action_id: String,
    pub pool_xp_spent: u64,
    pub node_level_before: u32,
    pub node_level_after: u32,
    pub lost_checkpoints: Vec<MasteryCheckpoint>,
}

pub fn spend_mastery_pool(
    account: &mut AccountState,
    profession: ProfessionKind,
    action_id: &str,
    amount: u64,
) -> Result<MasterySpendReport, MasteryError> {
    let Some(action) = get_action(action_id) else {
        return Err(MasteryError::ActionMismatch);
    };
    if action.profession != profession {
        return Err(MasteryError::ActionMismatch);
    }
    if amount == 0 {
        return Err(MasteryError::ZeroAmount);
    }

    let available = pool_xp(account, profession);
    if available < amount {
        return Err(MasteryError::InsufficientPoolXp {
            available,
            requested: amount,
        });
    }

    let max_node_xp = mastery_xp_for_level(MAX_MASTERY_LEVEL);
    let current_node_xp = node_mastery_xp(account, profession, action_id);
    if current_node_xp >= max_node_xp {
        return Err(MasteryError::NodeAlreadyMaxed);
    }

    let xp_needed_for_cap = max_node_xp - current_node_xp;
    let actual_spend = amount.min(xp_needed_for_cap);

    let before_checkpoints = unlocked_checkpoints(account, profession);
    let node_level_before = mastery_level_for_xp(current_node_xp);

    let progress = account
        .mastery
        .entry(profession.key().to_string())
        .or_insert_with(MasteryProgress::default);
    progress.pool_xp = progress.pool_xp.saturating_sub(actual_spend);
    let new_node_xp = current_node_xp.saturating_add(actual_spend);
    progress.node_xp.insert(action_id.to_string(), new_node_xp);

    let node_level_after = mastery_level_for_xp(new_node_xp);
    let after_checkpoints = unlocked_checkpoints(account, profession);
    let lost_checkpoints: Vec<MasteryCheckpoint> = before_checkpoints
        .into_iter()
        .filter(|cp| !after_checkpoints.contains(cp))
        .collect();

    account.event_log.push(
        EventLogKind::Idle,
        format!(
            "Investiu {actual_spend} XP do Pool de {} em '{}' (Maestria Nv {} -> Nv {}).",
            profession.display_name(),
            action.display_name,
            node_level_before,
            node_level_after
        ),
    );
    account.updated_at = Utc::now();

    Ok(MasterySpendReport {
        profession,
        action_id: action_id.to_string(),
        pool_xp_spent: actual_spend,
        node_level_before,
        node_level_after,
        lost_checkpoints,
    })
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AstrologyBonuses {
    pub extra_offline_hours: u32,
    pub gathering_speed_bonus: f64,
    pub production_preservation_bonus: f64,
    pub production_speed_bonus: f64,
    pub nature_double_chance: f64,
    pub global_xp_bonus: f64,
    pub global_speed_bonus: f64,
    pub global_mastery_xp_bonus: f64,
}

pub fn compute_astrology_bonuses(account: &AccountState) -> AstrologyBonuses {
    let vela_lv = node_mastery_level(account, ProfessionKind::Astrology, "constellation_vela");
    let forja_lv = node_mastery_level(account, ProfessionKind::Astrology, "constellation_forja");
    let mare_lv = node_mastery_level(account, ProfessionKind::Astrology, "constellation_mare");
    let fenix_lv = node_mastery_level(account, ProfessionKind::Astrology, "constellation_fenix");
    let eclipse_lv =
        node_mastery_level(account, ProfessionKind::Astrology, "constellation_eclipse");

    let vela_hours = if vela_lv >= 75 {
        4
    } else if vela_lv >= 40 {
        2
    } else if vela_lv >= 10 {
        1
    } else {
        0
    };
    let fenix_hours = if fenix_lv >= 50 { 2 } else { 0 };
    let eclipse_hours = if eclipse_lv >= 50 { 2 } else { 0 };

    AstrologyBonuses {
        extra_offline_hours: vela_hours + fenix_hours + eclipse_hours,
        gathering_speed_bonus: (vela_lv / 10) as f64 * 0.01,
        production_preservation_bonus: (forja_lv / 10) as f64 * 0.01,
        production_speed_bonus: (forja_lv / 15) as f64 * 0.01,
        nature_double_chance: (mare_lv / 10) as f64 * 0.01,
        global_xp_bonus: (fenix_lv / 10) as f64 * 0.02,
        global_speed_bonus: (eclipse_lv / 10) as f64 * 0.01,
        global_mastery_xp_bonus: (eclipse_lv / 10) as f64 * 0.01,
    }
}

pub fn effective_offline_cap_hours(account: &AccountState) -> u32 {
    let astro = compute_astrology_bonuses(account);
    let astro_pool_hours =
        if has_checkpoint(account, ProfessionKind::Astrology, MasteryCheckpoint::Pct95) {
            2
        } else {
            0
        };

    BASE_OFFLINE_HOURS
        .saturating_add(account.lineage_bonuses.extra_offline_hours)
        .saturating_add(astro.extra_offline_hours)
        .saturating_add(astro_pool_hours)
        .min(MAX_OFFLINE_HOURS)
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActionModifiers {
    pub effective_interval_ms: u64,
    pub xp_multiplier: f64,
    pub mastery_xp_multiplier: f64,
    pub preservation_chance: f64,
    pub double_chance: f64,
    pub speed_reduction: f64,
}

pub fn compute_action_modifiers(
    account: &AccountState,
    action: &ProfessionAction,
    region: RegionId,
) -> ActionModifiers {
    let prof = action.profession;
    let node_lv = node_mastery_level(account, prof, action.id);
    let astro = compute_astrology_bonuses(account);

    let mut speed_reduction = (node_lv / 10) as f64 * 0.015;
    if node_lv >= MAX_MASTERY_LEVEL {
        speed_reduction += 0.015;
    }

    let mut xp_multiplier =
        1.0 + account.lineage_bonuses.xp_multiplier_bonus + astro.global_xp_bonus;
    let mut mastery_xp_multiplier =
        1.0 + astro.global_mastery_xp_bonus + (node_lv / 10) as f64 * 0.02;

    let mut preservation_chance = if action.inputs.is_empty() {
        0.0
    } else {
        let mut p = (node_lv / 10) as f64 * 0.02;
        if node_lv >= MAX_MASTERY_LEVEL {
            p += 0.05;
        }
        p
    };

    let mut double_chance = (node_lv / 5) as f64 * 0.01;
    if node_lv >= MAX_MASTERY_LEVEL {
        double_chance += 0.05;
    }

    // Own profession pool checkpoints
    if has_checkpoint(account, prof, MasteryCheckpoint::Pct10) {
        xp_multiplier += 0.05;
    }
    if has_checkpoint(account, prof, MasteryCheckpoint::Pct25) {
        speed_reduction += 0.05;
    }
    if has_checkpoint(account, prof, MasteryCheckpoint::Pct50) {
        match prof.category() {
            ProfessionCategory::Production => preservation_chance += 0.10,
            ProfessionCategory::Gathering | ProfessionCategory::Support => double_chance += 0.10,
        }
    }

    // Cross-skill 95% synergies
    if has_checkpoint(account, ProfessionKind::Mining, MasteryCheckpoint::Pct95)
        && prof == ProfessionKind::Smithing
    {
        preservation_chance += 0.10;
    }
    if has_checkpoint(
        account,
        ProfessionKind::Woodcutting,
        MasteryCheckpoint::Pct95,
    ) && prof == ProfessionKind::AlchemyCrafting
    {
        preservation_chance += 0.10;
    }
    if has_checkpoint(account, ProfessionKind::Fishing, MasteryCheckpoint::Pct95)
        && prof == ProfessionKind::Cooking
    {
        double_chance += 0.15;
    }
    if has_checkpoint(account, ProfessionKind::Herbalism, MasteryCheckpoint::Pct95)
        && prof == ProfessionKind::AlchemyCrafting
    {
        preservation_chance += 0.10;
    }
    if has_checkpoint(account, ProfessionKind::Hunting, MasteryCheckpoint::Pct95)
        && matches!(
            prof,
            ProfessionKind::Cooking | ProfessionKind::AlchemyCrafting
        )
    {
        speed_reduction += 0.10;
    }
    if has_checkpoint(account, ProfessionKind::Smithing, MasteryCheckpoint::Pct95)
        && matches!(prof, ProfessionKind::Mining | ProfessionKind::Woodcutting)
    {
        speed_reduction += 0.10;
    }
    if has_checkpoint(account, ProfessionKind::Cooking, MasteryCheckpoint::Pct95)
        && matches!(prof, ProfessionKind::Fishing | ProfessionKind::Hunting)
    {
        speed_reduction += 0.10;
    }
    if has_checkpoint(
        account,
        ProfessionKind::AlchemyCrafting,
        MasteryCheckpoint::Pct95,
    ) && matches!(prof, ProfessionKind::Herbalism | ProfessionKind::Astrology)
    {
        mastery_xp_multiplier += 0.15;
    }
    if has_checkpoint(account, ProfessionKind::Astrology, MasteryCheckpoint::Pct95) {
        speed_reduction += 0.05;
    }

    // Astrology constellation passive bonuses
    speed_reduction += astro.global_speed_bonus;
    match prof.category() {
        ProfessionCategory::Gathering => {
            speed_reduction += astro.gathering_speed_bonus;
        }
        ProfessionCategory::Production => {
            speed_reduction += astro.production_speed_bonus;
            preservation_chance += astro.production_preservation_bonus;
        }
        ProfessionCategory::Support => {}
    }
    if matches!(
        prof,
        ProfessionKind::Fishing | ProfessionKind::Herbalism | ProfessionKind::Woodcutting
    ) {
        double_chance += astro.nature_double_chance;
    }

    // Region bonuses
    if prof.category() == ProfessionCategory::Production {
        speed_reduction += region.city_production_speed_bonus();
        preservation_chance += region.city_production_preservation_bonus();
    }
    if prof == ProfessionKind::Astrology {
        speed_reduction += region.astrology_speed_bonus();
    }

    // Clamps
    let clamped_speed = speed_reduction.clamp(0.0, 0.60);
    let raw_interval = (action.base_interval_ms as f64 * (1.0 - clamped_speed)).round() as u64;
    let effective_interval_ms = raw_interval.max(1500);

    let final_preservation = if action.inputs.is_empty() {
        0.0
    } else {
        preservation_chance.clamp(0.0, 0.80)
    };
    let final_double = double_chance.clamp(0.0, 0.80);

    ActionModifiers {
        effective_interval_ms,
        xp_multiplier: xp_multiplier.max(1.0),
        mastery_xp_multiplier: mastery_xp_multiplier.max(1.0),
        preservation_chance: final_preservation,
        double_chance: final_double,
        speed_reduction: clamped_speed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fill_pool_to_percent(account: &mut AccountState, prof: ProfessionKind, percent: u64) {
        let target = (max_pool_xp(prof) * percent) / 100;
        let progress = account
            .mastery
            .entry(prof.key().to_string())
            .or_insert_with(MasteryProgress::default);
        progress.pool_xp = target;
    }

    #[test]
    fn test_mastery_pool_checkpoints_trigger_and_log_once() {
        let mut acc = AccountState::new("u1".into());
        let max_mining = max_pool_xp(ProfessionKind::Mining);
        assert_eq!(
            max_mining,
            crate::professions::actions_for_profession(ProfessionKind::Mining).len() as u64
                * MAX_POOL_XP_PER_ACTION
        );

        // Give enough node XP so pool crosses 10% (which requires node_xp * 0.25 >= 10% of max_pool)
        let needed_node_xp = (max_mining / 10) * 4;
        let report = add_mastery_xp(
            &mut acc,
            ProfessionKind::Mining,
            "mine_copper",
            needed_node_xp,
        );
        assert_eq!(
            report.newly_unlocked_checkpoints,
            vec![MasteryCheckpoint::Pct10]
        );
        assert!(has_checkpoint(
            &acc,
            ProfessionKind::Mining,
            MasteryCheckpoint::Pct10
        ));
        assert!(!has_checkpoint(
            &acc,
            ProfessionKind::Mining,
            MasteryCheckpoint::Pct25
        ));
        assert_eq!(acc.event_log.entries().len(), 1);

        // Adding 1 more XP does not re-trigger Pct10
        let report2 = add_mastery_xp(&mut acc, ProfessionKind::Mining, "mine_copper", 40);
        assert!(report2.newly_unlocked_checkpoints.is_empty());
        assert_eq!(acc.event_log.entries().len(), 1);
    }

    #[test]
    fn test_cross_skill_95_synergies_and_city_bonuses() {
        let mut acc = AccountState::new("u1".into());
        let smith_iron = get_action("smith_iron_bar").unwrap();
        let baseline = compute_action_modifiers(&acc, smith_iron, RegionId::Greenagis);

        // Unlock Mining 95% (+10% Smithing preservation) & move to SwordTown (+15% speed, +8% pres)
        fill_pool_to_percent(&mut acc, ProfessionKind::Mining, 95);
        let boosted = compute_action_modifiers(&acc, smith_iron, RegionId::SwordTown);

        assert!(boosted.preservation_chance >= baseline.preservation_chance + 0.18 - 1e-6);
        assert!(boosted.effective_interval_ms < baseline.effective_interval_ms);
    }

    #[test]
    fn test_astrology_and_lineage_expand_offline_cap_up_to_24h() {
        let mut acc = AccountState::new("u1".into());
        assert_eq!(effective_offline_cap_hours(&acc), 12);

        // Max out astrology constellations + 95% pool + lineage +4h -> clamps at 24h
        let max_node = mastery_xp_for_level(99);
        for id in [
            "constellation_vela",
            "constellation_fenix",
            "constellation_eclipse",
        ] {
            add_mastery_xp(&mut acc, ProfessionKind::Astrology, id, max_node);
        }
        fill_pool_to_percent(&mut acc, ProfessionKind::Astrology, 95);
        // 12 base + 4 (vela) + 2 (fenix) + 2 (eclipse) + 2 (astro 95%) = 22h
        assert_eq!(effective_offline_cap_hours(&acc), 22);

        acc.lineage_bonuses.extra_offline_hours = 4;
        // 22 + 4 = 26 -> clamped to 24h
        assert_eq!(effective_offline_cap_hours(&acc), 24);
    }

    #[test]
    fn test_spend_mastery_pool_updates_node_and_warns_lost_checkpoint() {
        let mut acc = AccountState::new("u1".into());
        fill_pool_to_percent(&mut acc, ProfessionKind::Cooking, 10);
        assert!(has_checkpoint(
            &acc,
            ProfessionKind::Cooking,
            MasteryCheckpoint::Pct10
        ));

        let spend = spend_mastery_pool(&mut acc, ProfessionKind::Cooking, "cook_bread", 1_000)
            .expect("spend should succeed");
        assert!(spend.node_level_after > spend.node_level_before);
        assert_eq!(spend.lost_checkpoints, vec![MasteryCheckpoint::Pct10]);
        assert!(!has_checkpoint(
            &acc,
            ProfessionKind::Cooking,
            MasteryCheckpoint::Pct10
        ));
    }

    #[test]
    fn test_spend_mastery_pool_rejects_invalid_requests() {
        let mut acc = AccountState::new("u1".into());
        assert_eq!(
            spend_mastery_pool(&mut acc, ProfessionKind::Cooking, "mine_copper", 100),
            Err(MasteryError::ActionMismatch)
        );
        assert_eq!(
            spend_mastery_pool(&mut acc, ProfessionKind::Cooking, "cook_bread", 0),
            Err(MasteryError::ZeroAmount)
        );
        assert!(matches!(
            spend_mastery_pool(&mut acc, ProfessionKind::Cooking, "cook_bread", 500),
            Err(MasteryError::InsufficientPoolXp { .. })
        ));
    }
}
