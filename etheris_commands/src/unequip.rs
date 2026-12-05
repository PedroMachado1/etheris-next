use etheris_core::EquipmentSlot;
use etheris_data::{
    appearance::Cosmetic,
    items::{Item, ALL_ITEMS},
};
use etheris_database::equipment_service::{
    unequip_all_character_equipment, unequip_character_slot,
};

use crate::{equipment::format_delta_block, prelude::*};

fn clear_cosmetics(character: &mut CharacterModel) -> Vec<&'static str> {
    let mut removed = Vec::new();
    if let Some(item) = get_cosmetic_item(&character.appearance.face_cosmetic) {
        removed.push(item.display_name);
        character.add_item(item, 1, Some(item.default_values.into()));
    }
    if let Some(item) = get_cosmetic_item(&character.appearance.head_cosmetic) {
        removed.push(item.display_name);
        character.add_item(item, 1, Some(item.default_values.into()));
    }
    character.appearance.face_cosmetic = Cosmetic::default();
    character.appearance.head_cosmetic = Cosmetic::default();
    removed
}

#[command("Desequipe um slot específico, todos os equipamentos ou cosméticos!")]
#[name("desequipar")]
#[character_required(true)]
pub async fn unequip(
    mut ctx: CommandContext,
    #[rename("slot")]
    #[description("Slot para remover (ex: arma, peitoral, anel, cosmeticos, equipamentos, tudo)")]
    slot_input: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let mut character = parse_user_character!(ctx, author);

    let mode = slot_input
        .as_deref()
        .map(|s| clear_string(s.trim()))
        .unwrap_or_else(|| "tudo".to_string());

    if matches!(mode.as_str(), "cosmeticos" | "cosmetico" | "aparencia") {
        let cosmetics = clear_cosmetics(&mut character);
        if cosmetics.is_empty() {
            ctx.reply(
                Response::new_user_reply(&author, "você não está vestindo nenhum cosmético.")
                    .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        }
        ctx.db().characters().save(character).await?;
        ctx.reply(
            Response::new_user_reply(
                &author,
                format!("cosméticos removidos: **{}**.", cosmetics.join("**, **")),
            )
            .add_emoji_prefix(emojis::SUCCESS),
        )
        .await?;
        return Ok(());
    }

    if matches!(mode.as_str(), "equipamentos" | "gear") {
        let outcomes = unequip_all_character_equipment(&mut character);
        if outcomes.is_empty() {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "nenhum dos 8 slots de equipamento está ocupado.",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        }
        ctx.db().characters().save(character).await?;
        let removed_list = outcomes
            .iter()
            .map(|o| {
                format!(
                    "• {} **{}:** `{}`",
                    o.slot.emoji(),
                    o.slot.display_name(),
                    o.removed_label
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        ctx.reply(Response::from(
            EmbedBuilder::new_common()
                .set_color(Color::ORANGE)
                .set_author_to_user(&author)
                .set_title("Equipamentos Desequipados")
                .set_description(removed_list),
        ))
        .await?;
        return Ok(());
    }

    if matches!(mode.as_str(), "tudo" | "all" | "") {
        let eq_outcomes = unequip_all_character_equipment(&mut character);
        let cosmetics = clear_cosmetics(&mut character);
        if eq_outcomes.is_empty() && cosmetics.is_empty() {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "você não possui nenhum equipamento ou cosmético equipado.",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        }
        ctx.db().characters().save(character).await?;

        let mut parts = eq_outcomes
            .iter()
            .map(|o| {
                format!(
                    "• {} **{}:** `{}`",
                    o.slot.emoji(),
                    o.slot.display_name(),
                    o.removed_label
                )
            })
            .collect::<Vec<_>>();
        if !cosmetics.is_empty() {
            parts.push(format!("• 🎨 **Cosméticos:** `{}`", cosmetics.join(", ")));
        }
        let embed = EmbedBuilder::new_common()
            .set_color(Color::ORANGE)
            .set_author_to_user(&author)
            .set_title("Tudo Desequipado")
            .set_description(parts.join("\n"))
            .add_footer_text(
                "Peças evoluídas foram preservadas na reserva; base voltou ao /inventário.",
            );

        ctx.reply(Response::from(embed)).await?;
        return Ok(());
    }

    let raw_slot = slot_input.as_deref().unwrap_or_default();
    let Some(slot) = EquipmentSlot::from_str_flexible(raw_slot) else {
        let valid = EquipmentSlot::ALL
            .iter()
            .map(|s| format!("{} `{}`", s.emoji(), s.display_name()))
            .collect::<Vec<_>>()
            .join(" · ");
        ctx.reply(
            Response::new_user_reply(
                &author,
                format!("slot `{raw_slot}` não reconhecido.\nOpções: {valid}, `cosmeticos`, `equipamentos`, `tudo`"),
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    };

    match unequip_character_slot(&mut character, slot) {
        Ok(outcome) => {
            ctx.db().characters().save(character).await?;
            let embed = EmbedBuilder::new_common()
                .set_color(Color::ORANGE)
                .set_author_to_user(&author)
                .set_title(format!(
                    "{} Slot Desequipado — {}",
                    slot.emoji(),
                    slot.display_name()
                ))
                .set_description(format!(
                    "**Removido:** `{}`\n*Devolvido ao inventário/reserva.*",
                    outcome.removed_label
                ))
                .add_not_inlined_field(
                    "Alteração de Atributos",
                    format_delta_block(&outcome.delta),
                );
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

pub(crate) fn get_cosmetic_item(cosmetic: &Cosmetic) -> Option<Item> {
    ALL_ITEMS
        .iter()
        .find(|item| {
            if let Some(item_cosmetic) = item.cosmetic_properties {
                if item_cosmetic.cosmetic_identifier == cosmetic.identifier {
                    return true;
                }
            }

            false
        })
        .copied()
}
