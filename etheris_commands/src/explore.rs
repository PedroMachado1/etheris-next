use etheris_core::{
    first_person_corridor_slices, get_dungeon, render_ascii_minimap, ActiveGridSession,
    BattleSessionKind, GridMoveCommand, GridSessionMode, GridTileKind,
};
use etheris_database::{
    equipment_service::boss_kind_to_key,
    idle_service::core_region_to_world,
    session_service::{
        camp_grid, choose_dialogue, ensure_grid_session, interact_grid, start_dungeon_grid,
        step_grid, wait_grid, SessionError,
    },
};
use etheris_discord::twilight_model::{
    channel::{message::component::ButtonStyle, Message},
    user::User,
};
use etheris_framework::{util::make_multiple_rows, watcher::WatcherOptions};
use etheris_rpg::{data::enemies::get_enemy_by_id, start_pve_battle_from_enemies};
use rand::{rngs::StdRng, Rng, SeedableRng};

use crate::{
    battle_session_ui::run_pve_battle_panel,
    prelude::*,
    util::{
        acquire_component_action_lock, truncate_chars, try_acquire_session,
        SESSION_INACTIVITY_TIMEOUT,
    },
};

fn describe_corridor_ahead(grid: &ActiveGridSession) -> String {
    let slices = first_person_corridor_slices(grid, 2);
    if slices.is_empty() {
        return "Sem visão à frente.".to_string();
    }
    let mut parts = Vec::new();
    for s in slices {
        let walls = match (s.left_wall, s.right_wall) {
            (true, true) => "corredor fechado",
            (true, false) => "parede à esq.",
            (false, true) => "parede à dir.",
            (false, false) => "espaço aberto",
        };
        let poi = match (&s.poi_label, s.poi_consumed) {
            (Some(lbl), false) => format!(" — **{lbl}**"),
            (Some(lbl), true) => format!(" — *{lbl} (já explorado)*"),
            (None, _) => String::new(),
        };
        parts.push(format!(
            "`{}m`: **{}** ({walls}){poi}",
            s.depth,
            s.center_tile.display_name()
        ));
    }
    parts.join(" · ")
}

fn nearby_poi_info(grid: &ActiveGridSession) -> (Option<String>, Option<String>) {
    let px = grid.player_x;
    let py = grid.player_y;
    let (dx, dy) = grid.facing.delta();
    let fx = px as i32 + dx;
    let fy = py as i32 + dy;

    let current_poi = grid.poi_at(px, py);
    let front_poi = if fx >= 0 && fy >= 0 {
        grid.poi_at(fx as u8, fy as u8)
    } else {
        None
    };

    let poi_opt = current_poi.or(front_poi);
    let Some(poi) = poi_opt else {
        return (None, None);
    };
    let consumed = grid.is_poi_consumed(&poi.id);
    let pos_tag = if current_poi.is_some() {
        "Aqui"
    } else {
        "À frente"
    };
    let label = if consumed
        && matches!(
            poi.kind,
            GridTileKind::Chest
                | GridTileKind::Trap
                | GridTileKind::Encounter
                | GridTileKind::BossLair
        ) {
        format!("📍 {pos_tag}: *{} (já concluído)*", poi.label)
    } else {
        format!(
            "📍 {pos_tag}: **{}** ({})",
            poi.label,
            poi.kind.display_name()
        )
    };
    let dungeon_id = if poi.kind == GridTileKind::DungeonEntrance {
        poi.dungeon_id.clone()
    } else {
        None
    };
    (Some(label), dungeon_id)
}

