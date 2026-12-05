use etheris_core::{EquipmentDelta, EquipmentSlot};
use etheris_database::equipment_service::{compare_item_with_loadout, effective_character_loadout};

use crate::prelude::*;

pub(crate) fn format_delta_block(delta: &EquipmentDelta) -> String {
    let lines = delta.format_lines();
    if lines.is_empty() {
        return "Sem alterações de atributos.".to_string();
    }
    lines
        .into_iter()
        .map(|l| format!("• `{l}`"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[command("Inspecione seus 8 slots de equipamento, bônus totais e compare peças!")]
#[name("equipamentos")]
#[character_required(true)]
pub async fn equipment(
    mut ctx: CommandContext,
    #[rename("usuario")]
    #[description("Outro jogador cujo equipamento você deseja visualizar")]
    user: Option<User>,
    #[rename("comparar")]
    #[description("Nome ou ID do equipamento/relíquia para comparar com seu loadout")]
    compare: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let target_user = user.unwrap_or_else(|| author.clone());
    let character = parse_user_character!(ctx, target_user);

    if let Some(query) = compare {
        match compare_item_with_loadout(&character, &query) {
            Ok(report) => {
                let candidate_stats_lines = report.candidate_stats.format_summary_parts();
                let candidate_stats_text = if candidate_stats_lines.is_empty() {
                    "Sem bônus de atributos.".to_string()
                } else {
                    candidate_stats_lines.join(" · ")
                };
                let current_text = report
                    .current_label
                    .unwrap_or_else(|| "*[Slot Vazio]*".to_string());

                let embed = EmbedBuilder::new_common()
                    .set_color(Color::CYAN)
                    .set_author_to_user(&target_user)
                    .set_title(format!(
                        "{} Comparação de Equipamento — {}",
                        report.slot.emoji(),
                        report.slot.display_name()
                    ))
                    .add_not_inlined_field("Equipado Atualmente", current_text)
                    .add_not_inlined_field(
                        format!("Candidato: {}", report.candidate_label),
                        candidate_stats_text,
                    )
                    .add_not_inlined_field(
                        "Diferença Líquida (Delta)",
                        format_delta_block(&report.delta),
                    )
                    .add_footer_text("Use /equipar item:<nome> para equipar esta peça.");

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

    let loadout = effective_character_loadout(&character);
    let mut slot_lines = Vec::with_capacity(EquipmentSlot::ALL.len());
    for slot in EquipmentSlot::ALL {
        if let Some(item) = loadout.slot(slot) {
            let stats = item.effective_stats().format_summary_parts();
            let stats_line = if stats.is_empty() {
                "Sem atributos".to_string()
            } else {
                stats.join(", ")
            };
            let mut line = format!(
                "{} **{}:** **{}**\n> `{}`",
                slot.emoji(),
                slot.display_name(),
                item.display_label(),
                stats_line
            );
            if let Some(passive) = item.relic_passive() {
                line.push_str(&format!("\n> *{}*", passive.description()));
            }
            slot_lines.push(line);
        } else {
            slot_lines.push(format!(
                "{} **{}:** *[Vazio]*",
                slot.emoji(),
                slot.display_name()
            ));
        }
    }

    let totals = loadout.total_stats();
    let totals_parts = totals.format_summary_parts();
    let style = loadout.active_combat_style();
    let passives = loadout.active_relic_passives();

    let mut summary_text = format!(
        "**Estilo Ativo:** {} {}\n**Bônus Totais:** {}",
        style.emoji(),
        style.display_name(),
        if totals_parts.is_empty() {
            "Nenhum bônus equipado.".to_string()
        } else {
            totals_parts.join(" · ")
        }
    );
    if !passives.is_empty() {
        let p_lines = passives
            .iter()
            .map(|p| format!("• {}", p.description()))
            .collect::<Vec<_>>()
            .join("\n");
        summary_text.push_str(&format!("\n**Passivos de Relíquias:**\n{p_lines}"));
    }

    let upgraded_preview = if character.upgraded_gear.is_empty() {
        "Nenhuma peça evoluída guardada.".to_string()
    } else {
        character
            .upgraded_gear
            .iter()
            .take(5)
            .map(|g| format!("• {}", g.display_label()))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let relic_preview = if character.relic_bag.is_empty() {
        "Nenhuma relíquia na bolsa.".to_string()
    } else {
        character
            .relic_bag
            .iter()
            .enumerate()
            .take(5)
            .map(|(i, r)| format!("• `#{} {}` ({})", i + 1, r.display_name, r.rarity))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let embed = EmbedBuilder::new_common()
        .set_color(Color::BLURPLE)
        .set_author_to_user(&target_user)
        .set_title(format!(
            "Equipamentos de {} ({}/8 slots)",
            character.name,
            loadout.equipped_count()
        ))
        .set_description(slot_lines.join("\n"))
        .add_not_inlined_field("Resumo de Combate", summary_text)
        .add_inlined_field(
            format!("Peças Evoluídas ({})", character.upgraded_gear.len()),
            upgraded_preview,
        )
        .add_inlined_field(
            format!("Mochila de Relíquias ({})", character.relic_bag.len()),
            relic_preview,
        )
        .add_footer_text(
            "Cosméticos visuais ficam separados em /perfil · Use /equipar, /forjar e /refinar",
        );

    ctx.reply(Response::from(embed)).await?;
    Ok(())
}
