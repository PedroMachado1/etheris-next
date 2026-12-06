use std::time::Duration;

use chrono::Utc;
use etheris_core::{AutoFarmSettleMode, AutoFarmStopReason};
use etheris_database::combat_v2_service::{preview_character_autofarm, settle_character_autofarm};
use etheris_discord::twilight_model::channel::message::component::ButtonStyle;
use etheris_framework::watcher::WatcherOptions;

use super::{build_autofarm_embed, persist_autofarm_settle_and_build_embed};
use crate::prelude::*;

#[command("Veja o progresso atual do seu Auto-Farm e resgate recompensas!")]
#[name("autofarm status")]
#[character_required(true)]
pub async fn autofarm_status(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let character = parse_user_character!(ctx, author);

    if character.active_autofarm.is_none() {
        ctx.reply(
            Response::new_user_reply(
                &author,
                "você não possui nenhuma sessão de Auto-Farm ativa.\nVença qualquer inimigo ou Dungeon 1x manualmente e inicie com `/autofarm iniciar alvo:<nome>`!",
            )
            .add_emoji_prefix("🤖"),
        )
        .await?;
        return Ok(());
    }

    let account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    let preview = match preview_character_autofarm(&character, &account.state, Utc::now()) {
        Ok(rep) => rep,
        Err(err) => {
            ctx.reply(
                Response::new_user_reply(&author, format!("erro ao simular Auto-Farm: {err}"))
                    .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        }
    };

    let embed = build_autofarm_embed(&author, &preview, true, None, &[])
        .add_footer_text("Prévia determinística — clique abaixo para resgatar ou parar");

    let row = ActionRowBuilder::new()
        .add_button(
            ButtonBuilder::new()
                .set_custom_id("af_claim_continue")
                .set_label("Resgatar e Continuar")
                .set_emoji(Emoji::from_unicode("📦"))
                .set_style(ButtonStyle::Success),
        )
        .add_button(
            ButtonBuilder::new()
                .set_custom_id("af_claim_stop")
                .set_label("Resgatar e Parar")
                .set_emoji(Emoji::from_unicode("🛑"))
                .set_style(ButtonStyle::Danger),
        );

    let message = ctx
        .send(Response::from(embed).set_components(vec![row]))
        .await?;
    let message_id = message.id;

    tokio::spawn(async move {
        if let Err(err) = handle_autofarm_status_click(ctx, author, message_id).await {
            tracing::warn!(error = %err, "Failed to handle autofarm status component interaction");
        }
    });

    Ok(())
}

async fn handle_autofarm_status_click(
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
        crate::util::acquire_component_action_lock(&mut int_ctx, &author, "autofarm status")
            .await?
    else {
        return Ok(());
    };

    let mut fresh_character = parse_user_character!(int_ctx, author);
    let mut fresh_account = int_ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    let mode = if data.custom_id == "af_claim_stop" {
        AutoFarmSettleMode::Stop(AutoFarmStopReason::ManualStop)
    } else {
        AutoFarmSettleMode::Continue
    };

    match settle_character_autofarm(
        &mut fresh_character,
        &mut fresh_account.state,
        Utc::now(),
        mode,
    ) {
        Ok((report, slayer_rep, relics)) => {
            let result_embed = persist_autofarm_settle_and_build_embed(
                &int_ctx,
                &author,
                fresh_character,
                fresh_account,
                &report,
                &slayer_rep,
                &relics,
            )
            .await?;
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
