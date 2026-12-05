use chrono::Utc;
use etheris_common::clear_string;

use crate::{
    account::{
        AccountState, FallenCharacterSummary, LineageBonuses, RelicInstance, MAX_RELIC_VAULT_SLOTS,
    },
    event_log::EventLogKind,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineageError {
    VaultFull,
    InvalidSlot,
    InsufficientPoints { required: u64, available: u64 },
    UpgradeMaxed,
}

impl std::fmt::Display for LineageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::VaultFull => write!(f, "O Baú de Relíquias está cheio (3/3 slots)."),
            Self::InvalidSlot => write!(f, "Slot de relíquia inválido."),
            Self::InsufficientPoints {
                required,
                available,
            } => write!(
                f,
                "Pontos de Linhagem insuficientes (necessário `{required} pts`, disponível `{available} pts`)."
            ),
            Self::UpgradeMaxed => write!(f, "Este aprimoramento de Linhagem já está no nível máximo."),
        }
    }
}

impl std::error::Error for LineageError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LineageUpgradeKind {
    OfflineCap,
    XpBonus,
    StartingOrbs,
}

impl LineageUpgradeKind {
    pub const ALL: [Self; 3] = [Self::OfflineCap, Self::XpBonus, Self::StartingOrbs];

    const OFFLINE_COSTS: [u64; 6] = [40, 70, 110, 160, 220, 300];
    const XP_COSTS: [u64; 5] = [50, 90, 140, 200, 280];
    const ORBS_COSTS: [u64; 5] = [30, 55, 85, 125, 175];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::OfflineCap => "Teto Offline (+2h)",
            Self::XpBonus => "Bônus de XP (+5%)",
            Self::StartingOrbs => "Herança Inicial (+150 ◎)",
        }
    }

    pub const fn emoji(self) -> &'static str {
        match self {
            Self::OfflineCap => "⏳",
            Self::XpBonus => "🌀",
            Self::StartingOrbs => "💰",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::OfflineCap => {
                "Aumenta o teto máximo de progressão Idle/Auto-Farm em +2h por nível (até 24h)."
            }
            Self::XpBonus => {
                "Aumenta permanentemente todo XP de profissões/refino em +5% por nível (até +25%)."
            }
            Self::StartingOrbs => {
                "Novos personagens iniciam com +150 ◎ extras por nível (até +750 ◎)."
            }
        }
    }

    pub const fn max_rank(self) -> u32 {
        match self {
            Self::OfflineCap => 6,
            Self::XpBonus => 5,
            Self::StartingOrbs => 5,
        }
    }

    pub fn from_str_flexible(input: &str) -> Option<Self> {
        let norm = clear_string(input.trim()).replace(['-', '_'], " ");
        match norm.as_str() {
            "offline" | "teto" | "teto offline" | "offline cap" | "cap" | "tempo" | "hora"
            | "horas" => Some(Self::OfflineCap),
            "xp" | "exp" | "experiencia" | "bonusxp" | "bonus xp" | "xp bonus" => {
                Some(Self::XpBonus)
            }
            "orbs" | "ouro" | "heranca" | "inicial" | "iniciais" | "starting orbs" => {
                Some(Self::StartingOrbs)
            }
            _ => None,
        }
    }

    pub fn current_rank(self, bonuses: &LineageBonuses) -> u32 {
        let raw = match self {
            Self::OfflineCap => bonuses.extra_offline_hours / 2,
            Self::XpBonus => {
                if bonuses.xp_multiplier_bonus <= 0.0 {
                    0
                } else {
                    ((bonuses.xp_multiplier_bonus / 0.05) + 1e-6).floor() as u32
                }
            }
            Self::StartingOrbs => {
                if bonuses.starting_orbs <= 0 {
                    0
                } else {
                    (bonuses.starting_orbs / 150) as u32
                }
            }
        };
        raw.min(self.max_rank())
    }

    pub fn next_cost(self, bonuses: &LineageBonuses) -> Option<u64> {
        let rank = self.current_rank(bonuses) as usize;
        match self {
            Self::OfflineCap => Self::OFFLINE_COSTS.get(rank).copied(),
            Self::XpBonus => Self::XP_COSTS.get(rank).copied(),
            Self::StartingOrbs => Self::ORBS_COSTS.get(rank).copied(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LineageUpgradeReceipt {
    pub kind: LineageUpgradeKind,
    pub new_rank: u32,
    pub max_rank: u32,
    pub cost_paid: u64,
    pub remaining_points: u64,
}

pub fn purchase_lineage_upgrade(
    account: &mut AccountState,
    kind: LineageUpgradeKind,
) -> Result<LineageUpgradeReceipt, LineageError> {
    let current_rank = kind.current_rank(&account.lineage_bonuses);
    if current_rank >= kind.max_rank() {
        return Err(LineageError::UpgradeMaxed);
    }

    let cost = kind
        .next_cost(&account.lineage_bonuses)
        .ok_or(LineageError::UpgradeMaxed)?;

    if account.lineage_points < cost {
        return Err(LineageError::InsufficientPoints {
            required: cost,
            available: account.lineage_points,
        });
    }

    account.lineage_points -= cost;
    let new_rank = current_rank + 1;

    match kind {
        LineageUpgradeKind::OfflineCap => {
            account.lineage_bonuses.extra_offline_hours = new_rank * 2;
        }
        LineageUpgradeKind::XpBonus => {
            account.lineage_bonuses.xp_multiplier_bonus =
                ((new_rank as f64) * 0.05 * 100.0).round() / 100.0;
        }
        LineageUpgradeKind::StartingOrbs => {
            account.lineage_bonuses.starting_orbs = (new_rank as i64) * 150;
        }
    }

    account.event_log.push(
        EventLogKind::Lineage,
        format!(
            "Upgrade de Linhagem adquirido: {} (nível {}/{}) por {} pts.",
            kind.display_name(),
            new_rank,
            kind.max_rank(),
            cost
        ),
    );
    account.updated_at = Utc::now();

    Ok(LineageUpgradeReceipt {
        kind,
        new_rank,
        max_rank: kind.max_rank(),
        cost_paid: cost,
        remaining_points: account.lineage_points,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeathInheritanceReport {
    pub already_recorded: bool,
    pub points_awarded: u64,
    pub new_generation: u32,
    pub newly_unlocked_recipes: usize,
}

pub fn calculate_lineage_points(pl: i64, age: i32, defeated_bosses_count: usize) -> u64 {
    let pl_points = pl.max(0) as u64 / 5;
    let age_points = age.max(0) as u64 * 2;
    let boss_points = defeated_bosses_count as u64 * 50;
    10 + pl_points + age_points + boss_points
}

pub fn record_character_death(
    account: &mut AccountState,
    mut summary: FallenCharacterSummary,
    unlocked_recipes: &[String],
) -> DeathInheritanceReport {
    if account
        .fallen_characters
        .iter()
        .any(|f| f.character_id == summary.character_id)
    {
        return DeathInheritanceReport {
            already_recorded: true,
            points_awarded: 0,
            new_generation: account.generation,
            newly_unlocked_recipes: 0,
        };
    }

    let points = calculate_lineage_points(
        summary.power_level,
        summary.age,
        summary.defeated_bosses.len(),
    );
    summary.points_awarded = points;

    account.lineage_points = account.lineage_points.saturating_add(points);
    account.generation = account.generation.saturating_add(1);

    let mut newly_unlocked_recipes = 0;
    for recipe in unlocked_recipes {
        if !account.unlocked_recipes.iter().any(|r| r == recipe) {
            account.unlocked_recipes.push(recipe.clone());
            newly_unlocked_recipes += 1;
        }
    }

    let name = summary.name.clone();
    let gen = summary.generation;
    let cause = summary.cause.clone();
    account.fallen_characters.push(summary);
    account.event_log.push(
        EventLogKind::Death,
        format!("{name} (Geração #{gen}) caiu ({cause}) e concedeu +{points} pts de linhagem."),
    );
    account.updated_at = Utc::now();

    DeathInheritanceReport {
        already_recorded: false,
        points_awarded: points,
        new_generation: account.generation,
        newly_unlocked_recipes,
    }
}

pub fn store_relic(account: &mut AccountState, relic: RelicInstance) -> Result<(), LineageError> {
    if account.relic_vault.len() >= MAX_RELIC_VAULT_SLOTS {
        return Err(LineageError::VaultFull);
    }

    let name = relic.display_name.clone();
    account.relic_vault.push(relic);
    account.event_log.push(
        EventLogKind::Relic,
        format!("Relíquia '{name}' guardada no Baú de Relíquias."),
    );
    account.updated_at = Utc::now();
    Ok(())
}

pub fn withdraw_relic(
    account: &mut AccountState,
    slot_index: usize,
) -> Result<RelicInstance, LineageError> {
    if slot_index >= account.relic_vault.len() {
        return Err(LineageError::InvalidSlot);
    }

    let relic = account.relic_vault.remove(slot_index);
    account.event_log.push(
        EventLogKind::Relic,
        format!(
            "Relíquia '{}' retirada do Baú de Relíquias.",
            relic.display_name
        ),
    );
    account.updated_at = Utc::now();
    Ok(relic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lineage_upgrades_progression_caps_and_errors() {
        let mut acc = AccountState::new("u1".into());
        assert!(matches!(
            purchase_lineage_upgrade(&mut acc, LineageUpgradeKind::OfflineCap),
            Err(LineageError::InsufficientPoints {
                required: 40,
                available: 0
            })
        ));

        acc.lineage_points = 5_000;
        for expected_rank in 1..=6 {
            let receipt =
                purchase_lineage_upgrade(&mut acc, LineageUpgradeKind::OfflineCap).unwrap();
            assert_eq!(receipt.new_rank, expected_rank);
            assert_eq!(acc.lineage_bonuses.extra_offline_hours, expected_rank * 2);
        }
        assert_eq!(acc.lineage_bonuses.extra_offline_hours, 12);
        assert!(matches!(
            purchase_lineage_upgrade(&mut acc, LineageUpgradeKind::OfflineCap),
            Err(LineageError::UpgradeMaxed)
        ));

        for expected_rank in 1..=5 {
            let receipt = purchase_lineage_upgrade(&mut acc, LineageUpgradeKind::XpBonus).unwrap();
            assert_eq!(receipt.new_rank, expected_rank);
        }
        assert!((acc.lineage_bonuses.xp_multiplier_bonus - 0.25).abs() < 1e-6);
        assert!(LineageUpgradeKind::XpBonus
            .next_cost(&acc.lineage_bonuses)
            .is_none());

        for expected_rank in 1..=5 {
            let receipt =
                purchase_lineage_upgrade(&mut acc, LineageUpgradeKind::StartingOrbs).unwrap();
            assert_eq!(receipt.new_rank, expected_rank);
        }
        assert_eq!(acc.lineage_bonuses.starting_orbs, 750);
    }

    #[test]
    fn test_lineage_upgrade_from_str_flexible() {
        assert_eq!(
            LineageUpgradeKind::from_str_flexible("offline"),
            Some(LineageUpgradeKind::OfflineCap)
        );
        assert_eq!(
            LineageUpgradeKind::from_str_flexible("xp"),
            Some(LineageUpgradeKind::XpBonus)
        );
        assert_eq!(
            LineageUpgradeKind::from_str_flexible("Orbs"),
            Some(LineageUpgradeKind::StartingOrbs)
        );
        assert!(LineageUpgradeKind::from_str_flexible("invalido").is_none());
    }
}
