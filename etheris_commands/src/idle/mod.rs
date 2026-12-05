use std::collections::BTreeMap;

use etheris_core::{IdleSettlementReport, IdleStopReason};
use etheris_data::items;
use etheris_database::idle_service::core_region_to_world;

use crate::{prelude::*, CommandMap};

mod idle_claim;
mod idle_start;
mod idle_status;
mod idle_stop;

pub fn register_commands(map: &mut CommandMap) {
    register_command!(map, idle_status::Idle_statusCommand);
    register_command!(map, idle_start::Idle_startCommand);
    register_command!(map, idle_claim::Idle_claimCommand);
    register_command!(map, idle_stop::Idle_stopCommand);
}

pub(crate) fn format_duration_secs(secs: i64) -> String {
    let total = secs.max(0);
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{hours}h {minutes:02}m {seconds:02}s")
    } else if minutes > 0 {
        format!("{minutes}m {seconds:02}s")
    } else {
        format!("{seconds}s")
    }
}

pub(crate) fn format_item_map(map: &BTreeMap<String, usize>) -> String {
    if map.is_empty() {
        return "Nenhum".to_string();
    }

    map.iter()
        .map(|(item_id, qty)| {
            if let Some(item) = items::get_item(item_id) {
                format!("{} **{}** `{}x`", item.emoji, item.display_name, qty)
            } else {
                format!("`{item_id}` `{}x`", qty)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub(crate) fn build_settlement_embed(
    author: &User,
    report: &IdleSettlementReport,
    is_preview: bool,
) -> EmbedBuilder {
    let world_region = core_region_to_world(report.region);
    let title = if is_preview {
        format!(
            "{} Idle Ativo — {} ({})",
            report.profession.emoji(),
            report.profession.display_name(),
            report.action_name
        )
    } else {
        format!(
            "{} Resgate Idle — {} ({})",
            report.profession.emoji(),
            report.profession.display_name(),
            report.action_name
        )
    };

    let mut embed = EmbedBuilder::new_common()
        .set_color(if report.stop_reason.is_some() {
            Color::ORANGE
        } else {
            Color::LIGHT_GREEN
        })
        .set_author_to_user(author)
        .set_title(title)
        .set_description(format!(
            "📍 **Região:** {} {}\n⏱️ **Tempo decorrido:** `{}` *(processado: `{}`, teto `{}h`{})*\n🔄 **Ciclos concluídos:** `{}` *(dobrados: `{}` · preservados: `{}`)*",
            world_region.kind().emoji_str(),
            world_region,
            format_duration_secs(report.elapsed_seconds),
            format_duration_secs(report.effective_elapsed_seconds),
            report.offline_cap_hours,
            if report.hit_offline_cap { " — teto atingido" } else { "" },
            report.cycles_completed.to_readable_string(),
            report.doubled_cycles.to_readable_string(),
            report.preserved_cycles.to_readable_string(),
        ));

    embed = embed.add_inlined_field("Itens Produzidos", format_item_map(&report.produced_items));

    if !report.consumed_items.is_empty() {
        embed = embed.add_inlined_field(
            "Insumos Consumidos",
            format_item_map(&report.consumed_items),
        );
    }

    let level_text = if report.level_after > report.level_before {
        format!(
            "+{} XP (`Nv {}` ➔ **`Nv {}`**!)",
            report.xp_gained.to_readable_string(),
            report.level_before,
            report.level_after
        )
    } else {
        format!(
            "+{} XP (`Nv {}`)",
            report.xp_gained.to_readable_string(),
            report.level_after
        )
    };

    let mastery_text = format!(
        "+{} XP no nó (`Nv {}` ➔ `Nv {}`)\nPool: `{:.1}%` (+{} XP)",
        report.mastery_report.node_xp_gained.to_readable_string(),
        report.mastery_report.node_level_before,
        report.mastery_report.node_level_after,
        report.mastery_report.pool_percent_after,
        report.mastery_report.pool_xp_gained.to_readable_string(),
    );

    embed = embed
        .add_inlined_field("Profissão", level_text)
        .add_inlined_field("Maestria", mastery_text);

    if !report.mastery_report.newly_unlocked_checkpoints.is_empty() {
        let cps = report
            .mastery_report
            .newly_unlocked_checkpoints
            .iter()
            .map(|cp| format!("**{}**: {}", cp, cp.description(report.profession)))
            .collect::<Vec<_>>()
            .join("\n");
        embed = embed.add_not_inlined_field("Marcos de Maestria Desbloqueados!", cps);
    }

    if let Some(reason) = &report.stop_reason {
        let reason_text = match reason {
            IdleStopReason::ManualStop => "Sessão encerrada manualmente.".to_string(),
            IdleStopReason::SwitchedActivity => "Atividade substituída por outra.".to_string(),
            IdleStopReason::OutOfResources { missing_item_id } => {
                let item_label = items::get_item(missing_item_id)
                    .map(|i| format!("{} {}", i.emoji, i.display_name))
                    .unwrap_or_else(|| missing_item_id.clone());
                format!("Pausado automaticamente por falta de **{item_label}** no inventário.")
            }
            IdleStopReason::BiomeIncompatible { from, to } => format!(
                "Pausado ao viajar de **{}** para **{}** (bioma incompatível).",
                from.display_name(),
                to.display_name()
            ),
        };
        embed = embed.add_not_inlined_field("Status da Sessão", reason_text);
    } else if !is_preview && report.session_still_active {
        embed = embed.add_footer_text("A atividade continua rodando em segundo plano!");
    }

    embed
}