fn build_grid_embed(
    author: &User,
    character: &CharacterModel,
    grid: &ActiveGridSession,
    notes: &[String],
) -> (EmbedBuilder, Option<String>) {
    let minimap = render_ascii_minimap(grid);
    let ahead = describe_corridor_ahead(grid);
    let (poi_line, nearby_dungeon) = nearby_poi_info(grid);

    let mode_title = match &grid.mode {
        GridSessionMode::Region(reg) => {
            let world_r = core_region_to_world(*reg);
            format!(
                "{} {} — Exploração em Grid",
                world_r.kind().emoji_str(),
                grid.title
            )
        }
        GridSessionMode::Dungeon(did) => {
            let emoji = get_dungeon(did).map(|d| d.emoji).unwrap_or("🏰");
            let wave_txt = character
                .active_dungeon
                .as_ref()
                .map(|r| format!(" (Onda {}/{})", r.current_wave + 1, r.total_waves))
                .unwrap_or_default();
            format!("{emoji} {}{wave_txt}", grid.title)
        }
    };

    let mut desc = Vec::new();
    if !notes.is_empty() {
        desc.push(notes.join("\n"));
        desc.push(String::new());
    }
    desc.push(format!("```\n{minimap}\n```"));
    desc.push(
        "`^ > v <` Você · `.` Piso · `#` Parede · `?` Névoa · `C` Baú · `F` Fogueira · `N` NPC · `E` Inimigo · `D` Dungeon · `B` Boss · `X` Saída".to_string(),
    );
    desc.push(format!(
        "🧭 **Posição:** `({}, {})` · **Direção:** `{}` · **Passos:** `{}`",
        grid.player_x,
        grid.player_y,
        grid.facing.display_name(),
        grid.steps_taken
    ));
    desc.push(format!("👁️ **À frente:** {ahead}"));
    if let Some(p) = poi_line {
        desc.push(p);
    }

    if let Some(dlg) = &grid.active_dialogue {
        let faction_tag = dlg
            .faction
            .map(|f| format!(" ({} {})", f.emoji(), f.display_name()))
            .unwrap_or_default();
        desc.push(format!(
            "\n💬 **{}{faction_tag}:**\n> *\"{}\"*",
            dlg.npc_name, dlg.text
        ));
    }

    let embed = EmbedBuilder::new_common()
        .set_color(Color::ORANGE)
        .set_author_to_user(author)
        .set_title(mode_title)
        .set_description(truncate_chars(&desc.join("\n"), 3800))
        .add_footer_text(format!(
            "Res {}/{} · Vit {}/{} · Éter {}/{} · Provisões {} · Orbs {} ◎ · Sincronizado Web↔Bot",
            character.stats.resistance.value,
            character.stats.resistance.max,
            character.stats.vitality.value,
            character.stats.vitality.max,
            character.stats.ether.value,
            character.stats.ether.max,
            character.provisions,
            character.orbs.to_readable_string()
        ));

    (embed, nearby_dungeon)
}

fn build_grid_components(
    grid: &ActiveGridSession,
    nearby_dungeon: Option<&str>,
) -> Vec<ActionRowBuilder> {
    if let Some(dlg) = &grid.active_dialogue {
        let mut buttons: Vec<ButtonBuilder> = dlg
            .choices
            .iter()
            .take(20)
            .map(|c| {
                ButtonBuilder::new()
                    .set_custom_id(format!("grid_dlg:{}", c.id))
                    .set_label(truncate_chars(&c.label, 78))
                    .set_style(if c.start_battle_enemy.is_some() {
                        ButtonStyle::Danger
                    } else {
                        ButtonStyle::Primary
                    })
            })
            .collect();
        buttons.push(
            ButtonBuilder::new()
                .set_custom_id("grid_refresh")
                .set_label("Atualizar")
                .set_emoji(Emoji::from_unicode("🔄"))
                .set_style(ButtonStyle::Secondary),
        );
        buttons.push(
            ButtonBuilder::new()
                .set_custom_id("grid_exit")
                .set_label("Sair")
                .set_emoji(Emoji::from_unicode("🚪"))
                .set_style(ButtonStyle::Secondary),
        );
        return make_multiple_rows(buttons);
    }

    let row1 = ActionRowBuilder::new().add_buttons(vec![
        ButtonBuilder::new()
            .set_custom_id("grid_turn_left")
            .set_label("↶")
            .set_style(ButtonStyle::Secondary),
        ButtonBuilder::new()
            .set_custom_id("grid_forward")
            .set_label("↑")
            .set_style(ButtonStyle::Primary),
        ButtonBuilder::new()
            .set_custom_id("grid_turn_right")
            .set_label("↷")
            .set_style(ButtonStyle::Secondary),
        ButtonBuilder::new()
            .set_custom_id("grid_interact")
            .set_label("Interagir")
            .set_emoji(Emoji::from_unicode("🖐️"))
            .set_style(ButtonStyle::Success),
    ]);

    let row2 = ActionRowBuilder::new().add_buttons(vec![
        ButtonBuilder::new()
            .set_custom_id("grid_strafe_left")
            .set_label("←")
            .set_style(ButtonStyle::Secondary),
        ButtonBuilder::new()
            .set_custom_id("grid_backward")
            .set_label("↓")
            .set_style(ButtonStyle::Primary),
        ButtonBuilder::new()
            .set_custom_id("grid_strafe_right")
            .set_label("→")
            .set_style(ButtonStyle::Secondary),
        ButtonBuilder::new()
            .set_custom_id("grid_camp")
            .set_label("Acampar")
            .set_emoji(Emoji::from_unicode("🏕️"))
            .set_style(ButtonStyle::Secondary),
        ButtonBuilder::new()
            .set_custom_id("grid_wait")
            .set_label("Esperar")
            .set_emoji(Emoji::from_unicode("⏳"))
            .set_style(ButtonStyle::Secondary),
    ]);

    let mut row3_buttons = Vec::new();
    if let Some(did) = nearby_dungeon {
        if !matches!(grid.mode, GridSessionMode::Dungeon(_)) {
            row3_buttons.push(
                ButtonBuilder::new()
                    .set_custom_id(format!("grid_enter_dungeon:{did}"))
                    .set_label("Entrar na Dungeon")
                    .set_emoji(Emoji::from_unicode("🏰"))
                    .set_style(ButtonStyle::Danger),
            );
        }
    }
    row3_buttons.push(
        ButtonBuilder::new()
            .set_custom_id("grid_refresh")
            .set_label("Atualizar")
            .set_emoji(Emoji::from_unicode("🔄"))
            .set_style(ButtonStyle::Secondary),
    );
    row3_buttons.push(
        ButtonBuilder::new()
            .set_custom_id("grid_exit")
            .set_label("Sair")
            .set_emoji(Emoji::from_unicode("🚪"))
            .set_style(ButtonStyle::Secondary),
    );

    let row3 = ActionRowBuilder::new().add_buttons(row3_buttons);
    vec![row1, row2, row3]
}

