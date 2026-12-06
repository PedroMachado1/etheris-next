use std::collections::BTreeMap;

use etheris_core::{
    AutoFarmSettlementReport, AutoFarmTargetKind, RelicInstance, SlayerCompletionReport,
    RISKY_DROP_BONUS_PCT, RISKY_ORBS_BONUS_MULTIPLIER,
};
use etheris_data::items;
pub(crate) use etheris_database::combat_v2_service::build_player_combat_snapshot;
use etheris_database::{account_model::AccountModel, character_model::CharacterModel};
pub(crate) use etheris_rpg::build_autofarm_target_snapshot as build_target_snapshot;

use crate::{prelude::*, CommandMap};

mod autofarm_claim;
mod autofarm_start;
mod autofarm_status;
mod autofarm_stop;

pub fn register_commands(map: &mut CommandMap) {
    register_command!(map, autofarm_status::Autofarm_statusCommand);
    register_command!(map, autofarm_start::Autofarm_startCommand);
    register_command!(map, autofarm_claim::Autofarm_claimCommand);
    register_command!(map, autofarm_stop::Autofarm_stopCommand);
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

pub(crate) fn format_loot_map(map: &BTreeMap<String, usize>) -> String {
    if map.is_empty() {
        return "Nenhum".to_string();
    }
    map.iter()
        .map(|(item_id, qty)| {
            items::get_item(item_id)
                .map(|i| format!("{} **{}** `{}x`", i.emoji, i.display_name, qty))
                .unwrap_or_else(|| format!("`{item_id}` `{}x`", qty))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub(crate) fn build_autofarm_embed(
    author: &User,
    report: &AutoFarmSettlementReport,
    is_preview: bool,
    slayer_note: Option<&str>,
    relics: &[RelicInstance],
) -> EmbedBuilder {
    let kind_label = match report.target_kind {
        AutoFarmTargetKind::Enemy => "Inimigo",
        AutoFarmTargetKind::Dungeon => "Dungeon",
    };
    let mode_badge = if report.risky_mode {
        format!(
            "⚠️ **Modo Arriscado** (+{:.0}% ◎ / +{}% drops)",
            (RISKY_ORBS_BONUS_MULTIPLIER - 1.0) * 100.0,
            RISKY_DROP_BONUS_PCT
        )
    } else {
        "🛡️ **Modo Seguro** (Trava Permadeath ativa)".to_string()
    };

    let title = if is_preview {
        format!("🤖 Auto-Farm Ativo — {}", report.target_name)
    } else {
        format!("📦 Resgate Auto-Farm — {}", report.target_name)
    };

    let style_line = if report.style_level_after > report.style_level_before {
        format!(
            "{} **{}:** `+{} XP` (`Nv {}` ➔ **`Nv {}`**!)",
            report.combat_style.emoji(),
            report.combat_style.display_name(),
            report.style_xp_gained.to_readable_string(),
            report.style_level_before,
            report.style_level_after
        )
    } else {
        format!(
            "{} **{}:** `+{} XP` (`Nv {}`)",
            report.combat_style.emoji(),
            report.combat_style.display_name(),
            report.style_xp_gained.to_readable_string(),
            report.style_level_after
        )
    };

    let mut embed = EmbedBuilder::new_common()
        .set_color(if report.died_in_risky_mode {
            Color::RED
        } else if report.stop_reason.is_some() {
            Color::ORANGE
        } else {
            Color::LIGHT_GREEN
        })
        .set_author_to_user(author)
        .set_title(title)
        .set_description(format!(
            "🎯 **Alvo ({kind_label}):** **{}** · {mode_badge}\n⏱️ **Tempo:** `{}` *(processado: `{}`, teto `{}h`{})*\n⚔️ **Abates/Clear:** `{}` · **DPT:** `{}` · **Hit máx:** `{}` · **Triângulo:** `{}`",
            report.target_name,
            format_duration_secs(report.elapsed_seconds),
            format_duration_secs(report.effective_elapsed_seconds),
            report.offline_cap_hours,
            if report.hit_offline_cap { " — teto atingido" } else { "" },
            report.kills_completed.to_readable_string(),
            report.metrics.player_dpt,
            report.metrics.enemy_max_hit,
            report.metrics.triangle.display_label()
        ))
        .add_inlined_field(
            "Ganhos",
            format!(
                "💰 **Orbs:** `+{}` ◎\n🌀 **XP Geral:** `+{}`\n{style_line}",
                report.orbs_gained.to_readable_string(),
                report.xp_gained.to_readable_string()
            ),
        )
        .add_inlined_field("Itens Saqueados", format_loot_map(&report.items_looted));

    if let Some(food_id) = &report.food_item_id {
        let food_name = items::get_item(food_id)
            .map(|i| format!("{} {}", i.emoji, i.display_name))
            .unwrap_or_else(|| food_id.clone());
        embed = embed.add_inlined_field(
            "Auto-Eat & Saúde",
            format!(
                "**Comida:** {food_name} *(consumida: `{}`)*\n**Final:** `{} Res` · `{} Vit`",
                report.food_consumed, report.ending_resistance, report.ending_vitality
            ),
        );
    }

    if !relics.is_empty() {
        let rel_txt = relics
            .iter()
            .map(|r| format!("🌟 **{}** ({})", r.display_name, r.rarity))
            .collect::<Vec<_>>()
            .join("\n");
        embed = embed.add_not_inlined_field("Relíquias Encontradas!", rel_txt);
    }

    if let Some(sl_note) = slayer_note {
        embed = embed.add_not_inlined_field("Progresso Slayer", sl_note);
    }

    if let Some(reason) = &report.stop_reason {
        embed = embed.add_not_inlined_field("Status da Sessão", reason.to_string());
    } else if !is_preview && report.session_still_active {
        embed = embed.add_footer_text("O Auto-Farm continua ativo em segundo plano!");
    }

    embed
}

pub(crate) async fn persist_autofarm_settle_and_build_embed(
    ctx: &CommandContext,
    author: &User,
    character: CharacterModel,
    account: AccountModel,
    report: &AutoFarmSettlementReport,
    slayer_rep: &Option<SlayerCompletionReport>,
    relics: &[RelicInstance],
) -> anyhow::Result<EmbedBuilder> {
    let dead_char = if report.died_in_risky_mode {
        Some(character.clone())
    } else {
        None
    };

    ctx.db().characters().save(character).await?;
    ctx.db().accounts().save(account).await?;

    if let Some(dead) = dead_char {
        ctx.db()
            .accounts()
            .record_death_for_character(
                &dead,
                format!(
                    "Morto(a) no Auto-Farm Arriscado contra {}",
                    report.target_name
                ),
            )
            .await?;
    }

    let slayer_note = slayer_rep.as_ref().map(|sr| {
        let total = sr.coins_awarded.saturating_add(sr.streak_bonus_coins);
        format!(
            "Contrato **{}** concluído! `+{total} 🪙` · `+{}` XP Slayer (seq. `{}`)",
            sr.enemy_name, sr.xp_awarded, sr.new_streak
        )
    });

    let mut embed = build_autofarm_embed(author, report, false, slayer_note.as_deref(), relics);
    if report.died_in_risky_mode {
        embed = embed.add_not_inlined_field(
            "☠️ Permadeath Ativado",
            "Sua Vitalidade chegou a zero no modo arriscado! A linhagem registrou a morte; use **/registrar** para criar seu sucessor.",
        );
    }

    Ok(embed)
}
