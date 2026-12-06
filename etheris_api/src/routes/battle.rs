use axum::{extract::State, Json};
use etheris_core::{get_dungeon, BattleSessionKind, BattleSessionStatus};
use etheris_database::equipment_service::boss_kind_to_key;
use etheris_database::session_service::execute_battle_action;
use etheris_rpg::{
    data::enemies::{get_enemies_by_regions, get_enemy_by_id, Enemy},
    expand_enemy_encounter, start_pve_battle_from_enemies_on_character,
};
use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::{
    auth::AuthUser,
    error::{map_db_error, map_session_error, ApiError},
    routes::{
        build_cockpit_with_character, cockpit::CockpitResponse, parse_battle_turn_action,
        require_alive_character, BattleTurnActionDto, CharacterActionResult,
    },
    state::AppState,
};

#[derive(Debug, Default, Deserialize)]
pub struct StartBattleRequest {
    #[serde(default)]
    pub enemy_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BattleActionRequest {
    pub action: BattleTurnActionDto,
}

#[derive(Serialize)]
pub struct BattleActionResponse {
    pub turn_executed: u32,
    pub status: BattleSessionStatus,
    pub combo_triggered: Option<String>,
    pub hero_died_permadeath: bool,
    pub message: String,
    pub cockpit: CockpitResponse,
}

fn pick_weighted_regional_enemy(
    region: etheris_data::world::regions::WorldRegion,
    seed: u64,
) -> Option<Enemy> {
    let all = get_enemies_by_regions(&[region]);
    let wild_pool: Vec<Enemy> = all.iter().filter(|e| e.boss.is_none()).cloned().collect();
    let candidates = if wild_pool.is_empty() { all } else { wild_pool };
    if candidates.is_empty() {
        return None;
    }

    let mut rng = StdRng::seed_from_u64(seed);
    candidates
        .choose_weighted(&mut rng, |enemy| {
            enemy
                .regions
                .iter()
                .find(|(r, _)| *r == region)
                .map(|(_, weight)| (*weight).max(1) as usize)
                .unwrap_or(1)
        })
        .ok()
        .cloned()
}

pub async fn post_battle_start(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<StartBattleRequest>,
) -> Result<Json<CharacterActionResult>, ApiError> {
    let mut character = require_alive_character(&state.db, &user.user_id).await?;
    if character.active_battle.is_some() {
        return Err(ApiError::BadRequest(
            "Já existe uma batalha ativa em andamento.".to_string(),
        ));
    }

    let seed = StdRng::from_entropy().gen::<u64>();

    let (kind, anomalies, enemies, barrier_override) = if let Some(enemy_id) = body
        .enemy_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let primary = get_enemy_by_id(enemy_id)
            .ok_or_else(|| ApiError::NotFound(format!("Inimigo `{enemy_id}` não encontrado.")))?;
        let is_boss = primary.boss.is_some();
        let group = if is_boss {
            vec![primary]
        } else {
            expand_enemy_encounter(&primary, 3, seed)
        };
        let kind = if let Some(boss) = group[0].boss {
            BattleSessionKind::BossFight {
                boss_key: boss_kind_to_key(boss).to_string(),
            }
        } else {
            BattleSessionKind::WildEncounter
        };
        (kind, Vec::new(), group, 0)
    } else if let Some(run) = &character.active_dungeon {
        let dungeon = get_dungeon(&run.dungeon_id).ok_or_else(|| {
            ApiError::NotFound(format!("Dungeon ativa `{}` inválida.", run.dungeon_id))
        })?;
        let wave = dungeon.waves.get(run.current_wave).ok_or_else(|| {
            ApiError::BadRequest("Todas as ondas desta dungeon já foram concluídas.".to_string())
        })?;
        let mut wave_enemies = Vec::with_capacity(wave.enemy_ids.len());
        for &eid in wave.enemy_ids {
            let enemy = get_enemy_by_id(eid).ok_or_else(|| {
                ApiError::Internal(format!("Inimigo `{eid}` da onda não encontrado."))
            })?;
            wave_enemies.push(enemy);
        }
        (
            BattleSessionKind::DungeonWave {
                dungeon_id: dungeon.id.to_string(),
                wave_index: run.current_wave,
                total_waves: dungeon.waves.len(),
            },
            vec![dungeon.anomaly],
            wave_enemies,
            wave.boss_barrier_override,
        )
    } else {
        let primary = pick_weighted_regional_enemy(character.region, seed).ok_or_else(|| {
            ApiError::NotFound(format!(
                "Nenhum inimigo selvagem disponível em {}.",
                character.region
            ))
        })?;
        let group = expand_enemy_encounter(&primary, 3, seed);
        (BattleSessionKind::WildEncounter, Vec::new(), group, 0)
    };

    let enemy_names = enemies
        .iter()
        .map(|e| e.name)
        .collect::<Vec<_>>()
        .join(", ");

    start_pve_battle_from_enemies_on_character(
        &mut character,
        kind,
        true,
        seed,
        anomalies,
        &enemies,
        barrier_override,
    )
    .map_err(map_session_error)?;

    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;

    let cockpit = build_cockpit_with_character(&state.db, &user.user_id, Some(&character)).await?;

    Ok(Json(CharacterActionResult {
        message: format!("⚔️ Combate iniciado contra {enemy_names}!"),
        cockpit,
    }))
}

pub async fn post_battle_action(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<BattleActionRequest>,
) -> Result<Json<BattleActionResponse>, ApiError> {
    let action = parse_battle_turn_action(body.action)?;
    let outcome = execute_battle_action(&state.db, &user.user_id, action)
        .await
        .map_err(map_session_error)?;

    let combo_triggered = outcome
        .turn_result
        .combo_triggered
        .map(|c| c.display_name().to_string());
    let status = outcome.turn_result.status;
    let hero_died_permadeath = outcome.turn_result.hero_died_permadeath || !outcome.character.alive;

    let mut msg_parts: Vec<String> = outcome
        .turn_result
        .new_logs
        .iter()
        .map(|l| l.text.clone())
        .collect();
    if let Some(settlement) = &outcome.settlement {
        for line in &settlement.messages {
            if !msg_parts.contains(line) {
                msg_parts.push(line.clone());
            }
        }
    }
    let message = if msg_parts.is_empty() {
        format!("Turno {} executado.", outcome.turn_result.turn_executed)
    } else {
        msg_parts.join(" ")
    };

    let cockpit = build_cockpit_with_character(
        &state.db,
        &user.user_id,
        outcome.character.alive.then_some(&outcome.character),
    )
    .await?;

    Ok(Json(BattleActionResponse {
        turn_executed: outcome.turn_result.turn_executed,
        status,
        combo_triggered,
        hero_died_permadeath,
        message,
        cockpit,
    }))
}
