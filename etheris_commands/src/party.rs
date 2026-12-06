use std::time::Duration;

use etheris_core::{
    check_companion_unlock, compute_formation_modifiers, detect_party_combo,
    find_companion_flexible, has_living_frontline, CombatStyle, PartyComboKind, PartyMemberOrigin,
    PartyMemberState, PartyMemberStatus, PartyRow, ALL_COMPANIONS, MAX_PARTY_SIZE,
};
use etheris_database::{
    account_model::AccountModel,
    equipment_service::boss_kind_to_key,
    idle_service::core_region_to_world,
    session_service::{
        dismiss_party_member, heal_party, recruit_companion, recruit_lineage_echo, swap_party_slots,
    },
};
use etheris_discord::twilight_model::{
    channel::{message::component::ButtonStyle, Message},
    user::User,
};
use etheris_framework::{util::make_multiple_rows, watcher::WatcherOptions};

use crate::{
    prelude::*,
    util::{acquire_component_action_lock, truncate_chars, SESSION_INACTIVITY_TIMEOUT},
};

fn style_emoji(style: CombatStyle) -> &'static str {
    style.emoji()
}

fn origin_badge(origin: &PartyMemberOrigin) -> &'static str {
    match origin {
        PartyMemberOrigin::Hero => "👑 Herói",
        PartyMemberOrigin::Companion { .. } => "🤝 Companheiro",
        PartyMemberOrigin::LineageEcho { .. } => "👻 Eco de Linhagem",
    }
}

fn status_badge(status: PartyMemberStatus) -> &'static str {
    match status {
        PartyMemberStatus::Ready => "✅ Pronto",
        PartyMemberStatus::Incapacitated => "💫 Incapacitado",
        PartyMemberStatus::Dead => "💀 Morto",
    }
}

fn resolve_party_member_id(members: &[PartyMemberState], query: &str) -> Option<String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(exact) = members.iter().find(|m| m.id == trimmed) {
        return Some(exact.id.clone());
    }
    let norm = clear_string(trimmed).replace(['-', '_'], " ");
    if matches!(norm.as_str(), "heroi" | "hero" | "eu" | "principal") {
        return members
            .iter()
            .find(|m| matches!(m.origin, PartyMemberOrigin::Hero))
            .map(|m| m.id.clone());
    }
    if let Ok(slot_idx) = trimmed.parse::<u8>() {
        if let Some(m) = members.iter().find(|m| m.slot == slot_idx) {
            return Some(m.id.clone());
        }
    }
    members
        .iter()
        .find(|m| {
            clear_string(&m.id).replace('_', " ") == norm
                || clear_string(&m.name) == norm
                || clear_string(&m.name).contains(&norm)
                || clear_string(&m.id).contains(&norm)
        })
        .map(|m| m.id.clone())
}

fn resolve_fallen_echo_id(account: &AccountModel, query: &str) -> Option<String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(exact) = account
        .state
        .fallen_characters
        .iter()
        .find(|f| f.character_id == trimmed)
    {
        return Some(exact.character_id.clone());
    }
    let cleaned = trimmed.strip_prefix("echo:").unwrap_or(trimmed);
    let norm = clear_string(cleaned);
    account
        .state
        .fallen_characters
        .iter()
        .rev()
        .find(|f| {
            f.character_id == cleaned
                || f.character_id.starts_with(cleaned)
                || clear_string(&f.name) == norm
                || clear_string(&f.name).contains(&norm)
        })
        .map(|f| f.character_id.clone())
}

pub fn parse_row_or_slot(input: Option<&str>) -> Result<(Option<u8>, Option<PartyRow>), String> {
    let Some(raw) = input.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok((None, None));
    };
    if let Ok(slot) = raw.parse::<u8>() {
        if (slot as usize) < MAX_PARTY_SIZE {
            return Ok((Some(slot), None));
        }
        return Err(format!(
            "Slot `{slot}` inválido. Use `0`, `1`, `2`, `3` ou `vanguarda` / `retaguarda`."
        ));
    }
    if let Some(row) = PartyRow::from_str_flexible(raw) {
        return Ok((None, Some(row)));
    }
    Err(format!(
        "Fila/slot `{raw}` inválido. Use `vanguarda` (`frente`), `retaguarda` (`fundo`) ou slot `0..3`."
    ))
}

