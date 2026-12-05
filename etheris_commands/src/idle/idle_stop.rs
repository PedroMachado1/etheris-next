use chrono::Utc;
use etheris_core::{IdleSettleMode, IdleStopReason};
use etheris_database::idle_service::settle_character_idle;

use super::build_settlement_embed;
use crate::prelude::*;

#[command("Resgate o progresso e encerre sua atividade idle atual!")]
#[name("idle parar")]
#[character_required(true)]
pub async fn idle_stop(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let mut character = parse_user_character!(ctx, author);
    let mut account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    match settle_character_idle(
        &mut character,
        &mut account.state,
        Utc::now(),
        IdleSettleMode::Stop(IdleStopReason::ManualStop),
    ) {
        Ok(report) => {
            ctx.db().characters().save(character).await?;
            ctx.db().accounts().save(account).await?;

            let embed = build_settlement_embed(&author, &report, false);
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

    Ok(())
}