fn build_grid_response(
    author: &User,
    character: &CharacterModel,
    grid: &ActiveGridSession,
    notes: &[String],
) -> Response {
    let (embed, nearby_dungeon) = build_grid_embed(author, character, grid, notes);
    let rows = build_grid_components(grid, nearby_dungeon.as_deref());
    Response::from(embed).set_components(rows)
}

async fn trigger_grid_battle(
    ctx: &mut CommandContext,
    author: &User,
    character: &CharacterModel,
    enemy_ids: &[String],
    is_boss_lair: bool,
    panel_msg: &mut Message,
    is_initial_reply: &mut bool,
    intro_note: Option<&str>,
) -> anyhow::Result<bool> {
    let enemies: Vec<_> = enemy_ids
        .iter()
        .filter_map(|id| get_enemy_by_id(id))
        .collect();
    if enemies.is_empty() {
        return Ok(false);
    }

    let (kind, anomalies, barrier_override) = if let Some(run) =
        character.active_dungeon.as_ref().filter(|_| {
            character
                .active_grid
                .as_ref()
                .is_some_and(|g| matches!(g.mode, GridSessionMode::Dungeon(_)))
        }) {
        let dungeon_def = get_dungeon(&run.dungeon_id);
        let wave_index = if is_boss_lair {
            run.total_waves.saturating_sub(1)
        } else {
            run.current_wave.min(run.total_waves.saturating_sub(2))
        };
        let barrier = dungeon_def
            .and_then(|d| d.waves.get(wave_index))
            .map(|w| w.boss_barrier_override)
            .unwrap_or(0);
        let anoms = dungeon_def.map(|d| vec![d.anomaly]).unwrap_or_default();
        (
            BattleSessionKind::DungeonWave {
                dungeon_id: run.dungeon_id.clone(),
                wave_index,
                total_waves: run.total_waves,
            },
            anoms,
            barrier,
        )
    } else if is_boss_lair || enemies.iter().any(|e| e.boss.is_some()) {
        let boss_key = enemies
            .iter()
            .find_map(|e| e.boss.map(boss_kind_to_key))
            .unwrap_or(enemies[0].identifier);
        (
            BattleSessionKind::BossFight {
                boss_key: boss_key.to_string(),
            },
            vec![],
            0,
        )
    } else {
        (BattleSessionKind::WildEncounter, vec![], 0)
    };

    let seed = StdRng::from_entropy().gen::<u64>();
    start_pve_battle_from_enemies(
        &ctx.db(),
        &author.id.to_string(),
        kind,
        true,
        seed,
        anomalies,
        &enemies,
        barrier_override,
    )
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))?;

    let settlement =
        run_pve_battle_panel(ctx, author, panel_msg, is_initial_reply, intro_note).await?;
    let alive = ctx
        .db()
        .characters()
        .get_by_user(&author.id.to_string())
        .await?
        .is_some_and(|c| c.alive);
    if !alive || settlement.is_none() {
        return Ok(false);
    }

    Ok(true)
}

