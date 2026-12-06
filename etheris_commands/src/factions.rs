use etheris_core::{
    check_companion_unlock, FactionId, FactionRank, ALL_COMPANIONS, MAX_FACTION_REPUTATION,
    MIN_FACTION_REPUTATION,
};
use etheris_database::{
    account_model::AccountModel,
    equipment_service::boss_kind_to_key,
    idle_service::core_region_to_world,
    session_service::{pledge_faction_for_user, SessionError},
};
use etheris_discord::twilight_model::channel::message::component::ButtonStyle;
use etheris_framework::{util::make_multiple_rows, watcher::WatcherOptions};

use crate::{
    prelude::*,
    util::{acquire_component_action_lock, truncate_chars, SESSION_INACTIVITY_TIMEOUT},
};

fn format_discount_badge(mult: f64) -> String {
    let pct = ((1.0 - mult) * 100.0).round() as i32;
    if pct > 0 {
        format!("-{pct}% desconto")
    } else if pct < 0 {
        format!("+{}% sobretaxa", -pct)
    } else {
        "Preço padrão".to_string()
    }
}

fn next_rank_hint(rep: i32) -> String {
    for r in FactionRank::ALL {
        if r.min_reputation() > rep {
            return format!(
                "Falta `{}` pts para **{}**",
                r.min_reputation() - rep,
                r.display_name()
            );
        }
    }
    "Rank máximo alcançado!".to_string()
}

fn build_factions_overview_embed(
    author: &User,
    account: &AccountModel,
    note: Option<&str>,
) -> EmbedBuilder {
    let pledged_str = match account.state.factions.pledged_faction {
        Some(f) => format!("⚔️ **Jurada:** {} **{}**", f.emoji(), f.display_name()),
        None => "🏳️ **Sem juramento ativo** (`/faccoes acao:jurar alvo:<faccao>`)".to_string(),
    };

    let note_prefix = note
        .filter(|s| !s.trim().is_empty())
        .map(|s| format!("{}\n\n", s.trim()))
        .unwrap_or_default();

    let mut embed = EmbedBuilder::new_common()
        .set_color(Color::BLURPLE)
        .set_author_to_user(author)
        .set_title("🏴 Facções de Etheris (4 Ordens)")
        .set_description(format!(
            "{note_prefix}{pledged_str}\n*Reputação varia de `{MIN_FACTION_REPUTATION}` a `+{MAX_FACTION_REPUTATION}` e afeta preços de lojas, companheiros e os 5 Finais Sandbox.*"
        ))
        .add_footer_text("/faccoes acao:detalhes alvo:<nome> · /faccoes acao:jurar alvo:<nome>");

    for f in FactionId::ALL {
        let rep = account.state.factions.reputation(f);
        let rank = account.state.factions.rank(f);
        let mult = rank.shop_discount_multiplier();
        let pledged_badge = if account.state.factions.pledged_faction == Some(f) {
            " ⚔️"
        } else {
            ""
        };
        let rival_str = f
            .rival()
            .map(|r| format!("{} {}", r.emoji(), r.display_name()))
            .unwrap_or_else(|| "Nenhum".to_string());
        let hq = core_region_to_world(f.headquarters());

        embed = embed.add_not_inlined_field(
            format!("{} {}{pledged_badge} (`{}`)", f.emoji(), f.display_name(), f.key()),
            format!(
                "**Rank:** `{}` (`{rep:+} pts`) · **Loja:** `{}`\n📍 **Sede:** {} · ⚔️ **Rival:** {rival_str}\n📈 {}",
                rank.display_name(),
                format_discount_badge(mult),
                hq,
                next_rank_hint(rep)
            ),
        );
    }

    embed
}

