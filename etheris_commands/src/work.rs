use etheris_database::session_service::work_city;

use crate::prelude::*;

#[command("Em uma cidade, trabalhe para conseguir alguns orbs!")]
#[name("trabalhar")]
#[character_required(true)]
pub async fn work(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let _character = parse_user_character!(ctx, author);

    match work_city(&ctx.db(), &author.id.to_string()).await {
        Ok(outcome) => {
            ctx.send(
                Response::new_user_reply(
                    &author,
                    format!(
                        "você trabalhou na cidade **{}** e recebeu **{} ◎** ao custo de **{} pontos de ação**!\nVocê ganhou **{} XP em força**, **{} XP em vida** e **{} XP em inteligência**.",
                        outcome.region,
                        outcome.salary,
                        outcome.ap_spent,
                        outcome.strength_xp,
                        outcome.health_xp,
                        outcome.intelligence_xp
                    ),
                )
                .add_emoji_prefix(emojis::ORB),
            )
            .await?;
        }
        Err(err) => {
            ctx.reply(
                Response::new_user_reply(&author, format!("{err}"))
                    .add_emoji_prefix(emojis::ERROR)
                    .set_ephemeral(),
            )
            .await?;
        }
    }

    Ok(())
}
