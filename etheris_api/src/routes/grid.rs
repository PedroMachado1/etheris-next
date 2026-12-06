use axum::{extract::State, Json};
use chrono::Utc;
use etheris_core::{
    dungeon_bestiary_key, find_dungeon_flexible, get_dungeon, region_faction, BattleSessionKind,
    GridMoveCommand, GridStepEvent, ALL_DUNGEONS,
};
use etheris_data::world::regions::WorldRegion;
use etheris_database::{
    character_model::CharacterModel,
    equipment_service::boss_kind_to_key,
    idle_service::world_region_to_core,
    session_service::{
        abandon_dungeon_grid, apply_choose_dialogue, apply_interact_grid, apply_start_dungeon_grid,
        apply_step_grid, camp_grid, start_dungeon_grid, travel_to_region, wait_grid, SessionError,
    },
};
use etheris_rpg::{
    data::enemies::{get_enemy_by_id, Enemy},
    expand_enemy_encounter, start_pve_battle_from_enemies_on_character,
};
use rand::{rngs::StdRng, Rng, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::{
    auth::AuthUser,
    error::{map_db_error, map_session_error, ApiError},
    routes::{
        build_cockpit_with_character, cockpit::CockpitResponse, parse_world_region_flexible,
        require_alive_character_and_account, CharacterActionResult,
    },
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct GridMoveRequest {
    pub command: String,
}

#[derive(Debug, Deserialize)]
pub struct GridDialogueRequest {
    pub choice_id: String,
}

#[derive(Serialize)]
pub struct GridStepEventDto {
    pub kind: &'static str,
    pub label: String,
    pub detail: Option<String>,
}

#[derive(Serialize)]
pub struct GridActionResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moved: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turned: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<GridStepEventDto>>,
    pub message: String,
    pub cockpit: CockpitResponse,
}

#[derive(Serialize)]
pub struct RegionNeighborsDto {
    pub up: Option<String>,
    pub down: Option<String>,
    pub left: Option<String>,
    pub right: Option<String>,
}

#[derive(Serialize)]
pub struct WorldRegionNodeDto {
    pub key: String,
    pub display_name: String,
    pub biome: String,
    pub biome_emoji: &'static str,
    pub scene_asset_key: &'static str,
    pub recommended_pl: i64,
    pub coords: [i32; 2],
    pub first_travel_price: i64,
    pub after_travel_price: i64,
    pub effective_price: i64,
    pub visited: bool,
    pub is_city: bool,
    pub is_current: bool,
    pub faction: Option<&'static str>,
    pub faction_name: Option<String>,
    pub neighbors: RegionNeighborsDto,
}

#[derive(Serialize)]
pub struct WorldMapResponse {
    pub current_region: String,
    pub orbs: i64,
    pub pl: i64,
    pub regions: Vec<WorldRegionNodeDto>,
}

#[derive(Debug, Deserialize)]
pub struct TravelWorldRequest {
    pub region: String,
}

#[derive(Serialize)]
pub struct DungeonDto {
    pub id: &'static str,
    pub display_name: &'static str,
    pub emoji: &'static str,
    pub tier: u8,
    pub region: String,
    pub region_name: &'static str,
    pub recommended_pl: i64,
    pub ap_cost: u32,
    pub anomaly: String,
    pub waves_count: usize,
    pub cleared: bool,
    pub kills: u64,
    pub relic_boss_key: &'static str,
    pub can_enter_here: bool,
}

#[derive(Serialize)]
pub struct ActiveDungeonInfoDto {
    pub dungeon_id: String,
    pub display_name: String,
    pub current_wave: usize,
    pub total_waves: usize,
}

#[derive(Serialize)]
pub struct DungeonsListResponse {
    pub current_region: String,
    pub action_points: u32,
    pub active_dungeon: Option<ActiveDungeonInfoDto>,
    pub dungeons: Vec<DungeonDto>,
}

#[derive(Debug, Deserialize)]
pub struct EnterDungeonRequest {
    pub dungeon_id: String,
}

fn parse_grid_move_command(raw: &str) -> Result<GridMoveCommand, ApiError> {
    if let Some(cmd) = GridMoveCommand::from_str_flexible(raw) {
        return Ok(cmd);
    }
    serde_json::from_str::<GridMoveCommand>(&format!("\"{}\"", raw.trim())).map_err(|_| {
        ApiError::BadRequest(format!(
            "Comando de movimento `{raw}` inválido. Use Forward, Backward, StrafeLeft, StrafeRight, TurnLeft ou TurnRight."
        ))
    })
}

fn map_grid_events(events: &[GridStepEvent]) -> Vec<GridStepEventDto> {
    events
        .iter()
        .filter_map(|ev| match ev {
            GridStepEvent::BlockedWall => Some(GridStepEventDto {
                kind: "blocked",
                label: "Parede bloqueando o caminho".to_string(),
                detail: None,
            }),
            GridStepEvent::OpenedChest { orbs, items, .. } => Some(GridStepEventDto {
                kind: "chest",
                label: format!("Baú aberto (+{orbs} ◎)"),
                detail: (!items.is_empty()).then(|| {
                    items
                        .iter()
                        .map(|(id, q)| format!("{q}x {id}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                }),
            }),
            GridStepEvent::RestedAtCampfire { label, .. } => Some(GridStepEventDto {
                kind: "campfire",
                label: format!("Fogueira: {label}"),
                detail: None,
            }),
            GridStepEvent::TriggeredTrap { damage, .. } => Some(GridStepEventDto {
                kind: "trap",
                label: format!("Armadilha ativada (-{damage} Vitalidade)"),
                detail: None,
            }),
            GridStepEvent::TriggeredEncounter { label, .. } => Some(GridStepEventDto {
                kind: "encounter",
                label: format!("Encontro: {label}"),
                detail: None,
            }),
            GridStepEvent::EnteredBossLair { label, .. } => Some(GridStepEventDto {
                kind: "boss_lair",
                label: format!("Covil do Boss: {label}"),
                detail: None,
            }),
            GridStepEvent::ReachedDungeonEntrance { label, .. } => Some(GridStepEventDto {
                kind: "dungeon_entrance",
                label: format!("Entrada da Dungeon: {label}"),
                detail: None,
            }),
            GridStepEvent::ReachedExit => Some(GridStepEventDto {
                kind: "exit",
                label: "Saída alcançada".to_string(),
                detail: None,
            }),
            GridStepEvent::StartedDialogue { npc_name, .. } => Some(GridStepEventDto {
                kind: "dialogue",
                label: format!("Diálogo com {npc_name}"),
                detail: None,
            }),
            GridStepEvent::Moved { .. }
            | GridStepEvent::Turned { .. }
            | GridStepEvent::DiscoveredTiles(_) => None,
        })
        .collect()
}

pub(crate) fn start_battle_from_ids_on_character(
    character: &mut CharacterModel,
    enemy_ids: &[String],
    is_boss_lair: bool,
    expand_single_wild: bool,
) -> Result<Option<String>, SessionError> {
    if enemy_ids.is_empty() || character.active_battle.is_some() {
        return Ok(None);
    }

    let seed = StdRng::from_entropy().gen::<u64>();
    let mut resolved: Vec<Enemy> = enemy_ids
        .iter()
        .filter_map(|id| get_enemy_by_id(id))
        .collect();

    if resolved.is_empty() {
        return Ok(None);
    }

    if expand_single_wild
        && resolved.len() == 1
        && !is_boss_lair
        && character.active_dungeon.is_none()
        && resolved[0].boss.is_none()
    {
        resolved = expand_enemy_encounter(&resolved[0], 3, seed);
    }

    let (kind, anomalies, barrier_override) =
        if is_boss_lair || resolved.iter().any(|e| e.boss.is_some()) {
            let boss_key = resolved
                .iter()
                .find_map(|e| e.boss.map(boss_kind_to_key))
                .unwrap_or(resolved[0].identifier)
                .to_string();
            (BattleSessionKind::BossFight { boss_key }, Vec::new(), 0)
        } else if let Some(run) = &character.active_dungeon {
            if let Some(dungeon) = get_dungeon(&run.dungeon_id) {
                let barrier = dungeon
                    .waves
                    .get(run.current_wave)
                    .map(|w| w.boss_barrier_override)
                    .unwrap_or(0);
                (
                    BattleSessionKind::DungeonWave {
                        dungeon_id: dungeon.id.to_string(),
                        wave_index: run.current_wave,
                        total_waves: dungeon.waves.len(),
                    },
                    vec![dungeon.anomaly],
                    barrier,
                )
            } else {
                (BattleSessionKind::WildEncounter, Vec::new(), 0)
            }
        } else {
            (BattleSessionKind::WildEncounter, Vec::new(), 0)
        };

    let names = resolved
        .iter()
        .map(|e| e.name)
        .collect::<Vec<_>>()
        .join(", ");

    start_pve_battle_from_enemies_on_character(
        character,
        kind,
        true,
        seed,
        anomalies,
        &resolved,
        barrier_override,
    )?;

    Ok(Some(names))
}

pub async fn post_grid_move(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<GridMoveRequest>,
) -> Result<Json<GridActionResponse>, ApiError> {
    let cmd = parse_grid_move_command(&body.command)?;
    let (mut character, mut account) =
        require_alive_character_and_account(&state.db, &user.user_id).await?;
    let acc_before = account.state.clone();
    let now = Utc::now();

    let mut outcome =
        apply_step_grid(&mut character, &mut account.state, cmd, now).map_err(map_session_error)?;

    if !outcome.hero_died && !outcome.triggered_enemy_ids.is_empty() {
        if let Some(enemy_names) = start_battle_from_ids_on_character(
            &mut character,
            &outcome.triggered_enemy_ids,
            outcome.is_boss_lair,
            true,
        )
        .map_err(map_session_error)?
        {
            outcome
                .messages
                .push(format!("⚔️ Combate iniciado contra {enemy_names}!"));
        }
    }

    let acc_dirty = account.state != acc_before;
    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;
    if acc_dirty {
        state
            .db
            .accounts()
            .save_checked(&mut account)
            .await
            .map_err(map_db_error)?;
    }

    let message = if outcome.messages.is_empty() {
        format!(
            "Posição ({}, {}) · Direção: {}",
            outcome.step.player_x, outcome.step.player_y, outcome.step.facing
        )
    } else {
        outcome.messages.join(" ")
    };

    let events_dto = map_grid_events(&outcome.step.events);
    let cockpit = build_cockpit_with_character(
        &state.db,
        &user.user_id,
        character.alive.then_some(&character),
    )
    .await?;

    Ok(Json(GridActionResponse {
        moved: Some(outcome.step.moved),
        turned: Some(outcome.step.turned),
        closed: None,
        events: Some(events_dto),
        message,
        cockpit,
    }))
}

pub async fn post_grid_interact(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<GridActionResponse>, ApiError> {
    let (mut character, mut account) =
        require_alive_character_and_account(&state.db, &user.user_id).await?;
    let acc_before = account.state.clone();
    let now = Utc::now();

    let mut outcome =
        apply_interact_grid(&mut character, &mut account.state, now).map_err(map_session_error)?;

    if !outcome.hero_died && !outcome.triggered_enemy_ids.is_empty() {
        if let Some(enemy_names) = start_battle_from_ids_on_character(
            &mut character,
            &outcome.triggered_enemy_ids,
            outcome.is_boss_lair,
            true,
        )
        .map_err(map_session_error)?
        {
            outcome
                .messages
                .push(format!("⚔️ Combate iniciado contra {enemy_names}!"));
        }
    } else if !outcome.hero_died && character.active_dungeon.is_none() {
        if let Some(dungeon_id) = &outcome.dungeon_entrance {
            match apply_start_dungeon_grid(&mut character, dungeon_id, now) {
                Ok(_) => {
                    let name = get_dungeon(dungeon_id)
                        .map(|d| d.display_name)
                        .unwrap_or(dungeon_id.as_str());
                    outcome
                        .messages
                        .push(format!("🏰 Entrou na dungeon {name}!"));
                }
                Err(err) => {
                    outcome.messages.push(format!("Entrada disponível: {err}"));
                }
            }
        }
    }

    let acc_dirty = account.state != acc_before;
    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;
    if acc_dirty {
        state
            .db
            .accounts()
            .save_checked(&mut account)
            .await
            .map_err(map_db_error)?;
    }

    let events_dto = map_grid_events(&outcome.step.events);
    let cockpit = build_cockpit_with_character(
        &state.db,
        &user.user_id,
        character.alive.then_some(&character),
    )
    .await?;

    Ok(Json(GridActionResponse {
        moved: None,
        turned: None,
        closed: None,
        events: Some(events_dto),
        message: outcome.messages.join(" "),
        cockpit,
    }))
}

pub async fn post_grid_dialogue(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<GridDialogueRequest>,
) -> Result<Json<GridActionResponse>, ApiError> {
    let (mut character, mut account) =
        require_alive_character_and_account(&state.db, &user.user_id).await?;
    let acc_before = account.state.clone();
    let now = Utc::now();

    let mut outcome =
        apply_choose_dialogue(&mut character, &mut account.state, &body.choice_id, now)
            .map_err(map_session_error)?;

    if let Some(enemy_id) = outcome.outcome.start_battle_enemy.clone() {
        if let Some(names) = start_battle_from_ids_on_character(
            &mut character,
            std::slice::from_ref(&enemy_id),
            get_enemy_by_id(&enemy_id).is_some_and(|e| e.boss.is_some()),
            true,
        )
        .map_err(map_session_error)?
        {
            outcome
                .messages
                .push(format!("⚔️ Combate iniciado contra {names}!"));
        }
    }

    let acc_dirty = account.state != acc_before;
    state
        .db
        .characters()
        .save_checked(&mut character)
        .await
        .map_err(map_db_error)?;
    if acc_dirty {
        state
            .db
            .accounts()
            .save_checked(&mut account)
            .await
            .map_err(map_db_error)?;
    }

    let message = if outcome.messages.is_empty() {
        "Diálogo atualizado.".to_string()
    } else {
        outcome.messages.join(" ")
    };

    let cockpit = build_cockpit_with_character(
        &state.db,
        &user.user_id,
        character.alive.then_some(&character),
    )
    .await?;

    Ok(Json(GridActionResponse {
        moved: None,
        turned: None,
        closed: Some(outcome.outcome.closed),
        events: None,
        message,
        cockpit,
    }))
}

pub async fn post_grid_camp(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<GridActionResponse>, ApiError> {
    let outcome = camp_grid(&state.db, &user.user_id)
        .await
        .map_err(map_session_error)?;
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(GridActionResponse {
        moved: None,
        turned: None,
        closed: None,
        events: None,
        message: outcome.message,
        cockpit,
    }))
}

pub async fn post_grid_wait(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<GridActionResponse>, ApiError> {
    let outcome = wait_grid(&state.db, &user.user_id)
        .await
        .map_err(map_session_error)?;
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(GridActionResponse {
        moved: None,
        turned: None,
        closed: None,
        events: None,
        message: outcome.message,
        cockpit,
    }))
}

pub async fn get_world_map(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<WorldMapResponse>, ApiError> {
    let (character, _) = require_alive_character_and_account(&state.db, &user.user_id).await?;
    let pl = character.pl;

    let regions = WorldRegion::LIST
        .iter()
        .copied()
        .map(|region| {
            let core_r = world_region_to_core(region);
            let data = region.data();
            let (cx, cy) = core_r.world_coords();
            let visited = character.visited_regions.contains(&region);
            let effective_price = if visited {
                data.after_travel_price
            } else {
                data.first_travel_price
            };
            let neighbors = region.neighbors();
            let faction = region_faction(core_r);

            WorldRegionNodeDto {
                key: format!("{region:?}"),
                display_name: region.to_string(),
                biome: core_r.biome().display_name().to_string(),
                biome_emoji: region.kind().emoji_str(),
                scene_asset_key: core_r.scene_asset_key(),
                recommended_pl: core_r.recommended_pl(),
                coords: [cx, cy],
                first_travel_price: data.first_travel_price,
                after_travel_price: data.after_travel_price,
                effective_price,
                visited,
                is_city: region.city().is_some(),
                is_current: region == character.region,
                faction: faction.map(|f| f.key()),
                faction_name: faction.map(|f| format!("{} {}", f.emoji(), f.display_name())),
                neighbors: RegionNeighborsDto {
                    up: neighbors.up.map(|r| r.to_string()),
                    down: neighbors.down.map(|r| r.to_string()),
                    left: neighbors.left.map(|r| r.to_string()),
                    right: neighbors.right.map(|r| r.to_string()),
                },
            }
        })
        .collect();

    Ok(Json(WorldMapResponse {
        current_region: character.region.to_string(),
        orbs: character.orbs,
        pl,
        regions,
    }))
}

pub async fn post_world_travel(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<TravelWorldRequest>,
) -> Result<Json<CharacterActionResult>, ApiError> {
    let target = parse_world_region_flexible(&body.region).ok_or_else(|| {
        ApiError::BadRequest(format!("Região `{}` não reconhecida.", body.region))
    })?;

    let outcome = travel_to_region(&state.db, &user.user_id, target)
        .await
        .map_err(map_session_error)?;

    let mut message = format!(
        "🧭 Viagem de {} para {} concluída (-{} ◎).",
        outcome.from_region, outcome.to_region, outcome.price_paid
    );
    if let Some(note) = outcome.idle_note {
        message.push_str(&format!(" {note}"));
    }

    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(CharacterActionResult { message, cockpit }))
}

pub async fn get_dungeons(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<DungeonsListResponse>, ApiError> {
    let (character, account) =
        require_alive_character_and_account(&state.db, &user.user_id).await?;
    let current_core = world_region_to_core(character.region);

    let active_dungeon = character.active_dungeon.as_ref().map(|run| {
        let display_name = get_dungeon(&run.dungeon_id)
            .map(|d| d.display_name.to_string())
            .unwrap_or_else(|| run.dungeon_id.clone());
        ActiveDungeonInfoDto {
            dungeon_id: run.dungeon_id.clone(),
            display_name,
            current_wave: (run.current_wave + 1).min(run.total_waves),
            total_waves: run.total_waves,
        }
    });

    let dungeons = ALL_DUNGEONS
        .iter()
        .map(|d| {
            let entry = account.state.bestiary.get(&dungeon_bestiary_key(d.id));
            let kills = entry.map(|e| e.kills).unwrap_or(0);
            DungeonDto {
                id: d.id,
                display_name: d.display_name,
                emoji: d.emoji,
                tier: d.tier,
                region: format!("{:?}", d.region),
                region_name: d.region.display_name(),
                recommended_pl: d.recommended_pl,
                ap_cost: d.ap_cost,
                anomaly: d.anomaly.display_name().to_string(),
                waves_count: d.waves.len(),
                cleared: kills > 0,
                kills,
                relic_boss_key: d.relic_boss_key,
                can_enter_here: current_core == d.region,
            }
        })
        .collect();

    Ok(Json(DungeonsListResponse {
        current_region: character.region.to_string(),
        action_points: character.action_points,
        active_dungeon,
        dungeons,
    }))
}

pub async fn post_dungeon_enter(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<EnterDungeonRequest>,
) -> Result<Json<CharacterActionResult>, ApiError> {
    let dungeon = find_dungeon_flexible(&body.dungeon_id).ok_or_else(|| {
        ApiError::NotFound(format!("Dungeon `{}` não encontrada.", body.dungeon_id))
    })?;

    let outcome = start_dungeon_grid(&state.db, &user.user_id, dungeon.id)
        .await
        .map_err(map_session_error)?;

    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(CharacterActionResult {
        message: format!(
            "🏰 Expedição iniciada em {} {} ({} ondas).",
            dungeon.emoji,
            dungeon.display_name,
            dungeon.waves.len()
        ),
        cockpit,
    }))
}

pub async fn post_dungeon_abandon(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<CharacterActionResult>, ApiError> {
    let outcome = abandon_dungeon_grid(&state.db, &user.user_id)
        .await
        .map_err(map_session_error)?;
    let name = get_dungeon(&outcome.abandoned.dungeon_id)
        .map(|d| d.display_name)
        .unwrap_or(outcome.abandoned.dungeon_id.as_str());
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(CharacterActionResult {
        message: format!("🚪 Expedição em {name} abandonada."),
        cockpit,
    }))
}
