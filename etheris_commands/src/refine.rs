use std::collections::BTreeMap;

use etheris_core::{refine_cost, EnchantmentKind, EquipmentSlot, MAX_REFINE_LEVEL};
use etheris_data::items;
use etheris_database::equipment_service::{
    enchant_character_slot, format_enchant_cost, refine_character_slot,
};

use crate::{equipment::format_delta_block, prelude::*};

fn format_spent_materials(materials_spent: &BTreeMap<String, usize>) -> String {
    materials_spent
        .iter()
        .map(|(id, qty)| {
            items::get_item(id)
                .map(|i| format!("{qty}x {} {}", i.emoji, i.display_name))
                .unwrap_or_else(|| format!("{qty}x `{id}`"))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[command("Refine (+1..+5) ou encante uma peça atualmente equipada!")]
#[name("refinar")]
#[character_required(true)]
pub async fn refine(
    mut ctx: CommandContext,
    #[rename("slot")]
    #[description("Slot equipado (ou 'listar' para ver encantamentos e custos)")]
    slot_input: String,
    #[rename("encantamento")]
    #[description("Opcional: encantamento a aplicar (Feroz, Olho de Águia, Arcano, Fortificado, Vital, Astral)")]
    enchant_input: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let slot_norm = clear_string(slot_input.trim());
    let list_enchants = matches!(slot_norm.as_str(), "listar" | "encantamentos" | "ajuda")
        || enchant_input
            .as_deref()
            .is_some_and(|e| clear_string(e.trim()) == "listar");

    if list_enchants {
        let enchants_text = EnchantmentKind::ALL
            .iter()
            .map(|e| {
                format!(
                    "• {} **{}** — `{}`\n  > Custo: {}",
                    e.emoji(),
                    e.display_name(),
                    e.description(),
                    format_enchant_cost(&e.cost())
                )
            })
            .collect::<Vec<_>>()
            .join("\n");

        let refine_examples = [1u8, 2, 3, 4, 5]
            .iter()
            .map(|lv| {
                let c1 = refine_cost(1, *lv).unwrap();
                let c3 = refine_cost(3, *lv).unwrap();
                let c5 = refine_cost(5, *lv).unwrap();
                format!(
                    "**+{lv}** *(+{}% stats planos)*: T1 `{}` ◎ · T3 `{}` ◎ · T5 `{}` ◎",
                    lv * 12,
                    c1.orbs,
                    c3.orbs,
                    c5.orbs
                )
            })
            .collect::<Vec<_>>()
            .join("\n");

        let embed = EmbedBuilder::new_common()
            .set_color(Color::LIGHT_YELLOW)
            .set_author_to_user(&author)
            .set_title("🔨 Guia de Refino (+1..+5) & Encantamentos")
            .set_description(
                "Peças refinadas ou encantadas preservam suas melhorias na reserva caso você troque ou desequipe.",
            )
            .add_not_inlined_field(
                format!("Escala de Refino (+1 até +{MAX_REFINE_LEVEL})"),
                refine_examples,
            )
            .add_not_inlined_field("Encantamentos Disponíveis", enchants_text)
            .add_footer_text("Use /refinar slot:<slot> ou /refinar slot:<slot> encantamento:<nome>");

        ctx.reply(Response::from(embed)).await?;
        return Ok(());
    }

    let Some(slot) = EquipmentSlot::from_str_flexible(&slot_input) else {
        let valid = EquipmentSlot::ALL
            .iter()
            .map(|sl| format!("{} `{}`", sl.emoji(), sl.display_name()))
            .collect::<Vec<_>>()
            .join(" · ");
        ctx.reply(
            Response::new_user_reply(
                &author,
                format!(
                    "slot `{slot_input}` inválido.\nSlots válidos: {valid}\n*(ou use `listar`)*"
                ),
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    };

    let mut character = parse_user_character!(ctx, author);

    if let Some(ench_str) = enchant_input {
        let Some(enchantment) = EnchantmentKind::from_str_flexible(&ench_str) else {
            let valid = EnchantmentKind::ALL
                .iter()
                .map(|e| format!("{} **{}**", e.emoji(), e.display_name()))
                .collect::<Vec<_>>()
                .join(", ");
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!("encantamento `{ench_str}` não encontrado.\nOpções: {valid}"),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        match enchant_character_slot(&mut character, slot, enchantment) {
            Ok(outcome) => {
                ctx.db().characters().save(character).await?;
                let prev_note = match outcome.previous_enchantment {
                    Some(prev) => format!("\n*(Substituiu **{}**)*", prev.display_name()),
                    None => String::new(),
                };
                let mat_text = format_spent_materials(&outcome.materials_spent);

                let embed = EmbedBuilder::new_common()
                    .set_color(Color::CYAN)
                    .set_author_to_user(&author)
                    .set_title(format!(
                        "{} Peça Encantada — {}",
                        enchantment.emoji(),
                        outcome.item_label
                    ))
                    .set_description(format!(
                        "**Slot:** {} {}\n**Encantamento:** {} **{}** ({}){prev_note}",
                        outcome.slot.emoji(),
                        outcome.slot.display_name(),
                        enchantment.emoji(),
                        enchantment.display_name(),
                        enchantment.description()
                    ))
                    .add_inlined_field(
                        "Custo Pago",
                        format!("**{} ◎** + {}", outcome.orbs_spent, mat_text),
                    )
                    .add_inlined_field("Ganho de Atributos", format_delta_block(&outcome.delta))
                    .add_footer_text("Use /equipamentos para ver todo o conjunto");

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
        return Ok(());
    }

    match refine_character_slot(&mut character, slot) {
        Ok(outcome) => {
            ctx.db().characters().save(character).await?;
            let mat_text = format_spent_materials(&outcome.materials_spent);

            let footer_note = if outcome.new_level >= MAX_REFINE_LEVEL {
                "Refino máximo (+5) alcançado nesta peça!".to_string()
            } else {
                format!(
                    "Próximo nível: +{} · Veja tudo em /equipamentos",
                    outcome.new_level + 1
                )
            };
            let embed = EmbedBuilder::new_common()
                .set_color(Color::LIGHT_YELLOW)
                .set_author_to_user(&author)
                .set_title(format!(
                    "🔨 Refino +{} — {}",
                    outcome.new_level, outcome.item_label
                ))
                .set_description(format!(
                    "**Slot:** {} {}\n**Nível de Refino:** `+{} / +{}`",
                    outcome.slot.emoji(),
                    outcome.slot.display_name(),
                    outcome.new_level,
                    MAX_REFINE_LEVEL
                ))
                .add_inlined_field(
                    "Custo Pago",
                    format!("**{} ◎** + {}", outcome.orbs_spent, mat_text),
                )
                .add_inlined_field("Ganho de Atributos", format_delta_block(&outcome.delta))
                .add_footer_text(footer_note);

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
