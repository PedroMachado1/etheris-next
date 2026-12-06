use etheris_core::{available_endings, compute_ending_lineage_bonuses, EndingId};
use etheris_database::{
    account_model::AccountModel,
    equipment_service::boss_kind_to_key,
    session_service::{claim_sandbox_ending, SessionError},
};
use etheris_discord::twilight_model::channel::message::component::ButtonStyle;
use etheris_framework::{util::make_multiple_rows, watcher::WatcherOptions};

use crate::{
    prelude::*,
    util::{acquire_component_action_lock, truncate_chars, SESSION_INACTIVITY_TIMEOUT},
};

fn build_endings_embed(
    author: &User,
    account: &AccountModel,
    defeated_bosses: &[String],
    has_alive_character: bool,
    note: Option<&str>,
) -> (EmbedBuilder, Vec<EndingId>) {
    let eligibilities = available_endings(&account.state, defeated_bosses);
    let bonuses = compute_ending_lineage_bonuses(&account.state.unlocked_endings);
    let unlocked_count = account.state.unlocked_endings.len();

    let bonus_summary = if unlocked_count == 0 {
        "Nenhum bônus de Final ativo ainda.".to_string()
    } else {
        format!(
            "🌀 `+{:.0}%` XP · 📚 `+{:.0}%` Maestria · 💰 `+{:.0}%` Orbs · ⚔️ `+{:.0}%` Dano Grupo · 🏴 `+{:.0}%` Reputação · 🪙 `+{}` Orbs Iniciais · ⏳ `+{}h` Offline",
            bonuses.xp_multiplier_bonus * 100.0,
            bonuses.mastery_xp_bonus * 100.0,
            bonuses.orb_reward_bonus * 100.0,
            bonuses.combat_damage_bonus * 100.0,
            bonuses.faction_reputation_bonus * 100.0,
            bonuses.starting_orbs_bonus,
            bonuses.extra_offline_hours
        )
    };

    let note_prefix = note
        .filter(|s| !s.trim().is_empty())
        .map(|s| format!("{}\n\n", s.trim()))
        .unwrap_or_default();

    let mut embed = EmbedBuilder::new_common()
        .set_color(Color::LIGHT_YELLOW)
        .set_author_to_user(author)
        .set_title(format!(
            "🏆 Finais Sandbox de Etheris ({unlocked_count}/{})",
            EndingId::ALL.len()
        ))
        .set_description(format!(
            "{note_prefix}**Bônus Permanentes Acumulados na Linhagem:**\n{bonus_summary}"
        ))
        .add_footer_text("Use /finais acao:reivindicar alvo:<nome> (ou clique no botão elegível)");

    let mut claimable = Vec::new();
    for elig in eligibilities {
        let already = account.state.unlocked_endings.contains(&elig.ending);
        let status = if already {
            "🏆 DESBLOQUEADO".to_string()
        } else if elig.eligible && has_alive_character {
            claimable.push(elig.ending);
            format!(
                "🟢 ELEGÍVEL (`/finais acao:reivindicar alvo:{}`)",
                elig.ending.key()
            )
        } else if elig.eligible {
            "🟡 Elegível (crie um personagem para reivindicar)".to_string()
        } else {
            format!("🔒 Falta: {}", elig.missing_requirements.join(" · "))
        };

        embed = embed.add_not_inlined_field(
            format!(
                "{} {} (`{}`)",
                elig.ending.emoji(),
                elig.ending.display_name(),
                elig.ending.key()
            ),
            truncate_chars(
                &format!(
                    "*{}*\n✨ **Bônus:** {}\n**Status:** {status}",
                    elig.ending.summary(),
                    elig.ending.lineage_bonus_description()
                ),
                1000,
            ),
        );
    }

    (embed, claimable)
}

fn build_claim_buttons(claimable: &[EndingId]) -> Vec<ActionRowBuilder> {
    if claimable.is_empty() {
        return vec![];
    }
    let buttons: Vec<ButtonBuilder> = claimable
        .iter()
        .map(|ending| {
            ButtonBuilder::new()
                .set_custom_id(format!("end_claim:{}", ending.key()))
                .set_label(format!("Reivindicar: {}", ending.display_name()))
                .set_emoji(Emoji::from_unicode(ending.emoji()))
                .set_style(ButtonStyle::Success)
        })
        .collect();
    make_multiple_rows(buttons)
}

