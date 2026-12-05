use etheris_data::{
    appearance::{FACE_COSMETICS, HEAD_COSMETICS},
    items::CosmeticKind,
};
use etheris_database::equipment_service::equip_character_item;

use crate::{equipment::format_delta_block, prelude::*};

#[command("Equipe um equipamento, arma, relíquia ou item cosmético no seu personagem!")]
#[name("equipar")]
#[character_required(true)]
pub async fn equip(
    mut ctx: CommandContext,
    #[rename("item")]
    #[description("Nome, ID ou índice (#1) do equipamento/relíquia/cosmético")]
    item_query: String,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let mut character = parse_user_character!(ctx, author);

    // Keep visual cosmetics 100% isolated in character.appearance
    if let Some(data_item) = items::get_item_by_name(&item_query) {
        if let Some(cosmetic_properties) = data_item.cosmetic_properties {
            if !character.has_item(&data_item, 1) {
                ctx.reply(
                    Response::new_user_reply(
                        &author,
                        "você não possui esse cosmético no inventário!",
                    )
                    .add_emoji_prefix(emojis::ERROR),
                )
                .await?;
                return Ok(());
            }

            let cosmetic = match cosmetic_properties.kind {
                CosmeticKind::Face => FACE_COSMETICS
                    .iter()
                    .find(|c| c.name == cosmetic_properties.cosmetic_identifier),
                CosmeticKind::Head => HEAD_COSMETICS
                    .iter()
                    .find(|c| c.name == cosmetic_properties.cosmetic_identifier),
            };

            let Some(cosmetic) = cosmetic else {
                ctx.reply(
                    Response::new_user_reply(
                        &author,
                        format!(
                            "algo deu errado ao encontrar o cosmético `{:?}-{}`.",
                            cosmetic_properties.kind, cosmetic_properties.cosmetic_identifier
                        ),
                    )
                    .add_emoji_prefix(emojis::ERROR),
                )
                .await?;
                return Ok(());
            };

            match cosmetic_properties.kind {
                CosmeticKind::Face => {
                    if let Some(old_item) =
                        crate::unequip::get_cosmetic_item(&character.appearance.face_cosmetic)
                    {
                        character.add_item(old_item, 1, Some(old_item.default_values.into()));
                    }
                    character.appearance.face_cosmetic = (*cosmetic).into();
                }
                CosmeticKind::Head => {
                    if let Some(old_item) =
                        crate::unequip::get_cosmetic_item(&character.appearance.head_cosmetic)
                    {
                        character.add_item(old_item, 1, Some(old_item.default_values.into()));
                    }
                    character.appearance.head_cosmetic = (*cosmetic).into();
                }
            }

            character.remove_item(data_item, 1);
            ctx.db().characters().save(character).await?;

            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!(
                        "você equipou o cosmético **{}** na sua aparência!",
                        data_item.display_name
                    ),
                )
                .add_emoji_prefix(data_item.emoji),
            )
            .await?;
            return Ok(());
        }
    }

    match equip_character_item(&mut character, &item_query) {
        Ok(outcome) => {
            ctx.db().characters().save(character).await?;

            let mut desc = format!(
                "**Slot:** {} {}\n**Equipado:** **{}**",
                outcome.slot.emoji(),
                outcome.slot.display_name(),
                outcome.equipped_label
            );
            if let Some(swapped) = &outcome.swapped_out_label {
                desc.push_str(&format!("\n**Trocado / Devolvido:** `{swapped}`"));
            }

            let embed = EmbedBuilder::new_common()
                .set_color(Color::LIGHT_GREEN)
                .set_author_to_user(&author)
                .set_title(format!("{} Equipamento Atualizado!", outcome.slot.emoji()))
                .set_description(desc)
                .add_not_inlined_field(
                    "Variação de Atributos (Delta)",
                    format_delta_block(&outcome.delta),
                )
                .add_footer_text("Use /equipamentos para inspecionar todos os 8 slots");

            ctx.reply(Response::from(embed)).await?;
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
