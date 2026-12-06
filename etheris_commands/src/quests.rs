use chrono::Utc;
use etheris_core::{
    check_prerequisites, find_quest_flexible, get_lore_entry, get_quest, is_prerequisite_met,
    prerequisite_label, QuestCategory, QuestCompletionReport, QuestDefinition, QuestObjective,
    QuestScope, QuestStatus, ALL_QUESTS,
};
use etheris_data::items;
use etheris_database::{
    idle_service::world_region_to_core,
    quest_service::{
        abandon_character_quest, build_quest_context_snapshot, deliver_character_quest_item,
        ensure_legacy_tags_migrated, start_character_quest,
    },
};
use etheris_rpg::{data::enemies::get_enemy_by_id, encounter::prompt_encounter, FighterData};
use rand::{rngs::StdRng, SeedableRng};

use crate::prelude::*;

fn format_quest_rewards_line(quest: &QuestDefinition) -> String {
    let mut parts = vec![
        format!("`{} ◎`", quest.rewards.orbs.to_readable_string()),
        format!("`{} XP`", quest.rewards.xp.to_readable_string()),
    ];
    if quest.rewards.lineage_points > 0 {
        parts.push(format!("`{} pts linhagem`", quest.rewards.lineage_points));
    }
    let item_labels: Vec<String> = quest
        .rewards
        .items
        .iter()
        .filter_map(|(id, qty)| {
            items::get_item(id).map(|it| format!("{} {}x {}", it.emoji, qty, it.display_name))
        })
        .collect();
    if !item_labels.is_empty() {
        parts.push(item_labels.join(", "));
    }
    if let Some(lore_id) = quest.rewards.lore_unlock {
        let lore_title = get_lore_entry(lore_id).map(|l| l.title).unwrap_or(lore_id);
        parts.push(format!("Lore: *{lore_title}*"));
    }
    parts.join(" · ")
}

fn format_completion_embed_text(rep: &QuestCompletionReport) -> String {
    let mut lines = vec![
        format!(
            "🎉 **Quest Concluída:** {} **{}**!",
            rep.quest_emoji, rep.quest_title
        ),
        format!(
            "💰 **Orbs:** `+{} ◎` · 🌀 **XP:** `+{}`",
            rep.orbs_awarded, rep.xp_awarded
        ),
    ];
    if rep.lineage_points_awarded > 0 {
        lines.push(format!(
            "🧬 **Linhagem:** `+{} pts` (1ª conclusão na conta)",
            rep.lineage_points_awarded
        ));
    }
    if !rep.items_awarded.is_empty() {
        let items_txt = rep
            .items_awarded
            .iter()
            .filter_map(|(id, qty)| {
                items::get_item(id).map(|it| format!("{} {}x {}", it.emoji, qty, it.display_name))
            })
            .collect::<Vec<_>>()
            .join(", ");
        if !items_txt.is_empty() {
            lines.push(format!("🎁 **Itens:** {items_txt}"));
        }
    }
    if let Some(lore_id) = rep.unlocked_lore {
        let lore_title = get_lore_entry(lore_id).map(|l| l.title).unwrap_or(lore_id);
        lines.push(format!("📖 **Lore Desbloqueado:** *{lore_title}*"));
    }
    lines.join("\n")
}