#[command("Veja a elegibilidade e reivindique os 5 Finais Sandbox permanentes da sua Linhagem!")]
#[name("finais")]
pub async fn endings(
    mut ctx: CommandContext,
    #[rename("acao")]
    #[description("Ação: listar (padrão) ou reivindicar")]
    action: Option<String>,
    #[rename("alvo")]
    #[description("Nome ou ID do final (equilibrio, sombras, ascensao, abnegacao, soberania)")]
    target: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let user_id_str = author.id.to_string();
    let account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&user_id_str)
        .await?;
    let char_opt = ctx.db().characters().get_by_user(&user_id_str).await?;
    let has_alive = char_opt.is_some();
    let defeated_bosses: Vec<String> = char_opt
        .as_ref()
        .map(|c| {
            c.defeated_bosses
                .iter()
                .map(|b| boss_kind_to_key(*b).to_string())
                .collect()
        })
        .unwrap_or_default();

    let raw_action = action.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let mode_norm = raw_action
        .map(clear_string)
        .unwrap_or_else(|| "listar".to_string());

    let mode = if matches!(
        mode_norm.as_str(),
        "listar" | "lista" | "status" | "ver" | ""
    ) {
        "listar"
    } else if matches!(
        mode_norm.as_str(),
        "reivindicar" | "desbloquear" | "claim" | "pegar"
    ) {
        "reivindicar"
    } else if target.is_none()
        && EndingId::from_str_flexible(raw_action.unwrap_or_default()).is_some()
    {
        "reivindicar"
    } else {
        ctx.reply(
            Response::new_user_reply(
                &author,
                format!(
                    "ação `{}` inválida. Opções: `listar` ou `reivindicar`.",
                    raw_action.unwrap_or_default()
                ),
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    };

    if mode == "reivindicar" {
        let raw_target = target.as_deref().or(raw_action);
        let Some(query) = raw_target else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "informe em **alvo** qual final deseja reivindicar (`equilibrio`, `sombras`, `ascensao`, `abnegacao`, `soberania`).",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };
        let Some(ending) = EndingId::from_str_flexible(query) else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!("final `{query}` não encontrado. Veja os 5 finais em `/finais`."),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        let claim_res = match claim_sandbox_ending(&ctx.db(), &user_id_str, ending).await {
            Ok(rep) => Ok(rep),
            Err(SessionError::Conflict(_)) => {
                claim_sandbox_ending(&ctx.db(), &user_id_str, ending).await
            }
            Err(err) => Err(err),
        };

        match claim_res {
            Ok(report) => {
                let embed = EmbedBuilder::new_common()
                    .set_color(Color::LIGHT_GREEN)
                    .set_author_to_user(&author)
                    .set_title(format!(
                        "{} Final Desbloqueado: {}!",
                        report.ending.emoji(),
                        report.ending.display_name()
                    ))
                    .set_description(format!(
                        "*{}*\n\n✨ **Recompensa:** `+{} pontos de Linhagem`\n🌟 **Bônus Permanente:** {}\n🏆 **Total na Conta:** `{}/{}` Finais Desbloqueados",
                        report.ending.summary(),
                        report.lineage_points_awarded,
                        report.ending.lineage_bonus_description(),
                        report.total_unlocked_endings,
                        EndingId::ALL.len()
                    ));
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

    let (embed, claimable) =
        build_endings_embed(&author, &account, &defeated_bosses, has_alive, None);
    let rows = build_claim_buttons(&claimable);
    if rows.is_empty() {
        ctx.reply(Response::from(embed)).await?;
        return Ok(());
    }

    let msg = ctx.send(Response::from(embed).set_components(rows)).await?;

    tokio::spawn(async move {
        let author_id = author.id;
        let mut panel_owner_ctx = ctx.clone();
        let mut is_initial = true;

        loop {
            let Ok(Some(collected)) = ctx
                .watcher
                .await_single_component(
                    msg.id,
                    move |int| int.author_id() == Some(author_id),
                    WatcherOptions {
                        timeout: SESSION_INACTIVITY_TIMEOUT,
                    },
                )
                .await
            else {
                panel_owner_ctx
                    .update_panel_message(
                        &msg,
                        is_initial,
                        Response::default().remove_all_components(),
                    )
                    .await
                    .ok();
                break;
            };

            let Ok(data) = collected.parse_message_component_data() else {
                break;
            };
            let mut int_ctx = CommandContext::from_with_interaction(&ctx, Box::new(collected));
            let Some(click_lock) = acquire_component_action_lock(&mut int_ctx, &author, "finais")
                .await
                .ok()
                .flatten()
            else {
                continue;
            };

            if let Some(key) = data.custom_id.strip_prefix("end_claim:") {
                if let Some(ending) = EndingId::from_str_flexible(key) {
                    let note = match claim_sandbox_ending(&int_ctx.db(), &user_id_str, ending).await
                    {
                        Ok(rep) => format!(
                            "🏆 **Final Desbloqueado:** {} **{}** (+{} pts de Linhagem · {})!",
                            rep.ending.emoji(),
                            rep.ending.display_name(),
                            rep.lineage_points_awarded,
                            rep.ending.lineage_bonus_description()
                        ),
                        Err(err) => format!("⚠️ {err}"),
                    };

                    let Ok(fresh_acc) = int_ctx
                        .db()
                        .accounts()
                        .get_or_create_by_user(&user_id_str)
                        .await
                    else {
                        drop(click_lock);
                        break;
                    };
                    let fresh_char = int_ctx
                        .db()
                        .characters()
                        .get_by_user(&user_id_str)
                        .await
                        .ok()
                        .flatten();
                    let bosses: Vec<String> = fresh_char
                        .as_ref()
                        .map(|c| {
                            c.defeated_bosses
                                .iter()
                                .map(|b| boss_kind_to_key(*b).to_string())
                                .collect()
                        })
                        .unwrap_or_default();
                    let (next_embed, next_claimable) = build_endings_embed(
                        &author,
                        &fresh_acc,
                        &bosses,
                        fresh_char.is_some(),
                        Some(&note),
                    );
                    let next_rows = build_claim_buttons(&next_claimable);
                    let _ = int_ctx
                        .update_message(Response::from(next_embed).set_components(next_rows))
                        .await;
                    ctx = int_ctx.clone();
                    panel_owner_ctx = int_ctx;
                    is_initial = true;
                }
            }
            drop(click_lock);
        }
    });

    Ok(())
}