fn build_party_status_embed(
    author: &User,
    character: &CharacterModel,
    account: &AccountModel,
    note: Option<&str>,
) -> EmbedBuilder {
    let mut synced = character.clone();
    synced.sync_hero_party_member();
    let mut members = synced.party.members.clone();
    members.sort_by_key(|m| m.slot);

    let frontline_stands = has_living_frontline(&members);
    let mut frontline_lines = Vec::new();
    let mut backline_lines = Vec::new();

    for m in &members {
        let mods = compute_formation_modifiers(m.row, m.style, frontline_stands);
        let bonus_pct = ((mods.damage_multiplier - 1.0) * 100.0).round() as i32;
        let line = format!(
            "`#{}` {} **{}** (`{}`)\n  {} · {} · Dano `{:+}%` · Agro `{}x`\n  {} `{}/{}` · {} `{}/{}` · {} `{}/{}` · ATK `{}` DEF `{}`",
            m.slot,
            style_emoji(m.style),
            m.name,
            m.id,
            origin_badge(&m.origin),
            status_badge(m.status),
            bonus_pct,
            mods.aggro_weight,
            emojis::RESISTANCE,
            m.resistance.value,
            m.resistance.max,
            emojis::VITALITY,
            m.vitality.value,
            m.vitality.max,
            emojis::ETHER,
            m.ether.value,
            m.ether.max,
            m.attack_power,
            m.defense
        );
        match m.row {
            PartyRow::Frontline => frontline_lines.push(line),
            PartyRow::Backline => backline_lines.push(line),
        }
    }

    let combo_hint = detect_party_combo(&members, true, 0.35, frontline_stands)
        .or_else(|| detect_party_combo(&members, false, 1.0, false));
    let combo_block = if let Some(combo) = combo_hint {
        format!(
            "{} **{}** — {}",
            combo.kind.emoji(),
            combo.kind.display_name(),
            combo.description
        )
    } else {
        "Recrute ao menos 1 companheiro ou Eco para desbloquear Combos Sincronizados!".to_string()
    };

    let all_combos = PartyComboKind::ALL
        .iter()
        .map(|k| format!("{} {}", k.emoji(), k.display_name()))
        .collect::<Vec<_>>()
        .join(" · ");

    let note_block = note
        .filter(|s| !s.trim().is_empty())
        .map(|s| format!("{}\n\n", s.trim()))
        .unwrap_or_default();

    EmbedBuilder::new_common()
        .set_color(Color::BLURPLE)
        .set_author_to_user(author)
        .set_title(format!(
            "🛡️ Grupo 2x2 de {} ({}/{})",
            synced.name,
            members.len(),
            MAX_PARTY_SIZE
        ))
        .set_description(format!(
            "{note_block}**Provisões:** `{}` 🎒 · **Companheiros Recrutados:** `{}/{}` · **Ecos Disponíveis:** `{}`\n**Vanguarda Ativa:** {}",
            synced.provisions,
            synced.party.recruited_companions.len(),
            ALL_COMPANIONS.len(),
            account.state.fallen_characters.len(),
            if frontline_stands {
                "✅ Sim (+25% proteção melee na Retaguarda)"
            } else {
                "⚠️ Nenhuma (Retaguarda exposta)"
            }
        ))
        .add_not_inlined_field(
            "⚔️ Vanguarda (Linha de Frente · +15% Melee · +15% Mitigação)",
            if frontline_lines.is_empty() {
                "Vazio — mova alguém para cá com `/grupo acao:trocar alvo:hero fila:vanguarda`".to_string()
            } else {
                truncate_chars(&frontline_lines.join("\n"), 1000)
            },
        )
        .add_not_inlined_field(
            "🏹 Retaguarda (+15% Distância/Éter · +25% Proteção Melee)",
            if backline_lines.is_empty() {
                "Vazio".to_string()
            } else {
                truncate_chars(&backline_lines.join("\n"), 1000)
            },
        )
        .add_not_inlined_field(
            "⚡ Potencial de Combo do Grupo",
            format!("{combo_block}\n*Combos:* {all_combos}"),
        )
        .add_footer_text("/grupo acao:recrutar | eco | trocar | curar | dispensar | companheiros")
}

