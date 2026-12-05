use chrono::Utc;
use etheris_core::{AutoFarmSettleMode, AutoFarmStopReason};
use etheris_database::combat_v2_service::settle_character_autofarm;

use super::persist_autofarm_settle_and_build_embed;
use crate::prelude::*;

#[command("Resgate os abates, Orbs, XP e itens do seu Auto-Farm ativo!")]
#[name("autofarm resgatar")]
#[character_required(true)]
pub async fn autofarm_claim(
    mut ctx: CommandContext,
    #[rename("parar")]
    #[description("Se verdadeiro, encerra a sessão após resgatar (padrão: falso)")]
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
        AutoFarmSettleMode::Stop(AutoFarmStopReason::ManualStop)
    } else {
        AutoFarmSettleMode::Continue
    };

    match settle_character_autofarm(&mut character, &mut account.state, Utc::now(), mode) {
        Ok((report, slayer_rep, relics)) => {
            let embed = persist_autofarm_settle_and_build_embed(
                &ctx,
                &author,
                character,
                account,
                &report,
                &slayer_rep,
                &relics,
            )
            .await?;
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
