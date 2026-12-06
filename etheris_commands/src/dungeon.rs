use etheris_core::{
    dungeon_bestiary_key, find_dungeon_flexible, get_dungeon, BattleSessionKind,
    BattleSessionStatus, ALL_DUNGEONS,
};
use etheris_data::items;
use etheris_database::{
    combat_v2_service::rest_at_dungeon_checkpoint,
    common::ConcurrencyConflictError,
    session_service::{abandon_dungeon_grid, start_dungeon_grid, SessionError},
};
use etheris_discord::twilight_model::{
    channel::{message::component::ButtonStyle, Message},
    user::User,
};
use etheris_framework::watcher::WatcherOptions;
use etheris_rpg::{data::enemies::get_enemy_by_id, start_pve_battle_from_enemies};
use rand::{rngs::StdRng, Rng, SeedableRng};

use crate::{
    battle_session_ui::run_pve_battle_panel,
    explore::run_grid_exploration_loop,
    prelude::*,
    util::{acquire_component_action_lock, try_acquire_session, SESSION_INACTIVITY_TIMEOUT},
};

fn build_dungeon_hub_rows(rest_used: bool, disabled_all: bool) -> Vec<ActionRowBuilder> {
    vec![
        ActionRowBuilder::new()
            .add_button(
                ButtonBuilder::new()
                    .set_custom_id("dungeon_next_wave")
                    .set_label("Batalhar Onda Atual")
                    .set_emoji(Emoji::from_unicode("⚔️"))
                    .set_style(ButtonStyle::Success)
                    .set_disabled(disabled_all),
            )
            .add_button(
                ButtonBuilder::new()
                    .set_custom_id("dungeon_open_grid")
                    .set_label("Explorar Grid (D-Pad)")
                    .set_emoji(Emoji::from_unicode("🗺️"))
                    .set_style(ButtonStyle::Primary)
                    .set_disabled(disabled_all),
            )
            .add_button(
                ButtonBuilder::new()
                    .set_custom_id("dungeon_rest")
                    .set_label("Descansar (+35% Res / +40% Éter)")
                    .set_emoji(Emoji::from_unicode("🏕️"))
                    .set_style(ButtonStyle::Secondary)
                    .set_disabled(disabled_all || rest_used),
            ),
        ActionRowBuilder::new()
            .add_button(
                ButtonBuilder::new()
                    .set_custom_id("dungeon_pause")
                    .set_label("Pausar Expedição")
                    .set_emoji(Emoji::from_unicode("🚪"))
                    .set_style(ButtonStyle::Secondary)
                    .set_disabled(disabled_all),
            )
            .add_button(
                ButtonBuilder::new()
                    .set_custom_id("dungeon_abandon")
                    .set_label("Abandonar")
                    .set_emoji(Emoji::from_unicode("🗑️"))
                    .set_style(ButtonStyle::Danger)
                    .set_disabled(disabled_all),
            ),
    ]
}

fn build_dungeon_hub_embed(author: &User, ch: &CharacterModel, note: &str) -> EmbedBuilder {
    let Some(run) = ch.active_dungeon.as_ref() else {
        return EmbedBuilder::new_common()
            .set_color(Color::LIGHT_GRAY)
            .set_author_to_user(author)
            .set_title("🏰 Expedição Finalizada")
            .set_description("Nenhuma dungeon ativa no momento.");
    };
    let dungeon_def = get_dungeon(&run.dungeon_id);
    let d_emoji = dungeon_def.map(|d| d.emoji).unwrap_or("🏰");
    let d_name = dungeon_def
        .map(|d| d.display_name)
        .unwrap_or(&run.dungeon_id);
    let wave_idx = run.current_wave.min(run.total_waves.saturating_sub(1));
    let wave_name = dungeon_def
        .and_then(|d| d.waves.get(wave_idx))
        .map(|w| w.name)
        .unwrap_or("Onda");
    let anomaly_line = dungeon_def
        .map(|d| format!("⚠️ **Anomalia:** {}", d.anomaly))
        .unwrap_or_default();

    let note_prefix = if note.trim().is_empty() {
        String::new()
    } else {
        format!("{}\n\n", note.trim())
    };

    EmbedBuilder::new_common()
        .set_color(Color::CYAN)
        .set_author_to_user(author)
        .set_title(format!(
            "{d_emoji} {d_name} — Onda {}/{}",
            wave_idx + 1,
            run.total_waves
        ))
        .set_description(format!(
            "{note_prefix}**Próxima Onda:** {wave_name}\n{anomaly_line}\n\n{} **Res:** `{}/{}` · {} **Vit:** `{}/{}` · {} **Éter:** `{}/{}` · 🎒 **Provisões:** `{}`",
            emojis::RESISTANCE,
            ch.stats.resistance.value,
            ch.stats.resistance.max,
            emojis::VITALITY,
            ch.stats.vitality.value,
            ch.stats.vitality.max,
            emojis::ETHER,
            ch.stats.ether.value,
            ch.stats.ether.max,
            ch.provisions
        ))
        .add_footer_text("Explore o grid passo a passo, avance direto para o combate ou sincronize no Web Cockpit!")
}

