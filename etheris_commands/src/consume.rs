use etheris_data::items::get_item;
use etheris_database::session_service::consume_or_use_item;

use crate::prelude::*;

#[command("Consuma itens e poções para recuperar Resistência, Vitalidade, Éter ou aliados!")]
#[name("consumir")]
#[character_required(true)]
pub async fn consume(
    mut ctx: CommandContext,
    #[rename("item")]
    #[description("Nome ou ID do item que você quer consumir")]
    item_name: String,
    #[rename("quantidade")]
    #[description("Quantidade de itens que você quer consumir")]
    quantity: Option<i64>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let _character = parse_user_character!(ctx, author);
    let quantity = quantity.unwrap_or(1).clamp(1, i32::MAX as i64) as usize;

    match consume_or_use_item(
        &ctx.db(),
        &author.id.to_string(),
        &item_name,
        quantity,
        None,
    )
    .await
    {
        Ok(outcome) => {
            let emoji = get_item(&outcome.item_id)
                .map(|i| format!("😋{}", i.emoji))
                .unwrap_or_else(|| "😋".to_string());
            let mut extras = Vec::new();
            if outcome.health_healed > 0 {
                extras.push(format!("{} `+{}`", emojis::HEALTH, outcome.health_healed));
            }
            if outcome.ether_healed > 0 {
                extras.push(format!("{} `+{}`", emojis::ETHER, outcome.ether_healed));
            }
            if outcome.revived_members > 0 {
                extras.push(format!(
                    "💚 `{} aliado(s) reanimado(s)`",
                    outcome.revived_members
                ));
            }
            let detail = if extras.is_empty() {
                outcome.message
            } else {
                format!(
                    "você consumiu **{}x {}**! {}",
                    outcome.quantity,
                    outcome.display_name,
                    extras.join(", ")
                )
            };
            ctx.send(Response::new_user_reply(&author, detail).add_emoji_prefix(emoji))
                .await?;
        }
        Err(err) => {
            ctx.reply(
                Response::new_user_reply(&author, format!("{err}")).add_emoji_prefix(emojis::ERROR),
            )
            .await?;
        }
    }

    Ok(())
}
