use etheris_database::session_service::rest_character;

use crate::prelude::*;

#[command("Descanse e alcance seu potencial máximo outra vez!")]
#[name("descansar")]
#[character_required(true)]
pub async fn rest(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let _character = parse_user_character!(ctx, author);

    match rest_character(&ctx.db(), &author.id.to_string()).await {
        Ok(outcome) => {
            let party_note = if outcome.revived_members > 0 {
                format!(
                    "\n💚 **{} aliado(s)** incapacitado(s) do grupo também foram reanimados!",
                    outcome.revived_members
                )
            } else {
                String::new()
            };
            ctx.send(
                Response::new_user_reply(
                    &author,
                    format!("você descansou e retornou ao seu potencial máximo!{party_note}"),
                )
                .add_emoji_prefix(emojis::STAMINA),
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
