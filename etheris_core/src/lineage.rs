use chrono::Utc;

use crate::{
    account::{AccountState, FallenCharacterSummary, RelicInstance, MAX_RELIC_VAULT_SLOTS},
    event_log::EventLogKind,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineageError {
    VaultFull,
    InvalidSlot,
}

impl std::fmt::Display for LineageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::VaultFull => write!(f, "O Baú de Relíquias está cheio (3/3 slots)."),
            Self::InvalidSlot => write!(f, "Slot de relíquia inválido."),
        }
    }
}

impl std::error::Error for LineageError {}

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
        format!("Relíquia '{}' retirada do Baú de Relíquias.", relic.display_name),
    );
    account.updated_at = Utc::now();
    Ok(relic)
}