fn build_companions_embed(
    author: &User,
    character: &CharacterModel,
    account: &AccountModel,
) -> EmbedBuilder {
    let defeated_bosses: Vec<String> = character
        .defeated_bosses
        .iter()
        .map(|b| boss_kind_to_key(*b).to_string())
        .collect();

    let lines: Vec<String> = ALL_COMPANIONS
        .iter()
        .map(|c| {
            let recruited = character
                .party
                .recruited_companions
                .iter()
                .any(|id| id == c.id);
            let in_party = character.party.has_member(c.id);
            let unlock = check_companion_unlock(&account.state, c, &defeated_bosses);
            let status = if in_party {
                "🟢 No Grupo"
            } else if recruited {
                "✅ Recrutado (reserva)"
            } else if unlock.unlocked {
                "🟡 Disponível"
            } else {
                "🔒 Bloqueado"
            };
            let world_reg = core_region_to_world(c.starting_region);
            let extra = if !unlock.unlocked {
                format!("\n  > 🔒 *{}*", unlock.reason)
            } else {
                format!("\n  > *{}*", c.lore)
            };
            format!(
                "{} **{}, {}** (`{}`) — {status}\n  {} · 📍 {} · 💰 `{} ◎`{extra}",
                style_emoji(c.style),
                c.name,
                c.title,
                c.id,
                c.preferred_row.display_name(),
                world_reg,
                c.recruit_cost_orbs
            )
        })
        .collect();

    EmbedBuilder::new_common()
        .set_color(Color::ORANGE)
        .set_author_to_user(author)
        .set_title(format!(
            "🤝 Catálogo de Companheiros ({}/{})",
            character.party.recruited_companions.len(),
            ALL_COMPANIONS.len()
        ))
        .set_description(truncate_chars(&lines.join("\n\n"), 3800))
        .add_footer_text("Use /grupo acao:recrutar alvo:<nome ou id> para recrutar/adicionar")
}