fn build_faction_detail_embed(
    author: &User,
    account: &AccountModel,
    faction: FactionId,
    defeated_bosses: &[String],
    note: Option<&str>,
) -> EmbedBuilder {
    let rep = account.state.factions.reputation(faction);
    let rank = account.state.factions.rank(faction);
    let mult = rank.shop_discount_multiplier();
    let hq = core_region_to_world(faction.headquarters());
    let rival_str = faction
        .rival()
        .map(|r| format!("{} {}", r.emoji(), r.display_name()))
        .unwrap_or_else(|| "Nenhum".to_string());

    let companions: Vec<String> = ALL_COMPANIONS
        .iter()
        .filter(|c| c.faction_affinity == Some(faction))
        .map(|c| {
            let st = check_companion_unlock(&account.state, c, defeated_bosses);
            format!(
                "• {} **{}, {}** (`{}`) — {}",
                c.style.emoji(),
                c.name,
                c.title,
                c.id,
                if st.unlocked {
                    "✅ Desbloqueado"
                } else {
                    "🔒 Pendente"
                }
            )
        })
        .collect();

    let ranks_table = FactionRank::ALL
        .iter()
        .map(|r| {
            let cur = if *r == rank { "▶️ " } else { "" };
            format!(
                "{cur}**{}** (`{:+} pts`): {}",
                r.display_name(),
                r.min_reputation(),
                format_discount_badge(r.shop_discount_multiplier())
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let note_prefix = note
        .filter(|s| !s.trim().is_empty())
        .map(|s| format!("{}\n\n", s.trim()))
        .unwrap_or_default();

    EmbedBuilder::new_common()
        .set_color(Color::ORANGE)
        .set_author_to_user(author)
        .set_title(format!("{} {}", faction.emoji(), faction.display_name()))
        .set_description(format!(
            "{note_prefix}{}\n\n**Reputação:** `{rep:+} pts` (**{}**)\n**Efeito em Loja ({hq}):** `{}`\n**Rival Direto:** {rival_str}\n**Jurada:** {}",
            faction.description(),
            rank.display_name(),
            format_discount_badge(mult),
            if account.state.factions.pledged_faction == Some(faction) {
                "✅ Sim"
            } else {
                "Não"
            }
        ))
        .add_not_inlined_field("Tabela de Ranks & Descontos", ranks_table)
        .add_not_inlined_field(
            "Companheiros Afiliados",
            if companions.is_empty() {
                "Nenhum companheiro exclusivo.".to_string()
            } else {
                truncate_chars(&companions.join("\n"), 900)
            },
        )
        .add_footer_text(format!("Use /faccoes acao:jurar alvo:{}", faction.key()))
}

fn overview_buttons() -> Vec<ActionRowBuilder> {
    let buttons: Vec<ButtonBuilder> = FactionId::ALL
        .iter()
        .map(|f| {
            ButtonBuilder::new()
                .set_custom_id(format!("fac_det:{}", f.key()))
                .set_label(f.display_name())
                .set_emoji(Emoji::from_unicode(f.emoji()))
                .set_style(ButtonStyle::Secondary)
        })
        .collect();
    make_multiple_rows(buttons)
}

fn detail_buttons(faction: FactionId, is_pledged: bool) -> Vec<ActionRowBuilder> {
    make_multiple_rows(vec![
        ButtonBuilder::new()
            .set_custom_id(format!("fac_pledge:{}", faction.key()))
            .set_label(if is_pledged {
                "Juramento Ativo"
            } else {
                "Jurar Lealdade"
            })
            .set_emoji(Emoji::from_unicode("⚔️"))
            .set_style(ButtonStyle::Success)
            .set_disabled(is_pledged),
        ButtonBuilder::new()
            .set_custom_id("fac_back")
            .set_label("Todas as Facções")
            .set_emoji(Emoji::from_unicode("🏴"))
            .set_style(ButtonStyle::Secondary),
    ])
}

#[command("Consulte sua reputação nas 4 Facções de Etheris, ranks, descontos e jure lealdade!")]
#[name("faccoes")]
pub async fn factions(
    mut ctx: CommandContext,
    #[rename("acao")]
    #[description("Ação: status (padrão), detalhes, jurar")]
    action: Option<String>,
    #[rename("alvo")]
    #[description("Facção: metrolis, shredders (retalhadores), guardioes, abnegacao")]
    target: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let user_id_str = author.id.to_string();
    let account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&user_id_str)
        .await?;
    let defeated_bosses: Vec<String> = ctx
        .db()
        .characters()
        .get_by_user(&user_id_str)
        .await?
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
        .unwrap_or_else(|| "status".to_string());

    let mode = if raw_action.is_none()
        && target
            .as_deref()
            .and_then(FactionId::from_str_flexible)
            .is_some()
    {
        "detalhes"
    } else if matches!(mode_norm.as_str(), "status" | "ver" | "listar" | "") {
        "status"
    } else if matches!(mode_norm.as_str(), "detalhes" | "detalhe" | "info") {
        "detalhes"
    } else if matches!(mode_norm.as_str(), "jurar" | "lealdade" | "pledge") {
        "jurar"
    } else if target.is_none()
        && FactionId::from_str_flexible(raw_action.unwrap_or_default()).is_some()
    {
        "detalhes"
    } else {
        ctx.reply(
            Response::new_user_reply(
                &author,
                format!(
                    "ação `{}` inválida. Opções: `status`, `detalhes`, `jurar`.",
                    raw_action.unwrap_or_default()
                ),
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    };

    let resolved_target = target
        .as_deref()
        .or(raw_action.filter(|_| mode == "detalhes"));

    if mode == "detalhes" {
        let Some(raw_f) = resolved_target else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "informe em **alvo** qual facção deseja inspecionar (`metrolis`, `shredders`, `guardioes`, `abnegacao`).",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };
        let Some(faction) = FactionId::from_str_flexible(raw_f) else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!("facção `{raw_f}` não encontrada. Opções: `metrolis`, `shredders`, `guardioes`, `abnegacao`."),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };
        let embed = build_faction_detail_embed(&author, &account, faction, &defeated_bosses, None);
        ctx.reply(Response::from(embed)).await?;
        return Ok(());
    }

    if mode == "jurar" {
        let Some(raw_f) = target.as_deref() else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "informe em **alvo** qual facção deseja jurar lealdade (`metrolis`, `shredders`, `guardioes`, `abnegacao`).",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };
        let Some(faction) = FactionId::from_str_flexible(raw_f) else {
            ctx.reply(
                Response::new_user_reply(&author, format!("facção `{raw_f}` não encontrada."))
                    .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };
        match pledge_faction_for_user(&ctx.db(), &user_id_str, faction).await {
            Ok(updated_acc) => {
                let embed = build_factions_overview_embed(
                    &author,
                    &updated_acc,
                    Some(&format!(
                        "⚔️ Juramento firmado com {} **{}**!",
                        faction.emoji(),
                        faction.display_name()
                    )),
                );
                ctx.reply(Response::from(embed)).await?;
            }
            Err(SessionError::Conflict(_)) => {
                let updated_acc = pledge_faction_for_user(&ctx.db(), &user_id_str, faction).await?;
                let embed = build_factions_overview_embed(
                    &author,
                    &updated_acc,
                    Some(&format!(
                        "⚔️ Juramento firmado com {} **{}**!",
                        faction.emoji(),
                        faction.display_name()
                    )),
                );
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

    let msg = ctx
        .send(
            Response::from(build_factions_overview_embed(&author, &account, None))
                .set_components(overview_buttons()),
        )
        .await?;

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
            let Some(click_lock) = acquire_component_action_lock(&mut int_ctx, &author, "faccoes")
                .await
                .ok()
                .flatten()
            else {
                continue;
            };

            let Ok(acc) = int_ctx
                .db()
                .accounts()
                .get_or_create_by_user(&user_id_str)
                .await
            else {
                drop(click_lock);
                break;
            };

            let cid = data.custom_id.as_str();
            let resp = if let Some(key) = cid.strip_prefix("fac_det:") {
                if let Some(f) = FactionId::from_str_flexible(key) {
                    let is_pledged = acc.state.factions.pledged_faction == Some(f);
                    Response::from(build_faction_detail_embed(
                        &author,
                        &acc,
                        f,
                        &defeated_bosses,
                        None,
                    ))
                    .set_components(detail_buttons(f, is_pledged))
                } else {
                    Response::from(build_factions_overview_embed(&author, &acc, None))
                        .set_components(overview_buttons())
                }
            } else if let Some(key) = cid.strip_prefix("fac_pledge:") {
                if let Some(f) = FactionId::from_str_flexible(key) {
                    match pledge_faction_for_user(&int_ctx.db(), &user_id_str, f).await {
                        Ok(updated) => Response::from(build_faction_detail_embed(
                            &author,
                            &updated,
                            f,
                            &defeated_bosses,
                            Some(&format!(
                                "⚔️ Juramento firmado com {} **{}**!",
                                f.emoji(),
                                f.display_name()
                            )),
                        ))
                        .set_components(detail_buttons(f, true)),
                        Err(err) => Response::from(build_faction_detail_embed(
                            &author,
                            &acc,
                            f,
                            &defeated_bosses,
                            Some(&format!("⚠️ {err}")),
                        ))
                        .set_components(detail_buttons(
                            f,
                            acc.state.factions.pledged_faction == Some(f),
                        )),
                    }
                } else {
                    Response::from(build_factions_overview_embed(&author, &acc, None))
                        .set_components(overview_buttons())
                }
            } else {
                Response::from(build_factions_overview_embed(&author, &acc, None))
                    .set_components(overview_buttons())
            };

            let _ = int_ctx.update_message(resp).await;
            ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            is_initial = true;
            drop(click_lock);
        }
    });

    Ok(())
}
