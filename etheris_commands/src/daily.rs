use etheris_database::session_service::claim_daily;

use crate::prelude::*;

#[command("Pegue um benefício de poder descansar seu personagem a cada 12 horas!")]
#[name("daily")]
#[character_required(true)]
pub async fn daily(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let _character = parse_user_character!(ctx, author);

    match claim_daily(&ctx.db(), &author.id.to_string()).await {
        Ok(outcome) => {
            let party_note = if outcome.revived_members > 0 {
                format!(
                    "\n💚 **{} aliado(s)** do grupo foram reanimados!",
                    outcome.revived_members
                )
            } else {
                String::new()
            };
            ctx.send(
                Response::new_user_reply(
                    &author,
                    format!(
                        "você pegou seu daily e regenerou tudo do seu personagem ao máximo!{party_note}"
                    ),
                )
                .add_emoji_prefix(emojis::SUCCESS),
            )
            .await?;
        }
        Err(err) => {
            ctx.reply(
                Response::new_user_reply(&author, format!("{err}"))
                    .add_emoji_prefix("⌛")
                    .set_ephemeral(),
            )
            .await?;
        }
    }

    Ok(())
}
