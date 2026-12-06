use std::time::Duration;

use chrono::Utc;
use etheris_core::{
    actions_for_profession, compute_action_modifiers, find_action_in_profession, ProfessionKind,
};
use etheris_database::account_model::AccountModel;
use etheris_database::idle_service::{start_character_idle, world_region_to_core};
use etheris_discord::twilight_model::channel::message::component::ButtonStyle;
use etheris_framework::{util::make_multiple_rows, watcher::WatcherOptions};

use super::{build_settlement_embed, format_item_map};
use crate::prelude::*;

#[command("Inicie uma atividade de profissão em modo idle offline!")]
#[name("idle iniciar")]
#[character_required(true)]
pub async fn idle_start(
    mut ctx: CommandContext,
    #[rename("profissao")]
    #[description("Profissão desejada (ex: mineracao, pesca, ferraria, culinaria, astrologia)")]
    profession_input: String,
    #[rename("acao")]
    #[description("Ação/nó/receita específica (opcional: sem informar, mostra os botões)")]
    action_input: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let Some(profession) = ProfessionKind::from_str_flexible(&profession_input) else {
        let options = ProfessionKind::ALL
            .iter()
            .map(|p| format!("{} **{}**", p.emoji(), p.display_name()))
            .collect::<Vec<_>>()
            .join(", ");
        ctx.reply(
            Response::new_user_reply(
                &author,
                format!("profissão não encontrada: `{profession_input}`.\nProfissões válidas: {options}"),
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    };

    let character = parse_user_character!(ctx, author);
    if character.active_autofarm.is_some() {
        ctx.reply(
            Response::new_user_reply(
                &author,
                "você possui uma sessão de Auto-Farm ativa! Encerre com **/autofarm parar** antes de iniciar uma profissão idle.",
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    }
    let account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;
    let core_region = world_region_to_core(character.region);

    if let Some(query) = action_input {
        let Some(action) = find_action_in_profession(profession, &query) else {
            let valid = actions_for_profession(profession)
                .iter()
                .map(|a| format!("`{}` ({})", a.id, a.display_name))
                .collect::<Vec<_>>()
                .join(", ");
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!(
                        "ação `{query}` não encontrada em **{}**.\nOpções: {valid}",
                        profession.display_name()
                    ),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };
        finish_start_idle(
            &mut ctx, &author, character, account, profession, action.id, false,
        )
        .await?;
        return Ok(());
    }

    let actions = actions_for_profession(profession);
    let char_level = character.professions.level(profession);
    let stock = character.inventory_stock_map();

    let mut lines = Vec::new();
    let mut buttons = Vec::new();

    for action in actions.iter() {
        let mods = compute_action_modifiers(&account.state, action, core_region);
        let level_ok = char_level >= action.required_level;
        let biome_ok = action.is_available_in_region(core_region);
        let stock_ok = action
            .inputs
            .iter()
            .all(|i| stock.get(i.item_id).copied().unwrap_or(0) >= i.quantity);
        let available = level_ok && biome_ok && stock_ok;

        let lock_reason = if !level_ok {
            format!("🔒 Nv {}", action.required_level)
        } else if !biome_ok {
            "🚫 Bioma".to_string()
        } else if !stock_ok {
            "📦 Sem insumos".to_string()
        } else {
            format!("✅ {:.1}s", mods.effective_interval_ms as f64 / 1000.0)
        };

        let inputs_text = if action.inputs.is_empty() {
            String::new()
        } else {
            let reqs = action
                .inputs
                .iter()
                .map(|i| {
                    let name = items::get_item(i.item_id)
                        .map(|item| format!("{} {}", item.emoji, item.display_name))
                        .unwrap_or_else(|| i.item_id.to_string());
                    format!("{}x {name}", i.quantity)
                })
                .collect::<Vec<_>>()
                .join(" + ");
            format!(" · Insumos: {reqs}")
        };

        lines.push(format!(
            "• **{}** (`{}`) — Nv {} · `{}`{inputs_text}",
            action.display_name, action.id, action.required_level, lock_reason
        ));

        let mut label = action.display_name.to_string();
        if label.chars().count() > 35 {
            label = format!("{}...", label.chars().take(32).collect::<String>());
        }

        buttons.push(
            ButtonBuilder::new()
                .set_custom_id(action.id)
                .set_label(label)
                .set_style(if available {
                    ButtonStyle::Primary
                } else {
                    ButtonStyle::Secondary
                })
                .set_disabled(!available),
        );
    }

    let embed = EmbedBuilder::new_common()
        .set_color(Color::BLUE)
        .set_author_to_user(&author)
        .set_title(format!(
            "{} {} — Escolha uma atividade (Nv {})",
            profession.emoji(),
            profession.display_name(),
            char_level
        ))
        .set_description(format!(
            "📍 **Região atual:** {} ({})\n\n{}",
            character.region,
            character.region.kind(),
            lines.join("\n")
        ))
        .add_footer_text("Clique em uma ação disponível para iniciar o idle");

    let has_available = crate::util::has_enabled_button(&buttons);
    let rows = make_multiple_rows(buttons);
    let message = ctx.send(Response::from(embed).set_components(rows)).await?;

    if !has_available {
        return Ok(());
    }

    let message_id = message.id;
    tokio::spawn(async move {
        if let Err(err) = handle_idle_start_click(ctx, author, profession, message_id).await {
            tracing::warn!(error = %err, "Failed to handle idle start component interaction");
        }
    });

    Ok(())
}

async fn handle_idle_start_click(
    ctx: CommandContext,
    author: User,
    profession: ProfessionKind,
    message_id: Id<MessageMarker>,
) -> anyhow::Result<()> {
    let author_id = author.id;
    let Ok(Some(collected)) = ctx
        .watcher
        .await_single_component(
            message_id,
            move |interaction| interaction.author_id() == Some(author_id),
            WatcherOptions {
                timeout: Duration::from_secs(60),
            },
        )
        .await
    else {
        return Ok(());
    };

    let data = collected.parse_message_component_data()?;
    let mut int_ctx = CommandContext::from_with_interaction(&ctx, Box::new(collected));

    let Some(_user_lock) =
        crate::util::acquire_component_action_lock(&mut int_ctx, &author, "idle iniciar").await?
    else {
        return Ok(());
    };

    let character = parse_user_character!(int_ctx, author);
    if character.active_autofarm.is_some() {
        int_ctx
            .reply(
                Response::new_user_reply(
                    &author,
                    "você possui uma sessão de Auto-Farm ativa! Encerre com **/autofarm parar** antes de iniciar uma profissão idle.",
                )
                .add_emoji_prefix(emojis::ERROR)
                .set_ephemeral(),
            )
            .await?;
        return Ok(());
    }
    let account = int_ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    finish_start_idle(
        &mut int_ctx,
        &author,
        character,
        account,
        profession,
        &data.custom_id,
        true,
    )
    .await
}

async fn finish_start_idle(
    ctx: &mut CommandContext,
    author: &User,
    mut character: CharacterModel,
    mut account: AccountModel,
    profession: ProfessionKind,
    chosen_action_id: &str,
    came_from_button: bool,
) -> anyhow::Result<()> {
    match start_character_idle(
        &mut character,
        &mut account.state,
        chosen_action_id,
        Utc::now(),
    ) {
        Ok((prev_report, new_session)) => {
            ctx.db().characters().save(character).await?;
            ctx.db().accounts().save(account).await?;

            let action = etheris_core::get_action(&new_session.action_id).unwrap();
            let mut embeds = Vec::new();
            if let Some(prev) = prev_report {
                if prev.cycles_completed > 0 || !prev.produced_items.is_empty() {
                    embeds.push(build_settlement_embed(author, &prev, false));
                }
            }

            let confirm = EmbedBuilder::new_common()
                .set_color(Color::GREEN)
                .set_author_to_user(author)
                .set_title(format!(
                    "{} Idle Iniciado — {}",
                    profession.emoji(),
                    action.display_name
                ))
                .set_description(format!(
                    "**Profissão:** {}\n**Ação:** `{}`\n**Local:** {}\n\nO progresso acumula automaticamente mesmo offline! Use `/idle status` ou `/idle resgatar` quando quiser coletar.",
                    profession.display_name(),
                    action.id,
                    new_session.region.display_name(),
                ))
                .add_inlined_field(
                    "Produz por ciclo",
                    {
                        let out_label = items::get_item(action.output_item_id)
                            .map(|item| format!("{} {}", item.emoji, item.display_name))
                            .unwrap_or_else(|| action.output_item_id.to_string());
                        format!("**{}x** {out_label} (+{} XP)", action.output_quantity, action.base_xp)
                    },
                )
                .add_inlined_field(
                    "Insumos necessários",
                    if action.inputs.is_empty() {
                        "Nenhum".to_string()
                    } else {
                        let map = action
                            .inputs
                            .iter()
                            .map(|i| (i.item_id.to_string(), i.quantity))
                            .collect();
                        format_item_map(&map)
                    },
                );
            embeds.push(confirm);

            if came_from_button {
                ctx.update_message(Response::from_embeds(embeds).remove_all_components())
                    .await?;
            } else {
                ctx.reply(Response::from_embeds(embeds)).await?;
            }
        }
        Err(err) => {
            let err_response =
                Response::new_user_reply(author, format!("não foi possível iniciar: {err}"))
                    .add_emoji_prefix(emojis::ERROR);
            if came_from_button {
                let cleared = Response {
                    embeds: Some(vec![]),
                    ..err_response.remove_all_components()
                };
                ctx.update_message(cleared).await?;
            } else {
                ctx.reply(err_response).await?;
            }
        }
    }

    Ok(())
}
