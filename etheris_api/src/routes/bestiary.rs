use axum::{extract::State, Json};
use etheris_core::{compute_bestiary_overview, dungeon_bestiary_key, ALL_DUNGEONS, LORE_ENTRIES};
use etheris_rpg::{data::enemies::ALL_ENEMIES, infer_enemy_combat_style, ImmunityKind};
use serde::Serialize;

use crate::{auth::AuthUser, error::map_db_error, state::AppState};

#[derive(Serialize)]
pub struct BestiaryOverviewDto {
    pub discovered_enemies: usize,
    pub total_enemies: usize,
    pub defeated_bosses: usize,
    pub total_bosses: usize,
    pub cleared_dungeons: usize,
    pub total_dungeons: usize,
    pub autofarm_unlocked_count: usize,
    pub total_kills: u64,
    pub completion_pct: u8,
}

#[derive(Serialize)]
pub struct BestiaryEnemyDto {
    pub id: String,
    pub name: String,
    pub is_boss: bool,
    pub combat_style: &'static str,
    pub regions: Vec<String>,
    pub discovered: bool,
    pub kills: u64,
    pub auto_farm_unlocked: bool,
    pub discovered_drops: Vec<String>,
    pub resistances: Vec<String>,
    pub weaknesses: Vec<String>,
}

#[derive(Serialize)]
pub struct BestiaryDungeonDto {
    pub id: &'static str,
    pub display_name: &'static str,
    pub emoji: &'static str,
    pub tier: u8,
    pub recommended_pl: i64,
    pub region: &'static str,
    pub cleared: bool,
    pub kills: u64,
    pub auto_farm_unlocked: bool,
    pub relic_boss_key: &'static str,
}

#[derive(Serialize)]
pub struct BestiaryLoreDto {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub discovered: bool,
}

#[derive(Serialize)]
pub struct BestiaryResponse {
    pub overview: BestiaryOverviewDto,
    pub enemies: Vec<BestiaryEnemyDto>,
    pub dungeons: Vec<BestiaryDungeonDto>,
    pub lore: Vec<BestiaryLoreDto>,
}

fn immunity_label(kind: ImmunityKind) -> &'static str {
    match kind {
        ImmunityKind::Fire => "Fogo",
        ImmunityKind::Ice => "Gelo",
        ImmunityKind::Water => "Água",
        ImmunityKind::Poison => "Veneno",
        ImmunityKind::Bleeding => "Sangramento",
        ImmunityKind::Physical => "Físico",
        ImmunityKind::Cut => "Corte",
        ImmunityKind::Electric => "Elétrico",
        ImmunityKind::Special => "Especial",
    }
}

pub async fn get_bestiary(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<BestiaryResponse>, ApiError> {
    let account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;

    let enemy_ids: Vec<&str> = ALL_ENEMIES.iter().map(|e| e.identifier).collect();
    let boss_ids: Vec<&str> = ALL_ENEMIES
        .iter()
        .filter(|e| e.boss.is_some())
        .map(|e| e.identifier)
        .collect();
    let dungeon_ids: Vec<&str> = ALL_DUNGEONS.iter().map(|d| d.id).collect();

    let ov = compute_bestiary_overview(&account.state, &enemy_ids, &boss_ids, &dungeon_ids);

    let enemies = ALL_ENEMIES
        .iter()
        .map(|enemy| {
            let entry = account.state.bestiary.get(enemy.identifier);
            let kills = entry.map(|e| e.kills).unwrap_or(0);
            let discovered = kills > 0;
            let auto_farm_unlocked = entry.is_some_and(|e| e.auto_farm_unlocked);
            let discovered_drops = entry
                .map(|e| e.discovered_drops.clone())
                .unwrap_or_default();

            let resistances = enemy
                .immunities
                .resistance_map
                .iter()
                .filter(|(_, &v)| v > 0.0)
                .map(|(&k, &v)| format!("{} ({:.0}%)", immunity_label(k), v * 100.0))
                .collect();
            let weaknesses = enemy
                .immunities
                .weakness_map
                .iter()
                .filter(|(_, &v)| v > 0.0)
                .map(|(&k, &v)| format!("{} ({:.0}%)", immunity_label(k), v * 100.0))
                .collect();

            BestiaryEnemyDto {
                id: enemy.identifier.to_string(),
                name: enemy.name.to_string(),
                is_boss: enemy.boss.is_some(),
                combat_style: infer_enemy_combat_style(enemy).display_name(),
                regions: enemy.regions.iter().map(|(r, _)| r.to_string()).collect(),
                discovered,
                kills,
                auto_farm_unlocked,
                discovered_drops,
                resistances,
                weaknesses,
            }
        })
        .collect();

    let dungeons = ALL_DUNGEONS
        .iter()
        .map(|d| {
            let key = dungeon_bestiary_key(d.id);
            let entry = account.state.bestiary.get(&key);
            let kills = entry.map(|e| e.kills).unwrap_or(0);
            BestiaryDungeonDto {
                id: d.id,
                display_name: d.display_name,
                emoji: d.emoji,
                tier: d.tier,
                recommended_pl: d.recommended_pl,
                region: d.region.display_name(),
                cleared: kills > 0,
                kills,
                auto_farm_unlocked: entry.is_some_and(|e| e.auto_farm_unlocked),
                relic_boss_key: d.relic_boss_key,
            }
        })
        .collect();

    let lore = LORE_ENTRIES
        .iter()
        .map(|l| {
            let discovered = account.state.discovered_lore.iter().any(|id| id == l.id);
            BestiaryLoreDto {
                id: l.id,
                title: l.title,
                summary: if discovered {
                    l.summary
                } else {
                    "Lore ainda não descoberto."
                },
                discovered,
            }
        })
        .collect();

    Ok(Json(BestiaryResponse {
        overview: BestiaryOverviewDto {
            discovered_enemies: ov.discovered_enemies,
            total_enemies: ov.total_enemies,
            defeated_bosses: ov.defeated_bosses,
            total_bosses: ov.total_bosses,
            cleared_dungeons: ov.cleared_dungeons,
            total_dungeons: ov.total_dungeons,
            autofarm_unlocked_count: ov.autofarm_unlocked_count,
            total_kills: ov.total_kills,
            completion_pct: ov.completion_pct,
        },
        enemies,
        dungeons,
        lore,
    }))
}

use crate::error::ApiError;
