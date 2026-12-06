use std::time::Duration;

use chrono::Utc;
use etheris_core::{IdleSettleMode, IdleStopReason};
use etheris_database::idle_service::{preview_character_idle, settle_character_idle};
use etheris_discord::twilight_model::channel::message::component::ButtonStyle;
use etheris_framework::watcher::WatcherOptions;

use super::build_settlement_embed;
use crate::prelude::*;

#[command("Veja o progresso atual da sua atividade idle offline e resgate recompensas!")]
#[name("idle status")]
#[character_required(true)]
pub async fn idle_status(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let character = parse_user_character!(ctx, author);

    if character.active_idle.is_none() {
        ctx.reply(
            Response::new_user_reply(
                &author,
                "você não possui nenhuma atividade idle ativa no momento.\nUse `/idle iniciar <profissão>` (ou consulte `/profissoes`) para começar a coletar ou produzir offline!",
            )
            .add_emoji_prefix("⏳"),
        )
        .await?;
        return Ok(());
    }

    let account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    let preview = match preview_character_idle(&character, &account.state, Utc::now()) {
        Ok(report) => report,
        Err(err) => {
            ctx.reply(
                Response::new_user_reply(&author, format!("erro ao calcular idle: {err}"))
                    .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        }
    };

    let embed = build_settlement_embed(&author, &preview, true)
        .add_footer_text("Prévia determinística — clique abaixo para resgatar agora");

    let row = ActionRowBuilder::new()
        .add_button(
            ButtonBuilder::new()
                .set_custom_id("claim_continue")
                .set_label("Resgatar e Continuar")
                .set_emoji(Emoji::from_unicode("📦"))
                .set_style(ButtonStyle::Success),
        )
        .add_button(
            ButtonBuilder::new()
                .set_custom_id("claim_stop")
                .set_label("Resgatar e Parar")
                .set_emoji(Emoji::from_unicode("🛑"))
                .set_style(ButtonStyle::Danger),
        );

    let message = ctx
        .send(Response::from(embed).set_components(vec![row]))
        .await?;
    let message_id = message.id;

    tokio::spawn(async move {
        if let Err(err) = handle_idle_status_click(ctx, author, message_id).await {
            tracing::warn!(error = %err, "Failed to handle idle status component interaction");
        }
    });

    Ok(())
}

async fn handle_idle_status_click(
    ctx: CommandContext,
    author: User,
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
        crate::util::acquire_component_action_lock(&mut int_ctx, &author, "idle status").await?
    else {
        return Ok(());
    };

    let mut fresh_character = parse_user_character!(int_ctx, author);
    let mut fresh_account = int_ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    let mode = if data.custom_id == "claim_stop" {
        IdleSettleMode::Stop(IdleStopReason::ManualStop)
    } else {
        IdleSettleMode::Continue
    };

    match settle_character_idle(
        &mut fresh_character,
        &mut fresh_account.state,
        Utc::now(),
        mode,
    ) {
        Ok(report) => {
            int_ctx.db().characters().save(fresh_character).await?;
            int_ctx.db().accounts().save(fresh_account).await?;

            let result_embed = build_settlement_embed(&author, &report, false);
            int_ctx
                .update_message(Response::from(result_embed).remove_all_components())
                .await?;
        }
        Err(err) => {
            int_ctx
                .update_message(
                    Response::new_user_reply(&author, format!("não foi possível resgatar: {err}"))
                        .add_emoji_prefix(emojis::ERROR)
                        .remove_all_components(),
                )
                .await?;
        }
    }

    Ok(())
}
