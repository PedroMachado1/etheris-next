use etheris_core::{
    forgeable_equipment, pool_percent, xp_to_next_level, EquipmentSlot,
};
use etheris_data::items;
use etheris_database::equipment_service::{forge_character_equipment, format_cost_items};

use crate::prelude::*;

#[command("Forje equipamentos em Ferraria ou Alquimia & Artesanato!")]
#[name("forjar")]
#[character_required(true)]
pub async fn forge(
    mut ctx: CommandContext,
    #[rename("item")]
    #[description("Nome ou ID do equipamento para forjar (vazio lista receitas)")]
    item_input: Option<String>,
    #[rename("slot")]
    #[description("Filtrar lista de receitas por slot (ex: arma, escudo, peitoral, anel)")]
    slot_input: Option<String>,
    #[rename("quantidade")]
    #[description("Quantidade para forjar de uma vez (1 a 50)")]
    quantity: Option<i64>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let mut character = parse_user_character!(ctx, author);
    let mut account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    let Some(item_query) = item_input else {
        let slot_filter = if let Some(ref s) = slot_input {
            let Some(parsed) = EquipmentSlot::from_str_flexible(s) else {
                let valid = EquipmentSlot::ALL
                    .iter()
                    .map(|sl| format!("{} `{}`", sl.emoji(), sl.display_name()))
                    .collect::<Vec<_>>()
                    .join(" · ");
                ctx.reply(
                    Response::new_user_reply(
                        &author,
                        format!("slot `{s}` inválido.\nSlots válidos: {valid}"),
                    )
                    .add_emoji_prefix(emojis::ERROR),
                )
                .await?;
                return Ok(());
            };
            Some(parsed)
        } else {
            None
        };

        if let Some(slot) = slot_filter {
            let defs = forgeable_equipment(Some(slot));
            let lines = defs
                .into_iter()
                .map(|def| {
                    let recipe = def.recipe.unwrap();
                    let char_lv = character.professions.level(recipe.profession);
                    let lock = if char_lv >= recipe.required_level {
                        "✅"
                    } else {
                        "🔒"
                    };
                    let stats = def.base_stats.format_summary_parts().join(", ");
                    format!(
                        "{lock} **{}** (`{}` · Tier {}) — {} `{} Nv {}`\n> Insumos: {}\n> Stats: `{}`",
                        def.display_name,
                        def.item_id,
                        def.tier,
                        recipe.profession.emoji(),
                        recipe.profession.display_name(),
                        recipe.required_level,
                        format_cost_items(recipe.inputs),
                        stats
                    )
                })
                .collect::<Vec<_>>();

            let embed = EmbedBuilder::new_common()
                .set_color(Color::ORANGE)
                .set_author_to_user(&author)
                .set_title(format!(
                    "⚒️ Receitas de Forja — {} {}",
                    slot.emoji(),
                    slot.display_name()
                ))
                .set_description(lines.join("\n\n"))
                .add_footer_text("Use /forjar item:<nome> quantidade:<n> para produzir");

            ctx.reply(Response::from(embed)).await?;
            return Ok(());
        }

        let mut embed = EmbedBuilder::new_common()
            .set_color(Color::ORANGE)
            .set_author_to_user(&author)
            .set_title("⚒️ Catálogo de Forja de Equipamentos")
            .set_description(format!(
                "⚒️ **Ferraria:** `Nv {}` · ⚗️ **Alquimia & Artesanato:** `Nv {}`\nUse `/forjar slot:<slot>` para ver insumos detalhados e `/forjar item:<nome>` para forjar.",
                character
                    .professions
                    .level(etheris_core::ProfessionKind::Smithing),
                character
                    .professions
                    .level(etheris_core::ProfessionKind::AlchemyCrafting),
            ))
            .add_footer_text("Forjar em Metrolis ou SwordTown aplica bônus de preservação de insumos!");

        for slot in EquipmentSlot::ALL {
            let defs = forgeable_equipment(Some(slot));
            let field_val = defs
                .into_iter()
                .map(|def| {
                    let r = def.recipe.unwrap();
                    format!(
                        "• **{}** (T{}) — {} `Nv {}`",
                        def.display_name,
                        def.tier,
                        r.profession.emoji(),
                        r.required_level
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            embed = embed.add_inlined_field(
                format!("{} {}", slot.emoji(), slot.display_name()),
                field_val,
            );
        }

        ctx.reply(Response::from(embed)).await?;
        return Ok(());
    };

    if let Some(q) = quantity {
        if q <= 0 {
            ctx.reply(
                Response::new_user_reply(&author, "a quantidade deve ser maior que zero!")
                    .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        }
    }

    let qty = quantity.unwrap_or(1).clamp(1, 50) as usize;
    let seed = chrono::Utc::now()
        .timestamp_nanos_opt()
        .unwrap_or(1) as u64
        ^ author.id.get();

    match forge_character_equipment(&mut character, &mut account.state, &item_query, qty, seed) {
        Ok(report) => {
            let new_xp = character.professions.xp(report.profession);
            let pool_pct = pool_percent(&account.state, report.profession);
            let next_info = match xp_to_next_level(new_xp) {
                Some(rem) => format!("faltam `{} XP`", rem.to_readable_string()),
                None => "`MAX`".to_string(),
            };

            ctx.db().characters().save(character).await?;
            ctx.db().accounts().save(account).await?;

            let consumed_text = if report.consumed_items.is_empty() {
                "Nenhum (100% preservado!)".to_string()
            } else {
                report
                    .consumed_items
                    .iter()
                    .map(|(id, amount)| {
                        items::get_item(id)
                            .map(|i| format!("{amount}x {} {}", i.emoji, i.display_name))
                            .unwrap_or_else(|| format!("{amount}x `{id}`"))
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            };

            let item_emoji = items::get_item(&report.item_id)
                .map(|i| i.emoji.to_string())
                .unwrap_or_else(|| report.slot.emoji().to_string());

            let level_text = if report.level_after > report.level_before {
                format!(
                    "+{} XP (`Nv {}` ➔ **`Nv {}`**!)\n{next_info}",
                    report.xp_gained.to_readable_string(),
                    report.level_before,
                    report.level_after
                )
            } else {
                format!(
                    "+{} XP (`Nv {}`)\n{next_info}",
                    report.xp_gained.to_readable_string(),
                    report.level_after
                )
            };

            let mastery_text = format!(
                "+{} XP no nó (`Nv {}` ➔ `Nv {}`)\nPool: `{:.1}%` (+{} XP)",
                report.mastery_report.node_xp_gained.to_readable_string(),
                report.mastery_report.node_level_before,
                report.mastery_report.node_level_after,
                pool_pct,
                report.mastery_report.pool_xp_gained.to_readable_string(),
            );

            let mut embed = EmbedBuilder::new_common()
                .set_color(Color::LIGHT_GREEN)
                .set_author_to_user(&author)
                .set_title(format!(
                    "⚒️ Forja Concluída — {}x {item_emoji} {}",
                    report.quantity_forged, report.display_name
                ))
                .set_description(format!(
                    "**Slot:** {} {}\n**Profissão:** {} {}\n**Ciclos preservados:** `{}/{}`",
                    report.slot.emoji(),
                    report.slot.display_name(),
                    report.profession.emoji(),
                    report.profession.display_name(),
                    report.preserved_cycles,
                    report.quantity_forged
                ))
                .add_inlined_field("Insumos Consumidos", consumed_text)
                .add_inlined_field("Profissão", level_text)
                .add_inlined_field("Maestria", mastery_text)
                .add_footer_text(format!(
                    "Use /equipar item:\"{}\" para equipar!",
                    report.display_name
                ));

            if !report.mastery_report.newly_unlocked_checkpoints.is_empty() {
                let cps = report
                    .mastery_report
                    .newly_unlocked_checkpoints
                    .iter()
                    .map(|cp| format!("**{cp}**: {}", cp.description(report.profession)))
                    .collect::<Vec<_>>()
                    .join("\n");
                embed = embed.add_not_inlined_field("Marcos de Maestria Desbloqueados!", cps);
            }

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