#[command("Entre nas 7 Dungeons multi-ondas com Grid, Anomalias, Bosses e Baús de Relíquias!")]
#[name("dungeon")]
#[character_required(true)]
pub async fn dungeon(
    mut ctx: CommandContext,
    #[rename("acao")]
    #[description("Ação: listar (padrão), entrar, explorar, avancar, descansar, abandonar")]
    action: Option<String>,
    #[rename("alvo")]
    #[description("Nome ou ID da Dungeon para entrar (veja em /dungeon acao:listar)")]
    target: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let mut character = parse_user_character!(ctx, author);

    let raw_action = action
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("listar");
    let norm = clear_string(raw_action);

    let (resolved_mode, resolved_target) = if matches!(
        norm.as_str(),
        "listar" | "lista" | "status" | "ver"
    ) {
        ("listar", target)
    } else if matches!(
        norm.as_str(),
        "entrar" | "iniciar" | "avancar" | "continuar" | "jogar" | "enter"
    ) {
        ("entrar", target)
    } else if matches!(norm.as_str(), "explorar" | "grid" | "mapa") {
        ("explorar", target)
    } else if matches!(norm.as_str(), "descansar" | "rest" | "fogueira") {
        ("descansar", target)
    } else if matches!(norm.as_str(), "abandonar" | "sair" | "desistir") {
        ("abandonar", target)
    } else if target.is_none() && find_dungeon_flexible(raw_action).is_some() {
        ("entrar", Some(raw_action.to_string()))
    } else {
        ctx.reply(
            Response::new_user_reply(
                &author,
                format!("ação `{raw_action}` não reconhecida. Use `listar`, `entrar`, `explorar`, `avancar`, `descansar` ou `abandonar`."),
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    };

    if resolved_mode == "listar" {
        let account = ctx
            .db()
            .accounts()
            .get_or_create_by_user(&author.id.to_string())
            .await?;

        let mut embed = EmbedBuilder::new_common()
            .set_color(Color::ORANGE)
            .set_author_to_user(&author)
            .set_title(format!("🏰 Dungeons de Etheris ({} Tiers)", ALL_DUNGEONS.len()))
            .set_description(
                "Enfrente ondas consecutivas ou explore os corredores em Grid 3D/ASCII sincronizados com o Web Cockpit. Concluir uma Dungeon 1x manualmente desbloqueia seu **Auto-Farm**!",
            )
            .add_footer_text("Use /dungeon acao:entrar alvo:<nome> (ou /dungeon acao:explorar alvo:<nome>)");

        if let Some(run) = &character.active_dungeon {
            let d_name = get_dungeon(&run.dungeon_id)
                .map(|d| format!("{} {}", d.emoji, d.display_name))
                .unwrap_or_else(|| run.dungeon_id.clone());
            embed = embed.add_not_inlined_field(
                "Expedição Ativa",
                format!(
                    "**{d_name}** — Onda `{}/{}`\nUse `/dungeon acao:avancar` (ou `/explorar`) para continuar ou `/dungeon acao:abandonar` para sair.",
                    run.current_wave + 1,
                    run.total_waves
                ),
            );
        }

        for d in ALL_DUNGEONS {
            let key = dungeon_bestiary_key(d.id);
            let unlocked = account
                .state
                .bestiary
                .get(&key)
                .is_some_and(|e| e.auto_farm_unlocked);
            let prot = d
                .anomaly
                .protection_item_id()
                .and_then(items::get_item)
                .map(|i| format!(" · Proteção: {} {}", i.emoji, i.display_name))
                .unwrap_or_default();

            embed = embed.add_not_inlined_field(
                format!(
                    "{} {} (Tier {} · `{}`)",
                    d.emoji, d.display_name, d.tier, d.id
                ),
                format!(
                    "🌊 `{}` ondas · 📍 `{}` · ⚡ `{}` PL rec. · ⚾ `{} PA`\n⚠️ **Anomalia:** {}{}\n🎁 **Baú:** `{}-{} ◎` · `{}-{} XP` · Auto-Farm: {}",
                    d.waves.len(),
                    d.region.display_name(),
                    d.recommended_pl,
                    d.ap_cost,
                    d.anomaly,
                    prot,
                    d.chest_orbs.0,
                    d.chest_orbs.1,
                    d.chest_xp.0,
                    d.chest_xp.1,
                    if unlocked { "✅ Desbloqueado" } else { "🔒 Vença 1x" }
                ),
            );
        }

        ctx.reply(Response::from(embed)).await?;
        return Ok(());
    }

    if resolved_mode == "descansar" {
        match rest_at_dungeon_checkpoint(&mut character) {
            Ok(rest) => {
                if let Err(err) = ctx.db().characters().save_checked(&mut character).await {
                    let msg = if err.downcast_ref::<ConcurrencyConflictError>().is_some() {
                        "Conflito de concorrência ao descansar. Tente novamente!".to_string()
                    } else {
                        format!("{err}")
                    };
                    ctx.reply(
                        Response::new_user_reply(&author, msg).add_emoji_prefix(emojis::ERROR),
                    )
                    .await?;
                    return Ok(());
                }
                ctx.reply(
                    Response::new_user_reply(
                        &author,
                        format!(
                            "você descansou no Checkpoint da Dungeon! Restaurado: `+{} Resistência`, `+{} Éter`.",
                            rest.resistance_healed, rest.ether_healed
                        ),
                    )
                    .add_emoji_prefix("🏕️"),
                )
                .await?;
            }
            Err(err) => {
                ctx.reply(
                    Response::new_user_reply(&author, format!("{err}"))
                        .add_emoji_prefix(emojis::ERROR),
                )
                .await?;
            }
        }
        return Ok(());
    }

    if resolved_mode == "abandonar" {
        match abandon_dungeon_grid(&ctx.db(), &author.id.to_string()).await {
            Ok(outcome) => {
                let d_name = get_dungeon(&outcome.abandoned.dungeon_id)
                    .map(|d| d.display_name)
                    .unwrap_or(&outcome.abandoned.dungeon_id);
                ctx.reply(
                    Response::new_user_reply(
                        &author,
                        format!(
                            "você abandonou a expedição em **{d_name}** e retornou ao grid da região."
                        ),
                    )
                    .add_emoji_prefix("🚪"),
                )
                .await?;
            }
            Err(err) => {
                ctx.reply(
                    Response::new_user_reply(&author, format!("{err}"))
                        .add_emoji_prefix(emojis::ERROR),
                )
                .await?;
            }
        }
        return Ok(());
    }

    let Some(session_guard) = try_acquire_session("dungeon", author.id) else {
        ctx.reply(
            Response::new_user_reply(
                &author,
                "você já está com uma sessão de Dungeon aberta! Conclua ou pause antes.",
            )
            .add_emoji_prefix(emojis::ERROR)
            .set_ephemeral(),
        )
        .await?;
        return Ok(());
    };

    let mut intro_note = String::new();
    if character.active_dungeon.is_none() && character.active_battle.is_none() {
        let Some(query) = resolved_target else {
            let valid = ALL_DUNGEONS
                .iter()
                .map(|d| format!("{} `{}`", d.emoji, d.display_name))
                .collect::<Vec<_>>()
                .join(", ");
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!("informe em **alvo** qual Dungeon deseja iniciar!\nDungeons: {valid}"),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        let Some(def) = find_dungeon_flexible(&query) else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!("Dungeon `{query}` não encontrada. Veja as 7 opções em `/dungeon`."),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        match start_dungeon_grid(&ctx.db(), &author.id.to_string(), def.id).await {
            Ok(outcome) => {
                character = outcome.character;
                intro_note = format!(
                    "🏰 Expedição iniciada em {} **{}** (`{}` ondas · Grid sincronizado com Web)!",
                    def.emoji,
                    def.display_name,
                    def.waves.len()
                );
            }
            Err(err) => {
                ctx.reply(
                    Response::new_user_reply(&author, format!("{err}"))
                        .add_emoji_prefix(emojis::ERROR),
                )
                .await?;
                return Ok(());
            }
        }
    }

    let open_grid_directly = resolved_mode == "explorar";

    let initial_resp = if character.active_battle.is_some() {
        Response::new_user_reply(&author, "retomando combate ativo da Dungeon...")
            .add_emoji_prefix("⚔️")
    } else if open_grid_directly {
        Response::new_user_reply(&author, "abrindo grid exploratório da Dungeon...")
            .add_emoji_prefix("🗺️")
    } else {
        let rest_used = character
            .active_dungeon
            .as_ref()
            .is_some_and(|r| r.rest_used_on_wave);
        Response::from(build_dungeon_hub_embed(&author, &character, &intro_note))
            .set_components(build_dungeon_hub_rows(rest_used, false))
    };

    let mut panel_msg = ctx.send(initial_resp).await?;

    tokio::spawn(async move {
        let _session = session_guard;
        if let Err(err) =
            run_dungeon_session(ctx, author, &mut panel_msg, open_grid_directly, intro_note).await
        {
            tracing::warn!(error = %err, "Failed to handle dungeon session");
        }
    });

    Ok(())
}

async fn run_dungeon_session(
    mut ctx: CommandContext,
    author: User,
    panel_msg: &mut Message,
    open_grid_directly: bool,
    mut note: String,
) -> anyhow::Result<()> {
    let author_id = author.id;
    let user_id_str = author_id.to_string();
    let mut panel_owner_ctx = ctx.clone();
    let mut is_initial_reply = true;

    let Some(mut character) = ctx.db().characters().get_by_user(&user_id_str).await? else {
        return Ok(());
    };

    if character.active_battle.is_some() {
        let settlement = run_pve_battle_panel(
            &mut ctx,
            &author,
            panel_msg,
            &mut is_initial_reply,
            Some("⚔️ Combate ativo da Dungeon retomado!"),
        )
        .await?;
        panel_owner_ctx = ctx.clone();
        if settlement.is_none() {
            return Ok(());
        }
        let Some(reloaded) = ctx.db().characters().get_by_user(&user_id_str).await? else {
            return Ok(());
        };
        character = reloaded;
        if !character.alive || character.active_dungeon.is_none() {
            return Ok(());
        }
        note = "✅ Onda vencida! Escolha seu próximo passo na Dungeon:".to_string();
    }

    if open_grid_directly {
        let notes = if note.is_empty() { vec![] } else { vec![note] };
        run_grid_exploration_loop(ctx, author, panel_msg.clone(), is_initial_reply, notes).await?;
        return Ok(());
    }

    loop {
        let Some(run) = character.active_dungeon.clone() else {
            break;
        };
        let rest_used = run.rest_used_on_wave;

        panel_owner_ctx
            .update_panel_message(
                panel_msg,
                is_initial_reply,
                Response::from(build_dungeon_hub_embed(&author, &character, &note))
                    .set_components(build_dungeon_hub_rows(rest_used, false)),
            )
            .await?;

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
            panel_owner_ctx
                .update_panel_message(
                    panel_msg,
                    is_initial_reply,
                    Response::from(build_dungeon_hub_embed(
                        &author,
                        &character,
                        "⏸️ **Expedição pausada por tempo esgotado.** Retome com `/dungeon acao:avancar` ou no Web Cockpit.",
                    ))
                    .set_components(build_dungeon_hub_rows(rest_used, true)),
                )
                .await
                .ok();
            break;
        };

        let data = collected.parse_message_component_data()?;
        let mut int_ctx = CommandContext::from_with_interaction(&ctx, Box::new(collected));

        let Some(click_lock) =
            acquire_component_action_lock(&mut int_ctx, &author, "dungeon").await?
        else {
            continue;
        };

        let Some(mut fresh_char) = int_ctx.db().characters().get_by_user(&user_id_str).await?
        else {
            drop(click_lock);
            break;
        };

        if fresh_char.active_battle.is_some() {
            drop(click_lock);
            ctx = int_ctx.clone();
            is_initial_reply = true;
            let settlement = run_pve_battle_panel(
                &mut ctx,
                &author,
                panel_msg,
                &mut is_initial_reply,
                Some("⚔️ Retomando combate ativo da Dungeon!"),
            )
            .await?;
            panel_owner_ctx = ctx.clone();
            if settlement.is_none() {
                break;
            }
            let Some(reloaded) = ctx.db().characters().get_by_user(&user_id_str).await? else {
                break;
            };
            character = reloaded;
            if !character.alive || character.active_dungeon.is_none() {
                break;
            }
            note = "✅ Combate resolvido!".to_string();
            continue;
        }

        match data.custom_id.as_str() {
            "dungeon_open_grid" => {
                drop(click_lock);
                run_grid_exploration_loop(
                    int_ctx,
                    author,
                    panel_msg.clone(),
                    true,
                    vec![
                        "🗺️ Explorando os corredores da Dungeon (Web↔Bot sincronizados)."
                            .to_string(),
                    ],
                )
                .await?;
                break;
            }
            "dungeon_rest" => {
                match rest_at_dungeon_checkpoint(&mut fresh_char) {
                    Ok(rest) => {
                        match int_ctx
                            .db()
                            .characters()
                            .save_checked(&mut fresh_char)
                            .await
                        {
                            Ok(()) => {
                                character = fresh_char;
                                note = format!(
                                    "🏕️ **Descanso concluído:** `+{} Resistência`, `+{} Éter`!",
                                    rest.resistance_healed, rest.ether_healed
                                );
                            }
                            Err(err) => {
                                note = format!("⚠️ Conflito ao descansar: {err}");
                                character = fresh_char;
                            }
                        }
                    }
                    Err(err) => {
                        character = fresh_char;
                        note = format!("⚠️ {err}");
                    }
                }
                ctx = int_ctx.clone();
                panel_owner_ctx = int_ctx;
                is_initial_reply = true;
                drop(click_lock);
            }
            "dungeon_abandon" => {
                let msg = match abandon_dungeon_grid(&int_ctx.db(), &user_id_str).await {
                    Ok(out) => {
                        let d_name = get_dungeon(&out.abandoned.dungeon_id)
                            .map(|d| d.display_name)
                            .unwrap_or(&out.abandoned.dungeon_id);
                        format!("🗑️ Expedição em **{d_name}** abandonada.")
                    }
                    Err(err) => format!("⚠️ {err}"),
                };
                int_ctx
                    .update_message(Response::new_user_reply(&author, msg).remove_all_components())
                    .await
                    .ok();
                drop(click_lock);
                break;
            }
            "dungeon_next_wave" => {
                let Some(active_run) = fresh_char.active_dungeon.clone() else {
                    drop(click_lock);
                    break;
                };
                let Some(dungeon_def) = get_dungeon(&active_run.dungeon_id) else {
                    drop(click_lock);
                    break;
                };
                if active_run.current_wave >= dungeon_def.waves.len() {
                    drop(click_lock);
                    break;
                }
                let wave = &dungeon_def.waves[active_run.current_wave];
                let enemies: Vec<_> = wave
                    .enemy_ids
                    .iter()
                    .filter_map(|id| get_enemy_by_id(id))
                    .collect();
                if enemies.is_empty() {
                    int_ctx
                        .update_message(
                            Response::new_user_reply(
                                &author,
                                "erro ao carregar inimigos desta onda de Dungeon.",
                            )
                            .add_emoji_prefix(emojis::ERROR)
                            .remove_all_components(),
                        )
                        .await
                        .ok();
                    drop(click_lock);
                    break;
                }

                let seed = StdRng::from_entropy().gen::<u64>();
                let kind = BattleSessionKind::DungeonWave {
                    dungeon_id: active_run.dungeon_id.clone(),
                    wave_index: active_run.current_wave,
                    total_waves: active_run.total_waves,
                };
                match start_pve_battle_from_enemies(
                    &int_ctx.db(),
                    &user_id_str,
                    kind,
                    true,
                    seed,
                    vec![dungeon_def.anomaly],
                    &enemies,
                    wave.boss_barrier_override,
                )
                .await
                {
                    Ok(_) => {
                        drop(click_lock);
                        ctx = int_ctx.clone();
                        is_initial_reply = true;
                        let intro = format!(
                            "{} **{}** — Onda `{}/{}`: **{}**",
                            dungeon_def.emoji,
                            dungeon_def.display_name,
                            active_run.current_wave + 1,
                            active_run.total_waves,
                            wave.name
                        );
                        let settlement = run_pve_battle_panel(
                            &mut ctx,
                            &author,
                            panel_msg,
                            &mut is_initial_reply,
                            Some(&intro),
                        )
                        .await?;
                        let Some(outcome) = settlement else {
                            break;
                        };
                        let Some(reloaded) =
                            ctx.db().characters().get_by_user(&user_id_str).await?
                        else {
                            break;
                        };
                        character = reloaded;

                        if !character.alive
                            || outcome.status == BattleSessionStatus::DefeatHeroPermadeath
                            || outcome.dungeon_chest.is_some()
                            || character.active_dungeon.is_none()
                        {
                            break;
                        }

                        if outcome.status == BattleSessionStatus::Fled {
                            note = "🏃 Você recuou da onda! Descanse, explore ou tente novamente."
                                .to_string();
                        } else {
                            note = format!(
                                "🔥 Onda `{}` vencida! Prepare-se para a próxima onda.",
                                active_run.current_wave + 1
                            );
                        }
                        // Send a fresh follow-up checkpoint hub since the battle message was finalized with victory/flee summary
                        let rest_now = character
                            .active_dungeon
                            .as_ref()
                            .is_some_and(|r| r.rest_used_on_wave);
                        *panel_msg = ctx
                            .send(
                                Response::from(build_dungeon_hub_embed(&author, &character, &note))
                                    .set_components(build_dungeon_hub_rows(rest_now, false)),
                            )
                            .await?;
                        panel_owner_ctx = ctx.clone();
                        is_initial_reply = false;
                    }
                    Err(SessionError::BattleInProgress) => {
                        drop(click_lock);
                        ctx = int_ctx.clone();
                        is_initial_reply = true;
                        let _ = run_pve_battle_panel(
                            &mut ctx,
                            &author,
                            panel_msg,
                            &mut is_initial_reply,
                            Some("⚔️ Combate já em andamento!"),
                        )
                        .await?;
                        break;
                    }
                    Err(err) => {
                        character = fresh_char;
                        note = format!("⚠️ {err}");
                        ctx = int_ctx.clone();
                        panel_owner_ctx = int_ctx;
                        is_initial_reply = true;
                        drop(click_lock);
                    }
                }
            }
            _ => {
                int_ctx
                    .update_message(
                        Response::from(build_dungeon_hub_embed(
                            &author,
                            &fresh_char,
                            "🚪 **Expedição pausada.** Use `/dungeon acao:avancar` ou o Cockpit Web quando quiser continuar!",
                        ))
                        .set_components(build_dungeon_hub_rows(rest_used, true)),
                    )
                    .await
                    .ok();
                drop(click_lock);
                break;
            }
        }
    }

    Ok(())
}
