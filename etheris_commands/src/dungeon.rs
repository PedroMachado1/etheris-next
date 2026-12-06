use std::time::Duration;

use chrono::Utc;
use etheris_core::{dungeon_bestiary_key, find_dungeon_flexible, get_dungeon, ALL_DUNGEONS};
use etheris_data::items;
use etheris_database::{
    combat_v2_service::{
        abandon_character_dungeon, claim_dungeon_chest, rest_at_dungeon_checkpoint,
        start_character_dungeon,
    },
    idle_service::core_region_to_world,
};
use etheris_discord::twilight_model::channel::message::component::ButtonStyle;
use etheris_framework::watcher::WatcherOptions;
use etheris_rpg::{
    data::enemies::get_enemy_by_id, Battle, BattleController, BattleSettings, FighterData,
};
use rand::{rngs::StdRng, SeedableRng};

use crate::prelude::*;

fn build_checkpoint_rows(rest_used: bool, disabled_all: bool) -> Vec<ActionRowBuilder> {
    vec![ActionRowBuilder::new()
        .add_button(
            ButtonBuilder::new()
                .set_custom_id("dungeon_next_wave")
                .set_label("Próxima Onda")
                .set_emoji(Emoji::from_unicode("🔥"))
                .set_style(ButtonStyle::Success)
                .set_disabled(disabled_all),
        )
        .add_button(
            ButtonBuilder::new()
                .set_custom_id("dungeon_rest")
                .set_label("Descansar (+35% Res / +40% Éter)")
                .set_emoji(Emoji::from_unicode("🏕️"))
                .set_style(ButtonStyle::Primary)
                .set_disabled(disabled_all || rest_used),
        )
        .add_button(
            ButtonBuilder::new()
                .set_custom_id("dungeon_pause")
                .set_label("Pausar Expedição")
                .set_emoji(Emoji::from_unicode("🚪"))
                .set_style(ButtonStyle::Secondary)
                .set_disabled(disabled_all),
        )]
}