#[command("Acompanhe missões formais, histórias de facções e desafios dos Bosses de Etheris!")]
#[name("quests")]
#[character_required(true)]
pub async fn quests(
    mut ctx: CommandContext,
    #[rename("acao")]
    #[description(
        "Ação: listar (padrão), detalhes, aceitar, entregar, desafiar, abandonar, concluidas"
    )]
    action: Option<String>,
    #[rename("alvo")]
    #[description("Nome ou ID da quest (ex: ethria, corlyn, shredders, vastorrant)")]
    target: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let mut character = parse_user_character!(ctx, author);
    let mut account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    let now = Utc::now();
    if ensure_legacy_tags_migrated(&mut character, now) > 0 {
        ctx.db().characters().save(character.clone()).await?;
    }

    let raw_action = action.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let mode_norm = raw_action
        .map(|s| clear_string(s).replace(['-', '_'], " "))
        .unwrap_or_else(|| "listar".to_string());

    let mode = if raw_action.is_none() && target.as_deref().and_then(find_quest_flexible).is_some()
    {
        "detalhes"
    } else if matches!(
        mode_norm.as_str(),
        "listar" | "lista" | "status" | "ver" | ""
    ) {
        "listar"
    } else if matches!(
        mode_norm.as_str(),
        "detalhes" | "detalhe" | "info" | "verquest"
    ) {
        "detalhes"
    } else if matches!(
        mode_norm.as_str(),
        "aceitar" | "iniciar" | "pegar" | "start"
    ) {
        "aceitar"
    } else if matches!(mode_norm.as_str(), "entregar" | "deliver" | "completar") {
        "entregar"
    } else if matches!(
        mode_norm.as_str(),
        "desafiar" | "boss" | "enfrentar" | "lutar"
    ) {
        "desafiar"
    } else if matches!(mode_norm.as_str(), "abandonar" | "cancelar" | "desistir") {
        "abandonar"
    } else if matches!(
        mode_norm.as_str(),
        "concluidas" | "completas" | "historico" | "completed"
    ) {
        "concluidas"
    } else {
        ctx.reply(
            Response::new_user_reply(
                &author,
                format!(
                    "ação `{}` inválida. Opções: `listar`, `detalhes`, `aceitar`, `entregar`, `desafiar`, `abandonar`, `concluidas`.",
                    raw_action.unwrap_or_default()
                ),
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    };

    if mode == "detalhes" {
        let Some(ref raw_target) = target else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "informe em **alvo** qual quest deseja inspecionar.",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };
        let Some(quest) = find_quest_flexible(raw_target) else {
            ctx.reply(
                Response::new_user_reply(&author, format!("quest `{raw_target}` não encontrada."))
                    .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        let snapshot = build_quest_context_snapshot(&character, &account.state);
        let progress_opt = character.quests.get(quest.id);
        let status_label = match progress_opt.map(|p| p.status) {
            Some(QuestStatus::Active) => "🟡 Em andamento",
            Some(QuestStatus::Completed) => "✅ Concluída neste personagem",
            Some(QuestStatus::Failed) => "❌ Falhou (`/quests acao:abandonar` para reiniciar)",
            None => {
                if check_prerequisites(quest, &snapshot).is_ok() {
                    "🟢 Disponível (`/quests acao:aceitar`)"
                } else {
                    "🔒 Pré-requisitos pendentes"
                }
            }
        };

        let prereqs_text = if quest.prerequisites.is_empty() {
            "Nenhum".to_string()
        } else {
            quest
                .prerequisites
                .iter()
                .map(|p| {
                    let ok = is_prerequisite_met(*p, &snapshot);
                    format!(
                        "{} {}",
                        if ok { "✅" } else { "❌" },
                        prerequisite_label(*p)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        };

        let stages_text = quest
            .stages
            .iter()
            .enumerate()
            .map(|(idx, st)| {
                let marker = match progress_opt.map(|p| (p.status, p.stage_index, p.stage_progress))
                {
                    Some((QuestStatus::Completed, _, _)) => "✅",
                    Some((QuestStatus::Active, cur, _)) if idx < cur => "✅",
                    Some((QuestStatus::Active, cur, _)) if idx == cur => "▶️",
                    _ => "⬜",
                };
                let prog_suffix =
                    match progress_opt.map(|p| (p.status, p.stage_index, p.stage_progress)) {
                        Some((QuestStatus::Active, cur, cur_prog)) if idx == cur => {
                            format!(" *(`{}/{}`)*", cur_prog, st.objective.target_count())
                        }
                        _ => String::new(),
                    };
                let region_hint = st
                    .hint_region
                    .map(|r| format!(" · 📍 {}", r.display_name()))
                    .unwrap_or_default();
                format!(
                    "{marker} **{}. {}**{prog_suffix}{region_hint}\n  > {}",
                    idx + 1,
                    st.title,
                    st.objective.description()
                )
            })
            .collect::<Vec<_>>()
            .join("\n");

        let start_reg = quest
            .start_region
            .map(|r| r.display_name())
            .unwrap_or("Qualquer");
        let embed = EmbedBuilder::new_common()
            .set_color(Color::BLURPLE)
            .set_author_to_user(&author)
            .set_title(format!("{} {}", quest.emoji, quest.title))
            .set_description(format!(
                "{}\n\n**ID:** `{}` · **Categoria:** {} {} · **Escopo:** {}\n**PL Recomendado:** `{} PL` · **Região Inicial:** {}\n**Status:** {status_label}",
                quest.summary,
                quest.id,
                quest.category.emoji(),
                quest.category.display_name(),
                quest.scope.display_name(),
                quest.recommended_pl,
                start_reg
            ))
            .add_not_inlined_field("Pré-requisitos", prereqs_text)
            .add_not_inlined_field("Etapas", stages_text)
            .add_not_inlined_field("Recompensas", format_quest_rewards_line(quest))
            .add_footer_text(format!("Use /quests acao:aceitar alvo:{}", quest.id));

        ctx.reply(Response::from(embed)).await?;
        return Ok(());
    }

    if mode == "aceitar" {
        let Some(ref raw_target) = target else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "informe em **alvo** qual quest deseja aceitar (veja `/quests`).",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };
        let Some(quest) = find_quest_flexible(raw_target) else {
            ctx.reply(
                Response::new_user_reply(&author, format!("quest `{raw_target}` não encontrada."))
                    .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        match start_character_quest(&mut character, &mut account.state, quest.id, now, false) {
            Ok(upd) => {
                ctx.db().accounts().save(account).await?;
                ctx.db().characters().save(character).await?;

                let stage = &quest.stages[upd.new_stage_index];
                let hint_loc = stage
                    .hint_region
                    .map(|r| format!("\n📍 **Região sugerida:** {}", r.display_name()))
                    .unwrap_or_default();
                let body = if let Some(ref rep) = upd.completed {
                    format_completion_embed_text(rep)
                } else {
                    format!(
                        "{}\n\n**Etapa {}/{} — {}:** {}{hint_loc}",
                        quest.summary,
                        upd.new_stage_index + 1,
                        quest.stages.len(),
                        stage.title,
                        stage.objective.description()
                    )
                };
                let embed = EmbedBuilder::new_common()
                    .set_color(Color::LIGHT_GREEN)
                    .set_author_to_user(&author)
                    .set_title(format!("📜 Quest Aceita — {} {}", quest.emoji, quest.title))
                    .set_description(body);
                ctx.reply(Response::from(embed)).await?;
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

    if mode == "entregar" {
        let Some(ref raw_target) = target else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "informe em **alvo** a quest cujo item deseja entregar.",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };
        let Some(quest) = find_quest_flexible(raw_target) else {
            ctx.reply(
                Response::new_user_reply(&author, format!("quest `{raw_target}` não encontrada."))
                    .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        match deliver_character_quest_item(&mut character, &mut account.state, quest.id, now) {
            Ok((item_id, qty, upd)) => {
                ctx.db().accounts().save(account).await?;
                ctx.db().characters().save(character).await?;

                let item_label = items::get_item(&item_id)
                    .map(|it| format!("{} **{}**", it.emoji, it.display_name))
                    .unwrap_or_else(|| format!("`{item_id}`"));
                let body = if let Some(ref rep) = upd.completed {
                    format!(
                        "Você entregou `{qty}x` {item_label}!\n\n{}",
                        format_completion_embed_text(rep)
                    )
                } else {
                    let stage = &quest.stages[upd.new_stage_index];
                    format!(
                        "Você entregou `{qty}x` {item_label}!\n\n**Próxima Etapa ({}/{}):** {}",
                        upd.new_stage_index + 1,
                        quest.stages.len(),
                        stage.objective.description()
                    )
                };
                let embed = EmbedBuilder::new_common()
                    .set_color(Color::LIGHT_YELLOW)
                    .set_author_to_user(&author)
                    .set_title(format!("📦 Entrega Concluída — {}", quest.title))
                    .set_description(body);
                ctx.reply(Response::from(embed)).await?;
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

    if mode == "desafiar" {
        let resolved_quest = if let Some(ref raw_target) = target {
            find_quest_flexible(raw_target)
        } else {
            let boss_ready: Vec<&QuestDefinition> = character
                .quests
                .active_entries()
                .iter()
                .filter_map(|p| {
                    let q = get_quest(&p.quest_id)?;
                    let st = q.stages.get(p.stage_index)?;
                    match st.objective {
                        QuestObjective::DefeatBoss { .. } if q.boss_encounter_key.is_some() => {
                            Some(q)
                        }
                        _ => None,
                    }
                })
                .collect();
            if boss_ready.len() == 1 {
                Some(boss_ready[0])
            } else {
                None
            }
        };

        let Some(quest) = resolved_quest else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "informe em **alvo** qual quest de Boss ativa deseja desafiar (ex: `ethria`, `diabolius`, `vastorrant`, `amelia`, `yiuricat`).",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        let Some(progress) = character.quests.get(quest.id) else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!(
                        "aceite a quest **{}** primeiro com `/quests acao:aceitar alvo:{}`.",
                        quest.title, quest.id
                    ),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        if progress.status != QuestStatus::Active {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!("a quest **{}** não está ativa.", quest.title),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        }

        let current_stage = quest.stages.get(progress.stage_index);
        let is_boss_stage = current_stage
            .is_some_and(|st| matches!(st.objective, QuestObjective::DefeatBoss { .. }));
        if !is_boss_stage || quest.boss_encounter_key.is_none() {
            let cur_desc = current_stage
                .map(|s| s.objective.description())
                .unwrap_or("Etapa indisponível");
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!("esta quest ainda não está na etapa de enfrentar o Boss.\n**Etapa atual:** {cur_desc}"),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        }

        let player_region = world_region_to_core(character.region);
        if !quest.boss_allowed_regions.is_empty()
            && !quest.boss_allowed_regions.contains(&player_region)
        {
            let allowed = quest
                .boss_allowed_regions
                .iter()
                .map(|r| format!("**{}**", r.display_name()))
                .collect::<Vec<_>>()
                .join(" ou ");
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!(
                        "você precisa viajar até {allowed} para desafiar o Boss desta quest (região atual: **{}**).",
                        character.region
                    ),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        }

        let boss_key = quest.boss_encounter_key.unwrap();
        let Some(boss) = get_enemy_by_id(boss_key) else {
            ctx.reply(
                Response::new_user_reply(&author, format!("boss `{boss_key}` não encontrado."))
                    .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        let mut enemies = vec![boss.clone()];
        let allies = boss.allies.unwrap_or_default();
        for (prob, ally) in allies {
            if prob.generate_random_bool() {
                enemies.push((*ally).clone());
            }
        }

        let mut rng = StdRng::from_entropy();
        let enemy_fighters: Vec<FighterData> = enemies
            .into_iter()
            .map(|e| {
                let reward =
                    e.drop
                        .to_reward(&mut rng, character.pl, e.power_level(), e.boss.is_some());
                FighterData::new_from_enemy(1, reward, e)
            })
            .collect();

        prompt_encounter(&mut ctx, author, enemy_fighters, vec![]).await?;
        return Ok(());
    }

    if mode == "abandonar" {
        let Some(ref raw_target) = target else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "informe em **alvo** qual quest deseja abandonar/reiniciar.",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };
        let Some(quest) = find_quest_flexible(raw_target) else {
            ctx.reply(
                Response::new_user_reply(&author, format!("quest `{raw_target}` não encontrada."))
                    .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        match abandon_character_quest(&mut character, quest.id) {
            Ok(()) => {
                ctx.db().characters().save(character).await?;
                ctx.reply(
                    Response::new_user_reply(
                        &author,
                        format!("quest **{}** abandonada. Você pode aceitá-la novamente com `/quests acao:aceitar alvo:{}`.", quest.title, quest.id),
                    )
                    .add_emoji_prefix("🗑️"),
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

    if mode == "concluidas" {
        let char_done: Vec<String> = character
            .quests
            .completed_entries()
            .iter()
            .map(|p| {
                let title = get_quest(&p.quest_id)
                    .map(|q| format!("{} **{}** (`{}`)", q.emoji, q.title, q.id))
                    .unwrap_or_else(|| format!("`{}`", p.quest_id));
                let when = p
                    .completed_at
                    .map(|dt| format!(" · <t:{}:R>", dt.timestamp()))
                    .unwrap_or_default();
                format!("• {title}{when}")
            })
            .collect();

        let world_done: Vec<String> = account
            .state
            .world_quests_completed
            .iter()
            .map(|qid| {
                get_quest(qid)
                    .map(|q| format!("• {} **{}** (`{}`)", q.emoji, q.title, q.id))
                    .unwrap_or_else(|| format!("• `{qid}`"))
            })
            .collect();

        let embed = EmbedBuilder::new_common()
            .set_color(Color::LIGHT_GREEN)
            .set_author_to_user(&author)
            .set_title("🏆 Histórico de Quests")
            .set_description(format!(
                "**Personagem ({}):** `{}` concluída(s)\n**Linhagem (Mundo):** `{}` concluída(s)\n📖 **Lore Descoberto:** `{}` registro(s)",
                character.name,
                char_done.len(),
                world_done.len(),
                account.state.discovered_lore.len()
            ))
            .add_not_inlined_field(
                "Concluídas Neste Personagem",
                if char_done.is_empty() {
                    "Nenhuma ainda.".to_string()
                } else {
                    char_done.join("\n")
                },
            )
            .add_not_inlined_field(
                "Quests de Mundo Permanentes",
                if world_done.is_empty() {
                    "Nenhuma ainda.".to_string()
                } else {
                    world_done.join("\n")
                },
            );

        ctx.reply(Response::from(embed)).await?;
        return Ok(());
    }

    // mode == "listar"
    let category_filter = target.as_deref().and_then(QuestCategory::from_str_flexible);
    let snapshot = build_quest_context_snapshot(&character, &account.state);

    let mut active_lines = Vec::new();
    let mut available_lines = Vec::new();
    let mut locked_lines = Vec::new();

    for quest in ALL_QUESTS {
        if let Some(cat) = category_filter {
            if quest.category != cat {
                continue;
            }
        }

        match character.quests.get(quest.id).map(|p| p.status) {
            Some(QuestStatus::Active) => {
                let p = character.quests.get(quest.id).unwrap();
                let st = &quest.stages[p.stage_index.min(quest.stages.len() - 1)];
                let action_hint = match st.objective {
                    QuestObjective::DeliverItem { .. } => " · `/quests acao:entregar`",
                    QuestObjective::DefeatBoss { .. } => " · `/quests acao:desafiar`",
                    _ => "",
                };
                let region_hint = st
                    .hint_region
                    .map(|r| format!(" ({})", r.display_name()))
                    .unwrap_or_default();
                active_lines.push(format!(
                    "▶️ {} **{}** (`{}`) — Etapa `{}/{}`{region_hint}\n  > {} (`{}/{}`){action_hint}",
                    quest.emoji,
                    quest.title,
                    quest.id,
                    p.stage_index + 1,
                    quest.stages.len(),
                    st.objective.description(),
                    p.stage_progress,
                    st.objective.target_count(),
                ));
            }
            Some(QuestStatus::Completed) => {}
            Some(QuestStatus::Failed) => {
                available_lines.push(format!(
                    "❌ {} **{}** (`{}`) — Falhou *(use `/quests acao:abandonar` para reiniciar)*",
                    quest.emoji, quest.title, quest.id
                ));
            }
            None => {
                let world_badge = if account
                    .state
                    .world_quests_completed
                    .iter()
                    .any(|id| id == quest.id)
                {
                    " 🌍*(Mundo já concluído na linhagem)*"
                } else {
                    ""
                };
                match check_prerequisites(quest, &snapshot) {
                    Ok(()) => {
                        let start_reg = quest
                            .start_region
                            .map(|r| r.display_name())
                            .unwrap_or("Qualquer");
                        available_lines.push(format!(
                            "🟢 {} **{}** (`{}`) · `{}` PL · 📍 {}{world_badge}",
                            quest.emoji, quest.title, quest.id, quest.recommended_pl, start_reg
                        ));
                    }
                    Err(missing) => {
                        locked_lines.push(format!(
                            "🔒 {} **{}** (`{}`) — Falta: {}",
                            quest.emoji,
                            quest.title,
                            quest.id,
                            missing.join(", ")
                        ));
                    }
                }
            }
        }
    }

    let total_world = ALL_QUESTS
        .iter()
        .filter(|q| q.scope == QuestScope::World)
        .count();
    let header = format!(
        "**Ativas:** `{}` · **Concluídas (Personagem):** `{}` · **Mundo (Linhagem):** `{}/{total_world}`\n📍 **Região Atual:** {} · **PL:** `{}`",
        character.quests.active_entries().len(),
        character.quests.completed_entries().len(),
        account.state.world_quests_completed.len(),
        character.region,
        character.pl
    );

    let mut pages = Vec::new();
    let active_block = if active_lines.is_empty() {
        "Nenhuma quest ativa no momento. Use `/quests acao:aceitar alvo:<id>`!".to_string()
    } else {
        active_lines.join("\n")
    };

    let avail_preview: String = if available_lines.is_empty() {
        "Nenhuma disponível no filtro atual.".to_string()
    } else {
        available_lines
            .iter()
            .take(5)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    };

    pages.push(
        EmbedBuilder::new_common()
            .set_color(Color::BLURPLE)
            .set_author_to_user(&author)
            .set_title("📜 Diário de Quests — Ativas & Disponíveis")
            .set_description(header.clone())
            .add_not_inlined_field("Quests Ativas", active_block)
            .add_not_inlined_field("Disponíveis para Aceitar", avail_preview)
            .add_footer_text(
                "/quests acao:detalhes · /quests acao:aceitar · /quests acao:desafiar",
            ),
    );

    let mut catalog_lines = available_lines;
    catalog_lines.extend(locked_lines);
    if !catalog_lines.is_empty() {
        for chunk in catalog_lines.chunks(8) {
            pages.push(
                EmbedBuilder::new_common()
                    .set_color(Color::ORANGE)
                    .set_author_to_user(&author)
                    .set_title("📜 Catálogo de Quests — Disponíveis & Bloqueadas")
                    .set_description(format!("{header}\n\n{}", chunk.join("\n")))
                    .add_footer_text(
                        "Use /quests acao:detalhes alvo:<id> para ver etapas e recompensas",
                    ),
            );
        }
    }

    EmbedPagination::new(ctx, pages).send().await?;
    Ok(())
}