fn build_echoes_embed(
    author: &User,
    character: &CharacterModel,
    account: &AccountModel,
) -> EmbedBuilder {
    let body = if account.state.fallen_characters.is_empty() {
        "Nenhum ancestral caído registrado na Linhagem ainda.\nQuando um herói cai em combate com Permadeath, ele se torna invocável como **Eco de Linhagem** gratuito!".to_string()
    } else {
        account
            .state
            .fallen_characters
            .iter()
            .rev()
            .take(10)
            .map(|f| {
                let echo_id = format!("echo:{}", f.character_id);
                let active = character.party.has_member(&echo_id);
                format!(
                    "• {} **{}** (Gen `#{}` · `{} PL`) — {}\n  ID: `{}` · Causa: *{}*",
                    style_emoji(f.style),
                    f.name,
                    f.generation,
                    f.power_level,
                    if active {
                        "✅ No Grupo"
                    } else {
                        "👻 Disponível"
                    },
                    f.character_id,
                    f.cause
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    };

    EmbedBuilder::new_common()
        .set_color(Color::CYAN)
        .set_author_to_user(author)
        .set_title("👻 Ecos de Linhagem (Heróis Caídos)")
        .set_description(truncate_chars(&body, 3800))
        .add_footer_text("Use /grupo acao:eco alvo:<nome ou id> fila:vanguarda|retaguarda")
}

fn party_panel_rows(active_view: &str) -> Vec<ActionRowBuilder> {
    make_multiple_rows(vec![
        ButtonBuilder::new()
            .set_custom_id("party_view")
            .set_label("Ver Grupo 2x2")
            .set_emoji(Emoji::from_unicode("🛡️"))
            .set_style(if active_view == "status" {
                ButtonStyle::Primary
            } else {
                ButtonStyle::Secondary
            }),
        ButtonBuilder::new()
            .set_custom_id("party_heal")
            .set_label("Curar Grupo")
            .set_emoji(Emoji::from_unicode("💚"))
            .set_style(ButtonStyle::Success),
        ButtonBuilder::new()
            .set_custom_id("party_swap_hero")
            .set_label("Trocar Fila Herói")
            .set_emoji(Emoji::from_unicode("🔄"))
            .set_style(ButtonStyle::Secondary),
        ButtonBuilder::new()
            .set_custom_id("party_companions")
            .set_label("Companheiros (8)")
            .set_emoji(Emoji::from_unicode("🤝"))
            .set_style(if active_view == "companions" {
                ButtonStyle::Primary
            } else {
                ButtonStyle::Secondary
            }),
        ButtonBuilder::new()
            .set_custom_id("party_echoes")
            .set_label("Ecos Caídos")
            .set_emoji(Emoji::from_unicode("👻"))
            .set_style(if active_view == "echoes" {
                ButtonStyle::Primary
            } else {
                ButtonStyle::Secondary
            }),
    ])
}

#[command("Gerencie seu grupo 2x2, formação, companheiros, Ecos da Linhagem e combos!")]
#[name("grupo")]
#[character_required(true)]
pub async fn party(
    mut ctx: CommandContext,
    #[rename("acao")]
    #[description(
        "Ação: status (padrão), companheiros, ecos, recrutar, eco, trocar, curar, dispensar"
    )]
    action: Option<String>,
    #[rename("alvo")]
    #[description("Nome/ID do companheiro, Eco caído ou membro do grupo (ex: lyra, hero)")]
    target: Option<String>,
    #[rename("fila")]
    #[description("Fila (vanguarda/retaguarda) ou slot (0..3) para trocar/eco")]
    row_or_slot: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let user_id_str = author.id.to_string();
    let character = parse_user_character!(ctx, author);
    let account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&user_id_str)
        .await?;

    let raw_action = action
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("status");
    let norm = clear_string(raw_action);

    if matches!(norm.as_str(), "companheiros" | "catalogo" | "listar") {
        ctx.reply(Response::from(build_companions_embed(
            &author, &character, &account,
        )))
        .await?;
        return Ok(());
    }

    if matches!(norm.as_str(), "ecos" | "caidos" | "fallen") {
        ctx.reply(Response::from(build_echoes_embed(
            &author, &character, &account,
        )))
        .await?;
        return Ok(());
    }

    if matches!(norm.as_str(), "recrutar" | "recruit" | "contratar") {
        let Some(ref query) = target else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "informe em **alvo** qual companheiro deseja recrutar (veja `/grupo acao:companheiros`).",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };
        let resolved = find_companion_flexible(query)
            .map(|c| c.id.to_string())
            .unwrap_or_else(|| query.trim().to_string());
        match recruit_companion(&ctx.db(), &user_id_str, &resolved).await {
            Ok(out) => {
                let embed = build_party_status_embed(
                    &author,
                    &out.character,
                    &account,
                    Some(&format!(
                        "🤝 **{}** entrou para o grupo! (Custo: `{} ◎`)",
                        out.companion_name, out.cost_paid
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

    if matches!(norm.as_str(), "eco" | "invocar" | "echo" | "summon") {
        let Some(ref query) = target else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "informe em **alvo** o nome ou ID do herói caído para invocar (veja `/grupo acao:ecos`).",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };
        let Some(fallen_id) = resolve_fallen_echo_id(&account, query) else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!("nenhum herói caído encontrado para `{query}`."),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };
        let row = match parse_row_or_slot(row_or_slot.as_deref()) {
            Ok((_, Some(r))) => r,
            Ok((_, None)) => PartyRow::Backline,
            Err(msg) => {
                ctx.reply(Response::new_user_reply(&author, msg).add_emoji_prefix(emojis::ERROR))
                    .await?;
                return Ok(());
            }
        };
        match recruit_lineage_echo(&ctx.db(), &user_id_str, &fallen_id, row).await {
            Ok(out) => {
                let embed = build_party_status_embed(
                    &author,
                    &out.character,
                    &account,
                    Some(&format!(
                        "👻 Eco de Linhagem (`{}`) invocado na **{}**!",
                        out.echo_member_id,
                        out.row.display_name()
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

    if matches!(
        norm.as_str(),
        "trocar" | "formacao" | "mover" | "swap" | "fila"
    ) {
        let member_id = if let Some(ref query) = target {
            resolve_party_member_id(&character.party.members, query)
                .unwrap_or_else(|| query.trim().to_string())
        } else {
            "hero".to_string()
        };
        let (target_slot, row) = match parse_row_or_slot(row_or_slot.as_deref()) {
            Ok(parsed) => parsed,
            Err(msg) => {
                ctx.reply(Response::new_user_reply(&author, msg).add_emoji_prefix(emojis::ERROR))
                    .await?;
                return Ok(());
            }
        };
        match swap_party_slots(&ctx.db(), &user_id_str, &member_id, target_slot, row).await {
            Ok(party) => {
                let mut updated_char = character.clone();
                updated_char.party = party;
                let embed = build_party_status_embed(
                    &author,
                    &updated_char,
                    &account,
                    Some(&format!("🔄 Formação atualizada para `{member_id}`!")),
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

    if matches!(norm.as_str(), "curar" | "heal" | "reviver") {
        let member_id = target
            .as_deref()
            .and_then(|q| resolve_party_member_id(&character.party.members, q));
        match heal_party(&ctx.db(), &user_id_str, member_id.as_deref()).await {
            Ok(out) => {
                let embed =
                    build_party_status_embed(&author, &out.character, &account, Some(&out.message));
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

    if matches!(norm.as_str(), "dispensar" | "remover" | "dismiss") {
        let Some(ref query) = target else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "informe em **alvo** qual membro deseja dispensar do grupo ativo.",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };
        let member_id = resolve_party_member_id(&character.party.members, query)
            .unwrap_or_else(|| query.trim().to_string());
        match dismiss_party_member(&ctx.db(), &user_id_str, &member_id).await {
            Ok(removed) => {
                let updated = ctx
                    .db()
                    .characters()
                    .get_by_user(&user_id_str)
                    .await?
                    .unwrap_or(character);
                let embed = build_party_status_embed(
                    &author,
                    &updated,
                    &account,
                    Some(&format!("🚪 **{}** deixou o grupo ativo.", removed.name)),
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

    if !matches!(norm.as_str(), "status" | "ver" | "grupo" | "") {
        ctx.reply(
            Response::new_user_reply(
                &author,
                format!("ação `{raw_action}` inválida. Use `status`, `companheiros`, `ecos`, `recrutar`, `eco`, `trocar`, `curar` ou `dispensar`."),
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    }

    let embed = build_party_status_embed(&author, &character, &account, None);
    let msg: Message = ctx
        .send(Response::from(embed).set_components(party_panel_rows("status")))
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
            let Some(click_lock) = acquire_component_action_lock(&mut int_ctx, &author, "grupo")
                .await
                .ok()
                .flatten()
            else {
                continue;
            };

            let Ok(Some(ch)) = int_ctx.db().characters().get_by_user(&user_id_str).await else {
                drop(click_lock);
                break;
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

            let resp = match data.custom_id.as_str() {
                "party_companions" => Response::from(build_companions_embed(&author, &ch, &acc))
                    .set_components(party_panel_rows("companions")),
                "party_echoes" => Response::from(build_echoes_embed(&author, &ch, &acc))
                    .set_components(party_panel_rows("echoes")),
                "party_heal" => match heal_party(&int_ctx.db(), &user_id_str, None).await {
                    Ok(out) => Response::from(build_party_status_embed(
                        &author,
                        &out.character,
                        &acc,
                        Some(&out.message),
                    ))
                    .set_components(party_panel_rows("status")),
                    Err(err) => Response::from(build_party_status_embed(
                        &author,
                        &ch,
                        &acc,
                        Some(&format!("⚠️ {err}")),
                    ))
                    .set_components(party_panel_rows("status")),
                },
                "party_swap_hero" => {
                    match swap_party_slots(&int_ctx.db(), &user_id_str, "hero", None, None).await {
                        Ok(new_party) => {
                            let mut next_ch = ch;
                            next_ch.party = new_party;
                            Response::from(build_party_status_embed(
                                &author,
                                &next_ch,
                                &acc,
                                Some("🔄 Fila do Herói alternada entre Vanguarda e Retaguarda!"),
                            ))
                            .set_components(party_panel_rows("status"))
                        }
                        Err(err) => Response::from(build_party_status_embed(
                            &author,
                            &ch,
                            &acc,
                            Some(&format!("⚠️ {err}")),
                        ))
                        .set_components(party_panel_rows("status")),
                    }
                }
                _ => Response::from(build_party_status_embed(&author, &ch, &acc, None))
                    .set_components(party_panel_rows("status")),
            };

            let _ = int_ctx.update_message(resp).await;
            ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            is_initial = true;
            drop(click_lock);
            let _ = Duration::from_secs(0);
        }
    });

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_row_or_slot_accepts_rows_and_slots() {
        assert_eq!(parse_row_or_slot(None).unwrap(), (None, None));
        assert_eq!(
            parse_row_or_slot(Some("vanguarda")).unwrap(),
            (None, Some(PartyRow::Frontline))
        );
        assert_eq!(
            parse_row_or_slot(Some("retaguarda")).unwrap(),
            (None, Some(PartyRow::Backline))
        );
        assert_eq!(parse_row_or_slot(Some("2")).unwrap(), (Some(2), None));
        assert!(parse_row_or_slot(Some("9")).is_err());
    }
}