#[command("Entre em Dungeons multi-ondas com Anomalias, Bosses e Baús de Relíquias!")]
#[name("dungeon")]
#[character_required(true)]
pub async fn dungeon(
    mut ctx: CommandContext,
    #[rename("acao")]
    #[description("Ação: listar (padrão), entrar, avancar, descansar, abandonar")]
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
                format!("ação `{raw_action}` não reconhecida. Use `listar`, `entrar`, `avancar`, `descansar` ou `abandonar`."),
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
            .set_title("🏰 Dungeons de Etheris")
            .set_description(
                "Enfrente ondas consecutivas com Checkpoints entre batalhas. Concluir uma Dungeon 1x manualmente desbloqueia seu **Auto-Farm**!",
            )
            .add_footer_text("Use /dungeon acao:entrar alvo:<nome> (ou /dungeon acao:avancar)");

        if let Some(run) = &character.active_dungeon {
            let d_name = get_dungeon(&run.dungeon_id)
                .map(|d| format!("{} {}", d.emoji, d.display_name))
                .unwrap_or_else(|| run.dungeon_id.clone());
            embed = embed.add_not_inlined_field(
                "Expedição Ativa",
                format!(
                    "**{d_name}** — Onda `{}/{}`\nUse `/dungeon acao:avancar` para continuar ou `/dungeon acao:abandonar` para sair.",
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
                ctx.db().characters().save(character).await?;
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
        match abandon_character_dungeon(&mut character) {
            Ok(run) => {
                ctx.db().characters().save(character).await?;
                let d_name = get_dungeon(&run.dungeon_id)
                    .map(|d| d.display_name)
                    .unwrap_or(&run.dungeon_id);
                ctx.reply(
                    Response::new_user_reply(
                        &author,
                        format!("você abandonou a expedição em **{d_name}**."),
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

    // Mode == "entrar" / "avancar"
    if character.active_dungeon.is_none() {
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
                    format!("Dungeon `{query}` não encontrada. Veja as opções em `/dungeon`."),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        match start_character_dungeon(&mut character, def.id, Utc::now()) {
            Ok(_) => {
                ctx.db().characters().save(character).await?;
                ctx.reply(
                    Response::new_user_reply(
                        &author,
                        format!(
                            "expedição iniciada em {} **{}** (`{}` ondas)! Preparando primeira batalha...",
                            def.emoji,
                            def.display_name,
                            def.waves.len()
                        ),
                    )
                    .add_emoji_prefix("🏰"),
                )
                .await?;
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
    } else if resolved_target.is_some() {
        let current_name = character
            .active_dungeon
            .as_ref()
            .and_then(|r| get_dungeon(&r.dungeon_id))
            .map(|d| d.display_name)
            .unwrap_or("Dungeon");
        ctx.reply(
            Response::new_user_reply(
                &author,
                format!("retomando sua expedição em **{current_name}**..."),
            )
            .add_emoji_prefix("🏰"),
        )
        .await?;
    } else {
        ctx.reply(
            Response::new_user_reply(&author, "retomando a onda atual da sua Dungeon...")
                .add_emoji_prefix("🏰"),
        )
        .await?;
    }

    loop {
        let Some(character) = ctx
            .db()
            .characters()
            .get_by_user(&author.id.to_string())
            .await?
        else {
            break;
        };

        let Some(run) = character.active_dungeon.clone() else {
            break;
        };
        let Some(dungeon_def) = get_dungeon(&run.dungeon_id) else {
            break;
        };
        if run.current_wave >= dungeon_def.waves.len() {
            break;
        }
        let wave = &dungeon_def.waves[run.current_wave];

        let mut enemies = Vec::new();
        {
            let mut rng = StdRng::from_entropy();
            for &eid in wave.enemy_ids {
                let Some(enemy) = get_enemy_by_id(eid) else {
                    continue;
                };
                let reward = enemy.drop.to_reward(
                    &mut rng,
                    character.pl,
                    enemy.power_level(),
                    enemy.boss.is_some(),
                );
                let mut fd = FighterData::new_from_enemy(1, reward, enemy);
                if wave.boss_barrier_override > 0
                    && (fd.boss.is_some() || wave.enemy_ids.len() == 1)
                {
                    fd.barrier = etheris_common::Attribute::from(wave.boss_barrier_override);
                }
                enemies.push(fd);
            }
        }

        if enemies.is_empty() {
            ctx.send(
                Response::new_user_reply(
                    &author,
                    "erro ao carregar inimigos desta onda de Dungeon.",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            break;
        }

        ctx.send(Response::new_user_reply(
            &author,
            format!(
                "{} **{}** — Onda `{}/{}`: **{}**\n⚠️ **Anomalia Ativa:** {}",
                dungeon_def.emoji,
                dungeon_def.display_name,
                run.current_wave + 1,
                run.total_waves,
                wave.name,
                dungeon_def.anomaly
            ),
        ))
        .await
        .ok();

        let mut fighters = vec![FighterData::new_from_character(
            0,
            &character,
            author.clone(),
            Default::default(),
        )];
        fighters.extend(enemies);

        let mut battle = Battle::new(
            core_region_to_world(dungeon_def.region),
            BattleSettings {
                casual: false,
                has_consequences: true,
                is_risking_life_allowed: true,
                max_intruders: 0,
            },
            fighters,
        )?;
        battle.add_anomaly(dungeon_def.anomaly);

        let mut controller = BattleController::new(battle, ctx.clone());
        let result = controller.run().await?;
        ctx = controller.ctx;
        let won = result
            .winners
            .iter()
            .any(|w| w.user.as_ref().is_some_and(|u| u.id == author.id));

        if !won {
            if let Some(mut surviving_char) = ctx
                .db()
                .characters()
                .get_by_user(&author.id.to_string())
                .await?
            {
                surviving_char.active_dungeon = None;
                ctx.db().characters().save(surviving_char).await?;
                ctx.send(
                    Response::new_user_reply(
                        &author,
                        format!(
                            "você foi derrotado na onda `{}/{}` de **{}**. Sua expedição foi encerrada.",
                            run.current_wave + 1,
                            run.total_waves,
                            dungeon_def.display_name
                        ),
                    )
                    .add_emoji_prefix("💀"),
                )
                .await?;
            }
            break;
        }

        // Last wave conquered -> Claim Chest
        if run.current_wave + 1 >= run.total_waves {
            let Some(mut fresh_char) = ctx
                .db()
                .characters()
                .get_by_user(&author.id.to_string())
                .await?
            else {
                break;
            };
            let mut fresh_account = ctx
                .db()
                .accounts()
                .get_or_create_by_user(&author.id.to_string())
                .await?;

            let now = Utc::now();
            let chest = claim_dungeon_chest(
                &mut fresh_char,
                &mut fresh_account.state,
                dungeon_def.id,
                now,
            )?;
            let quest_updates = etheris_database::quest_service::on_character_dungeon_cleared(
                &mut fresh_char,
                &mut fresh_account.state,
                dungeon_def.id,
                now,
            );
            ctx.db().characters().save(fresh_char).await?;
            ctx.db().accounts().save(fresh_account).await?;

            let items_text = if chest.items_gained.is_empty() {
                "Nenhum item extra.".to_string()
            } else {
                chest
                    .items_gained
                    .iter()
                    .map(|(id, qty)| {
                        items::get_item(id)
                            .map(|i| format!("• **{}x** {} {}", qty, i.emoji, i.display_name))
                            .unwrap_or_else(|| format!("• **{}x** `{id}`", qty))
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            };

            let style_line = if chest.style_level_after > chest.style_level_before {
                format!(
                    "\n{} **{}** subiu para `Nv {}`!",
                    chest.style.emoji(),
                    chest.style.display_name(),
                    chest.style_level_after
                )
            } else {
                String::new()
            };

            let autofarm_line = if chest.newly_unlocked_autofarm {
                format!(
                    "\n\n🔓 **Auto-Farm Desbloqueado!** Agora você pode farmar **{}** com `/autofarm iniciar alvo:\"{}\"`!",
                    chest.dungeon_name, chest.dungeon_name
                )
            } else {
                String::new()
            };

            let mut chest_embed = EmbedBuilder::new_common()
                .set_color(Color::LIGHT_YELLOW)
                .set_author_to_user(&author)
                .set_title(format!("🏆 Dungeon Concluída — {}!", chest.dungeon_name))
                .set_description(format!(
                    "Você conquistou todas as `{}` ondas e abriu o **Baú Exclusivo**!\n\n💰 **Orbs:** `+{}` ◎\n🌀 **XP:** `+{}`{style_line}{autofarm_line}",
                    run.total_waves, chest.orbs_gained, chest.xp_gained
                ))
                .add_inlined_field("Itens do Baú", items_text);

            if let Some(relic) = chest.relic_obtained {
                chest_embed = chest_embed.add_not_inlined_field(
                    "🌟 Relíquia Encontrada!",
                    format!(
                        "**{}** ({} · {} {})\n> *{}*\nUse `/equipar` ou `/reliquias guardar`!",
                        relic.display_name,
                        relic.rarity,
                        relic.slot.emoji(),
                        relic.slot.display_name(),
                        relic.passive_description
                    ),
                );
            }

            if !quest_updates.is_empty() {
                let quest_lines = quest_updates
                    .iter()
                    .map(|upd| {
                        if let Some(ref rep) = upd.completed {
                            format!(
                                "• 🎉 **{}** concluída! (+{} ◎ · +{} XP)",
                                rep.quest_title, rep.orbs_awarded, rep.xp_awarded
                            )
                        } else {
                            format!(
                                "• 📜 **{}** avançou para a etapa `{}`!",
                                upd.quest_title,
                                upd.new_stage_index + 1
                            )
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                chest_embed = chest_embed.add_not_inlined_field("Progresso de Quests", quest_lines);
            }

            ctx.send(Response::from(chest_embed)).await?;
            break;
        }

        // Intermediate wave conquered -> Advance wave & open Checkpoint
        let Some(mut fresh_char) = ctx
            .db()
            .characters()
            .get_by_user(&author.id.to_string())
            .await?
        else {
            break;
        };
        if let Some(active) = fresh_char.active_dungeon.as_mut() {
            active.current_wave += 1;
            active.rest_used_on_wave = false;
        }
        ctx.db().characters().save(fresh_char.clone()).await?;

        let next_wave_idx = run.current_wave + 1;
        let next_wave = &dungeon_def.waves[next_wave_idx];
        let mut rest_used = false;
        let mut checkpoint_note = String::new();

        let make_checkpoint_embed = |ch: &CharacterModel, note: &str| {
            let note_prefix = if note.is_empty() {
                String::new()
            } else {
                format!("{note}\n\n")
            };
            EmbedBuilder::new_common()
                .set_color(Color::CYAN)
                .set_author_to_user(&author)
                .set_title(format!(
                    "🏕️ Checkpoint — {} ({}/{})",
                    dungeon_def.display_name, next_wave_idx, run.total_waves
                ))
                .set_description(format!(
                    "{note_prefix}Onda `{}` vencida!\n**Próxima Onda ({}/{}):** {}\n\n{} **Res:** `{}/{}` · {} **Vit:** `{}/{}` · {} **Éter:** `{}/{}`",
                    run.current_wave + 1,
                    next_wave_idx + 1,
                    run.total_waves,
                    next_wave.name,
                    emojis::RESISTANCE,
                    ch.stats.resistance.value,
                    ch.stats.resistance.max,
                    emojis::VITALITY,
                    ch.stats.vitality.value,
                    ch.stats.vitality.max,
                    emojis::ETHER,
                    ch.stats.ether.value,
                    ch.stats.ether.max,
                ))
                .add_footer_text("Escolha avançar, descansar uma vez antes da próxima onda ou pausar.")
        };

        let mut is_initial_reply = !ctx.already_replied;
        let msg = ctx
            .send(
                Response::from(make_checkpoint_embed(&fresh_char, &checkpoint_note))
                    .set_components(build_checkpoint_rows(rest_used, false)),
            )
            .await?;
        let mut panel_owner_ctx = ctx.clone();

        let should_continue_outer = loop {
            let Ok(Some(collected)) = ctx
                .watcher
                .await_single_component(
                    msg.id,
                    move |interaction| interaction.author_id() == Some(author.id),
                    WatcherOptions {
                        timeout: Duration::from_secs(60),
                    },
                )
                .await
            else {
                panel_owner_ctx
                    .update_panel_message(
                        &msg,
                        is_initial_reply,
                        Response::from(make_checkpoint_embed(
                            &fresh_char,
                            "⏸️ **Expedição pausada por tempo esgotado.** Retome com `/dungeon acao:avancar`.",
                        ))
                        .set_components(build_checkpoint_rows(rest_used, true)),
                    )
                    .await
                    .ok();
                break false;
            };

            let data = collected.parse_message_component_data()?;
            let mut int_ctx = CommandContext::from_with_interaction(&ctx, Box::new(collected));

            match data.custom_id.as_str() {
                "dungeon_next_wave" => {
                    int_ctx
                        .update_message(
                            Response::from(make_checkpoint_embed(
                                &fresh_char,
                                "🔥 Avançando para a próxima onda...",
                            ))
                            .set_components(build_checkpoint_rows(rest_used, true)),
                        )
                        .await
                        .ok();
                    ctx = int_ctx;
                    break true;
                }
                "dungeon_rest" => {
                    let mut reloaded = match int_ctx
                        .db()
                        .characters()
                        .get_by_user(&author.id.to_string())
                        .await?
                    {
                        Some(c) => c,
                        None => break false,
                    };
                    match rest_at_dungeon_checkpoint(&mut reloaded) {
                        Ok(rest) => {
                            int_ctx.db().characters().save(reloaded.clone()).await?;
                            fresh_char = reloaded;
                            rest_used = true;
                            checkpoint_note = format!(
                                "🏕️ **Descanso concluído:** `+{} Resistência`, `+{} Éter`!",
                                rest.resistance_healed, rest.ether_healed
                            );
                        }
                        Err(err) => {
                            rest_used = true;
                            checkpoint_note = format!("⚠️ {err}");
                        }
                    }
                    int_ctx
                        .update_message(
                            Response::from(make_checkpoint_embed(&fresh_char, &checkpoint_note))
                                .set_components(build_checkpoint_rows(rest_used, false)),
                        )
                        .await
                        .ok();
                    ctx = int_ctx.clone();
                    panel_owner_ctx = int_ctx;
                    is_initial_reply = true;
                }
                _ => {
                    int_ctx
                        .update_message(
                            Response::from(make_checkpoint_embed(
                                &fresh_char,
                                "🚪 **Expedição pausada.** Use `/dungeon acao:avancar` quando quiser continuar!",
                            ))
                            .set_components(build_checkpoint_rows(rest_used, true)),
                        )
                        .await
                        .ok();
                    break false;
                }
            }
        };

        if !should_continue_outer {
            break;
        }
    }

    Ok(())
}
