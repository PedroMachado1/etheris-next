use std::time::Duration;

use etheris_core::{compute_ending_lineage_bonuses, CombatStyle};
use etheris_data::{items, personality::Personality};
use etheris_database::session_service::{
    create_character_for_user, CreateCharacterInput, SessionError,
};
use etheris_discord::twilight_model::channel::message::component::ButtonStyle;
use etheris_framework::{util::make_multiple_rows, watcher::WatcherOptions};
use tokio_stream::StreamExt;

use crate::prelude::*;

fn parse_combat_style_flexible(raw: &str) -> Option<CombatStyle> {
    let norm = clear_string(raw.trim()).replace(['-', '_'], " ");
    match norm.as_str() {
        "melee" | "corpo a corpo" | "corpo" | "espada" | "guerreiro" => Some(CombatStyle::Melee),
        "ranged" | "distancia" | "arco" | "arqueiro" => Some(CombatStyle::Ranged),
        "ether" | "eter" | "cajado" | "mago" | "arcano" => Some(CombatStyle::Ether),
        _ => None,
    }
}

#[command("Registre seu personagem em Etheris!")]
#[name("registrar")]
pub async fn register(
    mut ctx: CommandContext,
    #[rename("nome")]
    #[description("O nome do seu personagem")]
    #[min_max_length(2, 32)]
    name: String,
    #[rename("estilo")]
    #[description("Estilo inicial opcional: melee, ranged ou ether")]
    style_input: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let initial_style = match style_input.as_deref() {
        Some(raw) => {
            let Some(style) = parse_combat_style_flexible(raw) else {
                ctx.reply(
                    Response::new_user_reply(
                        &author,
                        format!(
                            "estilo `{raw}` inválido. Opções: `melee` (Corpo-a-Corpo), `ranged` (Distância) ou `ether` (Éter)."
                        ),
                    )
                    .add_emoji_prefix(emojis::ERROR)
                    .set_ephemeral(),
                )
                .await?;
                return Ok(());
            };
            Some(style)
        }
        None => None,
    };

    if ctx.db().characters().is_user_registered(author.id).await? {
        ctx.reply(
            Response::new_user_reply(
                &author,
                "você já possui um personagem registrado! Use **/perfil** para ver ele.",
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    }

    let (message_id, buttons) = send_personalities_prompt(&mut ctx, &author, &name).await?;

    tokio::spawn(async move {
        if let Err(err) =
            finish_registration(ctx, author, name, initial_style, buttons, message_id).await
        {
            tracing::error!(error = %err, "Failed to finish character registration");
        }
    });

    Ok(())
}

const MAX_PERSONALITIES: usize = 3;

async fn send_personalities_prompt(
    ctx: &mut CommandContext,
    author: &User,
    character_name: &str,
) -> anyhow::Result<(Id<MessageMarker>, Vec<ButtonBuilder>)> {
    let buttons = Personality::LIST
        .iter()
        .map(|p| {
            ButtonBuilder::new()
                .set_label(p.to_string())
                .set_custom_id(p.to_string())
        })
        .collect::<Vec<_>>();
    let rows = make_multiple_rows(buttons.clone());

    let message = ctx
        .send(
            Response::new_user_reply(
                author,
                format!(
                    "escolha {MAX_PERSONALITIES} traços de personalidade para o seu personagem **{character_name}**:"
                ),
            )
            .set_components(rows),
        )
        .await?;

    Ok((message.id, buttons))
}

fn style_selection_rows() -> Vec<ActionRowBuilder> {
    make_multiple_rows(vec![
        ButtonBuilder::new()
            .set_custom_id("reg_style:melee")
            .set_label("Corpo-a-Corpo (Espada · Vanguarda)")
            .set_emoji(Emoji::from_unicode("⚔️"))
            .set_style(ButtonStyle::Danger),
        ButtonBuilder::new()
            .set_custom_id("reg_style:ranged")
            .set_label("Distância (Arco · Retaguarda)")
            .set_emoji(Emoji::from_unicode("🏹"))
            .set_style(ButtonStyle::Success),
        ButtonBuilder::new()
            .set_custom_id("reg_style:ether")
            .set_label("Éter (Cajado · Retaguarda)")
            .set_emoji(Emoji::from_unicode("🔮"))
            .set_style(ButtonStyle::Primary),
    ])
}

async fn finish_registration(
    ctx: CommandContext,
    author: User,
    name: String,
    initial_style: Option<CombatStyle>,
    mut buttons: Vec<ButtonBuilder>,
    message_id: Id<MessageMarker>,
) -> anyhow::Result<()> {
    let mut personalities: [Option<Personality>; MAX_PERSONALITIES] = Default::default();
    let mut index = 0;
    let mut latest_ctx: Option<CommandContext> = None;

    let author_id = author.id;
    {
        let stream = ctx.watcher.create_component_stream(
            message_id,
            move |int| int.author_id() == Some(author_id),
            WatcherOptions {
                timeout: Duration::from_secs(256),
            },
        );

        tokio::pin!(stream);

        while let Some(Ok(input)) = stream.next().await {
            let data = input.parse_message_component_data()?;

            let Some(personality) = Personality::LIST
                .iter()
                .find(|p| p.to_string() == data.custom_id)
                .copied()
            else {
                continue;
            };
            personalities[index] = Some(personality);
            index += 1;

            let exclusive_personalities = personalities
                .iter()
                .filter_map(|p| p.map(|p| p.exclusive_personality()))
                .flatten()
                .copied()
                .collect::<Vec<_>>();

            buttons = buttons
                .iter()
                .map(|b| {
                    let data = b.data.clone();
                    let button_selected = personalities
                        .iter()
                        .any(|p| p.is_some_and(|p| Some(p.to_string()) == data.custom_id));
                    let exclusive_ed = exclusive_personalities
                        .iter()
                        .any(|p| Some(p.to_string()) == data.custom_id);

                    b.clone()
                        .set_disabled(exclusive_ed || button_selected || index == MAX_PERSONALITIES)
                        .set_style(if button_selected {
                            ButtonStyle::Success
                        } else {
                            ButtonStyle::Secondary
                        })
                })
                .collect();

            let mut int_ctx = CommandContext::from_with_interaction(&ctx, Box::new(input));
            if index == MAX_PERSONALITIES && initial_style.is_none() {
                let chosen_list = personalities
                    .iter()
                    .flatten()
                    .map(|p| format!("**{p}**"))
                    .collect::<Vec<_>>()
                    .join(", ");
                int_ctx
                    .update_message(
                        Response::new_user_reply(
                            &author,
                            format!(
                                "personalidades selecionadas para **{name}**: {chosen_list}.\nAgora escolha seu **Estilo de Combate Inicial** *(define sua arma inicial, habilidade e fila no grupo)*:"
                            ),
                        )
                        .set_components(style_selection_rows()),
                    )
                    .await?;
            } else {
                int_ctx
                    .update_message(
                        Response::default().set_components(make_multiple_rows(buttons.clone())),
                    )
                    .await?;
            }
            latest_ctx = Some(int_ctx);

            if index == MAX_PERSONALITIES {
                break;
            }
        }
    }

    let mut valid_personalities = Vec::with_capacity(MAX_PERSONALITIES);
    for p in personalities {
        if let Some(personality) = p {
            valid_personalities.push(personality);
        } else {
            return Ok(());
        }
    }

    let combat_style = if let Some(style) = initial_style {
        style
    } else {
        let Ok(Some(style_click)) = ctx
            .watcher
            .await_single_component(
                message_id,
                move |int| int.author_id() == Some(author_id),
                WatcherOptions {
                    timeout: Duration::from_secs(180),
                },
            )
            .await
        else {
            return Ok(());
        };
        let data = style_click.parse_message_component_data()?;
        let chosen = match data.custom_id.as_str() {
            "reg_style:ranged" => CombatStyle::Ranged,
            "reg_style:ether" => CombatStyle::Ether,
            _ => CombatStyle::Melee,
        };
        let mut int_ctx = CommandContext::from_with_interaction(&ctx, Box::new(style_click));
        int_ctx
            .update_message(
                Response::new_user_reply(
                    &author,
                    format!(
                        "criando **{name}** no estilo {} **{}**...",
                        chosen.emoji(),
                        chosen.display_name()
                    ),
                )
                .remove_all_components(),
            )
            .await?;
        latest_ctx = Some(int_ctx);
        chosen
    };

    let mut reply_ctx = latest_ctx.unwrap_or(ctx);

    let user_lock = match reply_ctx
        .client
        .try_lock_user_for_timeout(author.id, "registrar", Duration::from_millis(1500))
        .await
    {
        Ok(guard) => guard,
        Err(active) => {
            reply_ctx
                .reply(
                    Response::new_user_reply(
                        &author,
                        format_busy_command_message(active.as_deref()),
                    )
                    .add_emoji_prefix(emojis::ERROR)
                    .set_ephemeral(),
                )
                .await?;
            return Ok(());
        }
    };

    let outcome = match create_character_for_user(
        &reply_ctx.db(),
        &author.id.to_string(),
        CreateCharacterInput {
            name: name.clone(),
            personalities: valid_personalities,
            combat_style,
            appearance: None,
        },
    )
    .await
    {
        Ok(o) => o,
        Err(SessionError::AlreadyHasCharacter) => {
            drop(user_lock);
            reply_ctx
                .reply(
                    Response::new_user_reply(
                        &author,
                        "você já possui um personagem registrado! Use **/perfil** para ver ele.",
                    )
                    .add_emoji_prefix(emojis::ERROR),
                )
                .await?;
            return Ok(());
        }
        Err(err) => {
            drop(user_lock);
            reply_ctx
                .reply(
                    Response::new_user_reply(&author, format!("{err}"))
                        .add_emoji_prefix(emojis::ERROR),
                )
                .await?;
            return Ok(());
        }
    };
    drop(user_lock);

    let generation = outcome.account.state.generation;
    let inherited_count = outcome.inherited_recipes_count;
    let starting_orbs = outcome.starting_orbs;
    let ending_bonuses = compute_ending_lineage_bonuses(&outcome.account.state.unlocked_endings);
    let weapon_label = items::get_item(outcome.starter_weapon_id)
        .map(|i| format!("{} **{}**", i.emoji, i.display_name))
        .unwrap_or_else(|| format!("`{}`", outcome.starter_weapon_id));

    let orbs_note = if starting_orbs > 0 {
        format!(" e **+{} ◎** iniciais", starting_orbs.to_readable_string())
    } else {
        String::new()
    };
    let ending_note = if !outcome.account.state.unlocked_endings.is_empty() {
        format!(
            " ({} final(is) desbloqueado(s), +{:.0}% XP)",
            outcome.account.state.unlocked_endings.len(),
            ending_bonuses.xp_multiplier_bonus * 100.0
        )
    } else {
        String::new()
    };
    let lineage_note = if inherited_count > 0 || starting_orbs > 0 {
        format!(
            "\n📜 **Herança da Linhagem (Geração #{generation}{ending_note}):** {inherited_count} receita(s) preservada(s) no seu Livro de Receitas{orbs_note}."
        )
    } else {
        format!("\n🧬 **Linhagem:** Geração #{generation} iniciada{ending_note}.")
    };

    reply_ctx
        .reply(
            Response::new_user_reply(
                &author,
                format!(
                    "você registrou o personagem **{}** ({} **{}**) com sucesso!\n🗡️ **Equipamento Inicial:** {weapon_label} · 🎒 **Provisões:** `10` (+2 Rações)\n🗺️ **Grid & Grupo 2x2:** inicializados e sincronizados com o Cockpit Web!{lineage_note}\n\nUse **/perfil**, **/explorar**, **/grupo** e **/aprender** para começar sua jornada (ou **/tutorial** para o guia completo)!",
                    outcome.character.name,
                    combat_style.emoji(),
                    combat_style.display_name(),
                ),
            )
            .add_emoji_prefix(emojis::SUCCESS),
        )
        .await?;

    Ok(())
}
