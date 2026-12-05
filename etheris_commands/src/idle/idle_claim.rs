use chrono::Utc;
use etheris_core::{IdleSettleMode, IdleStopReason};
use etheris_database::idle_service::settle_character_idle;

use super::build_settlement_embed;
use crate::prelude::*;

#[command("Resgate os itens e XP acumulados da sua atividade idle!")]
#[name("idle resgatar")]
#[character_required(true)]
pub async fn idle_claim(
    mut ctx: CommandContext,
    #[rename("parar")]
    #[description("Se verdadeiro, encerra a atividade após resgatar (padrão: falso)")]
    stop: Option<bool>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let mut character = parse_user_character!(ctx, author);
    let mut account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    let mode = if stop.unwrap_or(false) {
        IdleSettleMode::Stop(IdleStopReason::ManualStop)
    } else {
        IdleSettleMode::Continue
    };

    match settle_character_idle(&mut character, &mut account.state, Utc::now(), mode) {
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
