use etheris_core::MAX_RELIC_VAULT_SLOTS;

use crate::prelude::*;

#[command("Inspecione os 3 slots permanentes do seu Baú de Relíquias!")]
#[name("reliquias")]
pub async fn relics(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    let mut embed = EmbedBuilder::new_common()
        .set_color(Color::LIGHT_YELLOW)
        .set_author_to_user(&author)
        .set_title(format!(
            "Baú de Relíquias ({}/{})",
            account.state.relic_vault.len(),
            MAX_RELIC_VAULT_SLOTS
        ))
        .set_description(
            "Relíquias guardadas neste baú sobrevivem permanentemente à morte do personagem e podem ser usadas por gerações futuras.",
        );

    for slot in 0..MAX_RELIC_VAULT_SLOTS {
        if let Some(relic) = account.state.relic_vault.get(slot) {
            embed = embed.add_not_inlined_field(
                format!("Slot #{} — {} ({})", slot + 1, relic.display_name, relic.rarity),
                &relic.passive_description,
            );
        } else {
            embed = embed.add_not_inlined_field(
                format!("Slot #{}", slot + 1),
                "*[Slot Vazio]*",
            );
        }
    }

    ctx.reply(Response::from(embed)).await?;
    Ok(())
}