pub async fn run_grid_exploration_loop(
    mut ctx: CommandContext,
    author: User,
    mut panel_msg: Message,
    mut is_initial_reply: bool,
    initial_notes: Vec<String>,
) -> anyhow::Result<()> {
    let author_id = author.id;
    let user_id_str = author_id.to_string();
    let mut panel_owner_ctx = ctx.clone();
    let mut notes = initial_notes;

    let mut character = match ensure_grid_session(&ctx.db(), &user_id_str).await {
        Ok(ch) => ch,
        Err(err) => {
            panel_owner_ctx
                .update_panel_message(
                    &panel_msg,
                    is_initial_reply,
                    Response::new_user_reply(&author, format!("{err}"))
                        .add_emoji_prefix(emojis::ERROR)
                        .remove_all_components(),
                )
                .await
                .ok();
            return Ok(());
        }
    };

    if character.active_battle.is_some() {
        let should_continue = run_pve_battle_panel(
            &mut ctx,
            &author,
            &mut panel_msg,
            &mut is_initial_reply,
            Some("⚔️ Combate ativo retomado da sessão compartilhada!"),
        )
        .await?;
        panel_owner_ctx = ctx.clone();
        if should_continue.is_none() {
            return Ok(());
        }
        character = ensure_grid_session(&ctx.db(), &user_id_str).await?;
        if !character.alive {
            return Ok(());
        }
        notes = vec!["🗺️ De volta à exploração em grid!".to_string()];
    }

    if let Some(ref grid) = character.active_grid {
        panel_owner_ctx
            .update_panel_message(
                &panel_msg,
                is_initial_reply,
                build_grid_response(&author, &character, grid, &notes),
            )
            .await?;
    }

    loop {
        let Ok(Some(collected)) = ctx
            .watcher
            .await_single_component(
                panel_msg.id,
                move |interaction| interaction.author_id() == Some(author_id),
                WatcherOptions {
                    timeout: SESSION_INACTIVITY_TIMEOUT,
                },
            )
            .await
        else {
            let paused = EmbedBuilder::new_common()
                .set_color(Color::LIGHT_GRAY)
                .set_author_to_user(&author)
                .set_title("⏸️ Exploração em Grid Pausada")
                .set_description("Sessão pausada por inatividade. Sua posição e mapa seguem salvos e sincronizados com o Cockpit Web! Use `/explorar` para retomar.");
            panel_owner_ctx
                .update_panel_message(
                    &panel_msg,
                    is_initial_reply,
                    Response::from(paused).remove_all_components(),
                )
                .await
                .ok();
            break;
        };

        let data = collected.parse_message_component_data()?;
        let mut int_ctx = CommandContext::from_with_interaction(&ctx, Box::new(collected));

        let Some(click_lock) =
            acquire_component_action_lock(&mut int_ctx, &author, "explorar").await?
        else {
            continue;
        };

        let cid = data.custom_id.as_str();
        if cid == "grid_exit" {
            let closed = EmbedBuilder::new_common()
                .set_color(Color::ORANGE)
                .set_author_to_user(&author)
                .set_title("🚪 Exploração Encerrada")
                .set_description("Seu progresso no grid permanece salvo no MongoDB.");
            int_ctx
                .update_message(Response::from(closed).remove_all_components())
                .await
                .ok();
            drop(click_lock);
            break;
        }

        if cid == "grid_refresh" {
            match ensure_grid_session(&int_ctx.db(), &user_id_str).await {
                Ok(fresh) => {
                    character = fresh;
                    if character.active_battle.is_some() {
                        drop(click_lock);
                        ctx = int_ctx.clone();
                        is_initial_reply = true;
                        let settled = run_pve_battle_panel(
                            &mut ctx,
                            &author,
                            &mut panel_msg,
                            &mut is_initial_reply,
                            Some("⚔️ Combate ativo detectado na sessão Web/Discord!"),
                        )
                        .await?;
                        panel_owner_ctx = ctx.clone();
                        if settled.is_none() {
                            break;
                        }
                        character = ensure_grid_session(&ctx.db(), &user_id_str).await?;
                        if !character.alive {
                            break;
                        }
                        notes = vec!["🔄 Mapa atualizado pós-combate.".to_string()];
                        if let Some(ref grid) = character.active_grid {
                            panel_owner_ctx
                                .update_panel_message(
                                    &panel_msg,
                                    is_initial_reply,
                                    build_grid_response(&author, &character, grid, &notes),
                                )
                                .await?;
                        }
                        continue;
                    }
                    notes = vec!["🔄 Estado do grid sincronizado com o MongoDB.".to_string()];
                    if let Some(ref grid) = character.active_grid {
                        int_ctx
                            .update_message(build_grid_response(&author, &character, grid, &notes))
                            .await?;
                    }
                }
                Err(err) => {
                    int_ctx
                        .reply(
                            Response::new_user_reply(&author, format!("{err}"))
                                .add_emoji_prefix(emojis::ERROR)
                                .set_ephemeral(),
                        )
                        .await
                        .ok();
                }
            }
            ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            is_initial_reply = true;
            drop(click_lock);
            continue;
        }

        let move_cmd = match cid {
            "grid_turn_left" => Some(GridMoveCommand::TurnLeft),
            "grid_turn_right" => Some(GridMoveCommand::TurnRight),
            "grid_forward" => Some(GridMoveCommand::Forward),
            "grid_backward" => Some(GridMoveCommand::Backward),
            "grid_strafe_left" => Some(GridMoveCommand::StrafeLeft),
            "grid_strafe_right" => Some(GridMoveCommand::StrafeRight),
            _ => None,
        };

        if let Some(cmd) = move_cmd {
            let step_res = match step_grid(&int_ctx.db(), &user_id_str, cmd).await {
                Ok(out) => out,
                Err(SessionError::Conflict(_)) => {
                    step_grid(&int_ctx.db(), &user_id_str, cmd).await?
                }
                Err(SessionError::BattleInProgress) => {
                    drop(click_lock);
                    ctx = int_ctx.clone();
                    is_initial_reply = true;
                    let settled = run_pve_battle_panel(
                        &mut ctx,
                        &author,
                        &mut panel_msg,
                        &mut is_initial_reply,
                        Some("⚔️ Há um combate em andamento!"),
                    )
                    .await?;
                    panel_owner_ctx = ctx.clone();
                    if settled.is_none() {
                        break;
                    }
                    character = ensure_grid_session(&ctx.db(), &user_id_str).await?;
                    if let Some(ref grid) = character.active_grid {
                        panel_owner_ctx
                            .update_panel_message(
                                &panel_msg,
                                is_initial_reply,
                                build_grid_response(&author, &character, grid, &[]),
                            )
                            .await?;
                    }
                    continue;
                }
                Err(err) => {
                    notes = vec![format!("⚠️ {err}")];
                    if let Ok(fresh) = ensure_grid_session(&int_ctx.db(), &user_id_str).await {
                        character = fresh;
                        if let Some(ref grid) = character.active_grid {
                            int_ctx
                                .update_message(build_grid_response(
                                    &author, &character, grid, &notes,
                                ))
                                .await?;
                        }
                    }
                    ctx = int_ctx.clone();
                    panel_owner_ctx = int_ctx;
                    is_initial_reply = true;
                    drop(click_lock);
                    continue;
                }
            };

            character = step_res.character;
            notes = step_res.messages;

            if step_res.hero_died {
                let gen_txt = step_res
                    .death_report
                    .map(|d| {
                        format!(
                            "\n🧬 Geração atual: `#{}` (+{} pts de Linhagem).",
                            d.new_generation, d.points_awarded
                        )
                    })
                    .unwrap_or_default();
                let dead_embed = EmbedBuilder::new_common()
                    .set_color(Color::RED)
                    .set_author_to_user(&author)
                    .set_title("💀 Permadeath na Exploração")
                    .set_description(format!(
                        "{}{gen_txt}\nUse `/registrar` para iniciar sua próxima geração!",
                        notes.join("\n")
                    ));
                int_ctx
                    .update_message(Response::from(dead_embed).remove_all_components())
                    .await
                    .ok();
                drop(click_lock);
                break;
            }

            if !step_res.triggered_enemy_ids.is_empty() {
                drop(click_lock);
                ctx = int_ctx.clone();
                is_initial_reply = true;
                let intro = if notes.is_empty() {
                    None
                } else {
                    Some(notes.join("\n"))
                };
                let keep_going = trigger_grid_battle(
                    &mut ctx,
                    &author,
                    &character,
                    &step_res.triggered_enemy_ids,
                    step_res.is_boss_lair,
                    &mut panel_msg,
                    &mut is_initial_reply,
                    intro.as_deref(),
                )
                .await?;
                panel_owner_ctx = ctx.clone();
                if !keep_going {
                    break;
                }
                character = ensure_grid_session(&ctx.db(), &user_id_str).await?;
                notes = vec!["⚔️ Combate concluído! Continue sua exploração.".to_string()];
                if let Some(ref grid) = character.active_grid {
                    panel_owner_ctx
                        .update_panel_message(
                            &panel_msg,
                            is_initial_reply,
                            build_grid_response(&author, &character, grid, &notes),
                        )
                        .await?;
                }
                continue;
            }

            if let Some(ref grid) = character.active_grid {
                int_ctx
                    .update_message(build_grid_response(&author, &character, grid, &notes))
                    .await?;
            }
            ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            is_initial_reply = true;
            drop(click_lock);
            continue;
        }

        if cid == "grid_interact" {
            let res = match interact_grid(&int_ctx.db(), &user_id_str).await {
                Ok(out) => out,
                Err(SessionError::Conflict(_)) => {
                    interact_grid(&int_ctx.db(), &user_id_str).await?
                }
                Err(err) => {
                    notes = vec![format!("⚠️ {err}")];
                    if let Some(ref grid) = character.active_grid {
                        int_ctx
                            .update_message(build_grid_response(&author, &character, grid, &notes))
                            .await?;
                    }
                    ctx = int_ctx.clone();
                    panel_owner_ctx = int_ctx;
                    is_initial_reply = true;
                    drop(click_lock);
                    continue;
                }
            };
            character = res.character;
            notes = res.messages;

            if !res.triggered_enemy_ids.is_empty() {
                drop(click_lock);
                ctx = int_ctx.clone();
                is_initial_reply = true;
                let intro = notes.join("\n");
                let keep_going = trigger_grid_battle(
                    &mut ctx,
                    &author,
                    &character,
                    &res.triggered_enemy_ids,
                    res.is_boss_lair,
                    &mut panel_msg,
                    &mut is_initial_reply,
                    Some(&intro),
                )
                .await?;
                panel_owner_ctx = ctx.clone();
                if !keep_going {
                    break;
                }
                character = ensure_grid_session(&ctx.db(), &user_id_str).await?;
                notes = vec!["⚔️ Combate concluído!".to_string()];
                if let Some(ref grid) = character.active_grid {
                    panel_owner_ctx
                        .update_panel_message(
                            &panel_msg,
                            is_initial_reply,
                            build_grid_response(&author, &character, grid, &notes),
                        )
                        .await?;
                }
                continue;
            }

            if let Some(ref grid) = character.active_grid {
                int_ctx
                    .update_message(build_grid_response(&author, &character, grid, &notes))
                    .await?;
            }
            ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            is_initial_reply = true;
            drop(click_lock);
            continue;
        }

        if let Some(choice_id) = cid.strip_prefix("grid_dlg:") {
            let res = match choose_dialogue(&int_ctx.db(), &user_id_str, choice_id).await {
                Ok(out) => out,
                Err(err) => {
                    notes = vec![format!("⚠️ {err}")];
                    if let Ok(fresh) = ensure_grid_session(&int_ctx.db(), &user_id_str).await {
                        character = fresh;
                    }
                    if let Some(ref grid) = character.active_grid {
                        int_ctx
                            .update_message(build_grid_response(&author, &character, grid, &notes))
                            .await?;
                    }
                    ctx = int_ctx.clone();
                    panel_owner_ctx = int_ctx;
                    is_initial_reply = true;
                    drop(click_lock);
                    continue;
                }
            };
            character = res.character;
            notes = res.messages;
            if let Some(enemy_id) = res.outcome.start_battle_enemy {
                drop(click_lock);
                ctx = int_ctx.clone();
                is_initial_reply = true;
                let intro = if notes.is_empty() {
                    "⚔️ O diálogo terminou em combate!".to_string()
                } else {
                    notes.join("\n")
                };
                let keep_going = trigger_grid_battle(
                    &mut ctx,
                    &author,
                    &character,
                    &[enemy_id],
                    false,
                    &mut panel_msg,
                    &mut is_initial_reply,
                    Some(&intro),
                )
                .await?;
                panel_owner_ctx = ctx.clone();
                if !keep_going {
                    break;
                }
                character = ensure_grid_session(&ctx.db(), &user_id_str).await?;
                notes = vec!["⚔️ Combate de diálogo encerrado!".to_string()];
                if let Some(ref grid) = character.active_grid {
                    panel_owner_ctx
                        .update_panel_message(
                            &panel_msg,
                            is_initial_reply,
                            build_grid_response(&author, &character, grid, &notes),
                        )
                        .await?;
                }
                continue;
            }
            if let Some(ref grid) = character.active_grid {
                int_ctx
                    .update_message(build_grid_response(&author, &character, grid, &notes))
                    .await?;
            }
            ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            is_initial_reply = true;
            drop(click_lock);
            continue;
        }

        if cid == "grid_camp" {
            match camp_grid(&int_ctx.db(), &user_id_str).await {
                Ok(out) => {
                    character = out.character;
                    notes = vec![out.message];
                }
                Err(err) => {
                    notes = vec![format!("⚠️ {err}")];
                }
            }
            if let Some(ref grid) = character.active_grid {
                int_ctx
                    .update_message(build_grid_response(&author, &character, grid, &notes))
                    .await?;
            }
            ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            is_initial_reply = true;
            drop(click_lock);
            continue;
        }

        if cid == "grid_wait" {
            match wait_grid(&int_ctx.db(), &user_id_str).await {
                Ok(out) => {
                    character = out.character;
                    notes = vec![out.message];
                }
                Err(err) => {
                    notes = vec![format!("⚠️ {err}")];
                }
            }
            if let Some(ref grid) = character.active_grid {
                int_ctx
                    .update_message(build_grid_response(&author, &character, grid, &notes))
                    .await?;
            }
            ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            is_initial_reply = true;
            drop(click_lock);
            continue;
        }

        if let Some(dungeon_id) = cid.strip_prefix("grid_enter_dungeon:") {
            match start_dungeon_grid(&int_ctx.db(), &user_id_str, dungeon_id).await {
                Ok(out) => {
                    character = out.character;
                    let d_name = get_dungeon(&out.run.dungeon_id)
                        .map(|d| d.display_name)
                        .unwrap_or(&out.run.dungeon_id);
                    notes = vec![format!(
                        "🏰 Você adentrou **{d_name}** (`{}` ondas)!",
                        out.run.total_waves
                    )];
                }
                Err(err) => {
                    notes = vec![format!("⚠️ {err}")];
                }
            }
            if let Some(ref grid) = character.active_grid {
                int_ctx
                    .update_message(build_grid_response(&author, &character, grid, &notes))
                    .await?;
            }
            ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            is_initial_reply = true;
            drop(click_lock);
            continue;
        }

        drop(click_lock);
    }

    Ok(())
}

#[command("Explore o mapa em grid da sua região ou dungeon em sincronia com o Cockpit Web!")]
#[name("explorar")]
#[character_required(true)]
pub async fn explore(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let author_id = author.id;

    let Some(session_guard) = try_acquire_session("explorar", author_id) else {
        ctx.send(
            Response::new_user_reply(
                &author,
                "você já está explorando! Finalize ou saia da exploração antes de usar esse comando novamente.",
            )
            .add_emoji_prefix(emojis::ERROR)
            .set_ephemeral(),
        )
        .await?;
        return Ok(());
    };

    let character = match ensure_grid_session(&ctx.db(), &author_id.to_string()).await {
        Ok(ch) => ch,
        Err(err) => {
            ctx.reply(
                Response::new_user_reply(&author, format!("{err}"))
                    .add_emoji_prefix(emojis::ERROR)
                    .set_ephemeral(),
            )
            .await?;
            return Ok(());
        }
    };

    let initial_response = if let Some(ref grid) = character.active_grid {
        build_grid_response(&author, &character, grid, &[])
    } else {
        Response::new_user_reply(&author, "carregando grid de exploração...")
    };

    let panel_msg = ctx.send(initial_response).await?;

    tokio::spawn(async move {
        let _session = session_guard;
        if let Err(err) = run_grid_exploration_loop(ctx, author, panel_msg, true, Vec::new()).await
        {
            tracing::warn!(
                user_id = %author_id,
                error = %err,
                "Failed to handle grid exploration session"
            );
        }
    });

    Ok(())
}
