use std::collections::BTreeMap;

use etheris_core::{
    default_anomalies_for_boss, default_barrier_for_boss, dungeon_bestiary_key,
    find_dungeon_flexible, AutoFarmDropSpec, AutoFarmSettlementReport, AutoFarmTargetKind,
    AutoFarmTargetSnapshot, PlayerCombatSnapshot, RelicInstance, RelicPassive,
    SlayerCompletionReport, RISKY_DROP_BONUS_PCT, RISKY_ORBS_BONUS_MULTIPLIER,
};
use etheris_data::items;
use etheris_database::{
    account_model::AccountModel,
    character_model::CharacterModel,
    equipment_service::{boss_kind_to_key, effective_character_loadout},
};
use etheris_rpg::{
    data::enemies::{get_enemy_by_id, Enemy, ALL_ENEMIES},
    infer_enemy_combat_style,
};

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

pub(crate) fn build_player_combat_snapshot(character: &CharacterModel) -> PlayerCombatSnapshot {
    let loadout = effective_character_loadout(character);
    let gear = loadout.total_stats();
    let passives = loadout.active_relic_passives();
    let combat_style = loadout.active_combat_style();
    let style_level = character.combat_styles.level(combat_style);

    let base_attr = match combat_style {
        etheris_core::CombatStyle::Melee => character.stats.strength_level as f64 * 2.2,
        etheris_core::CombatStyle::Ranged => {
            character.stats.strength_level as f64 * 1.4
                + character.stats.intelligence_level as f64 * 0.8
        }
        etheris_core::CombatStyle::Ether => character.stats.intelligence_level as f64 * 2.2,
    };
    let style_gear_atk = match combat_style {
        etheris_core::CombatStyle::Melee => gear.physical_attack,
        etheris_core::CombatStyle::Ranged => gear.ranged_attack,
        etheris_core::CombatStyle::Ether => gear.ether_attack,
    };
    let attack_power = ((12.0 + base_attr) * (character.potential.max(0.5) * 0.9)).round() as i32
        + style_gear_atk.max(0);

    let has_lifesteal_pct: u8 = passives
        .iter()
        .filter_map(|p| match p {
            RelicPassive::LifestealPct(pct) => Some(*pct as u16),
            _ => None,
        })
        .sum::<u16>()
        .min(100) as u8;

    let turn_resistance_regen: i32 = passives
        .iter()
        .filter_map(|p| match p {
            RelicPassive::TurnResistanceRegen(amt) => Some(*amt),
            _ => None,
        })
        .sum();

    let max_resistance = character.stats.resistance.max + gear.resistance_bonus;
    let max_vitality = character.stats.vitality.max + gear.vitality_bonus;
    let max_ether = character.stats.ether.max + gear.ether_bonus;
    let ether_regen_per_turn =
        ((max_ether as f64 * 0.05).floor() as i32) + gear.ether_regen_bonus.max(0);

    PlayerCombatSnapshot {
        combat_style,
        style_level,
        attack_power,
        defense: gear.defense,
        damage_reduction_pct: gear.damage_reduction_pct,
        crit_chance_pct: gear.crit_chance_pct,
        max_resistance,
        max_vitality,
        max_ether,
        ether_regen_per_turn,
        active_blessings: character.active_blessings.active.clone(),
        anomaly_protections: loadout.anomaly_protections(),
        has_lifesteal_pct,
        turn_resistance_regen,
    }
}

fn estimate_enemy_attack(enemy: &Enemy) -> (etheris_core::CombatStyle, i32) {
    let style = infer_enemy_combat_style(enemy);
    let stat = match style {
        etheris_core::CombatStyle::Melee => enemy.strength as f64,
        etheris_core::CombatStyle::Ranged => {
            enemy.strength as f64 * 0.6 + enemy.intelligence as f64 * 0.4
        }
        etheris_core::CombatStyle::Ether => enemy.intelligence as f64,
    };
    let atk = ((10.0 + stat * 2.0) * (enemy.potential.to_f64() * 0.65))
        .round()
        .max(6.0) as i32;
    (style, atk)
}

fn find_enemy_flexible(query: &str) -> Option<Enemy> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(exact) = get_enemy_by_id(trimmed) {
        return Some(exact);
    }
    let norm = clear_string(trimmed);
    ALL_ENEMIES
        .iter()
        .find(|e| clear_string(e.identifier) == norm || clear_string(e.name) == norm)
        .or_else(|| {
            ALL_ENEMIES.iter().find(|e| {
                clear_string(e.name).contains(&norm) || clear_string(e.identifier).contains(&norm)
            })
        })
        .cloned()
}

pub(crate) fn build_target_snapshot(query: &str) -> Option<AutoFarmTargetSnapshot> {
    if let Some(dungeon) = find_dungeon_flexible(query) {
        let mut total_hp = 0i32;
        let mut total_barrier = 0i32;
        let mut peak_atk = 10i32;
        let mut last_style = etheris_core::CombatStyle::Melee;

        for wave in dungeon.waves {
            let mut wave_atk_sum = 0i32;
            for &eid in wave.enemy_ids {
                let Some(e) = get_enemy_by_id(eid) else {
                    continue;
                };
                total_hp += e.resistance + e.vitality;
                let (style, atk) = estimate_enemy_attack(&e);
                wave_atk_sum = wave_atk_sum.saturating_add(atk);
                last_style = style;

                if wave.boss_barrier_override > 0 && (e.boss.is_some() || wave.enemy_ids.len() == 1)
                {
                    total_barrier += wave.boss_barrier_override;
                } else if let Some(b) = e.boss {
                    total_barrier += default_barrier_for_boss(boss_kind_to_key(b));
                }
            }
            peak_atk = peak_atk.max(wave_atk_sum);
        }

        let drops = dungeon
            .chest_drops
            .iter()
            .map(|d| AutoFarmDropSpec {
                item_id: d.item_id.to_string(),
                min_qty: d.min_qty,
                max_qty: d.max_qty,
                chance_pct: d.chance_pct,
            })
            .collect();

        return Some(AutoFarmTargetSnapshot {
            target_kind: AutoFarmTargetKind::Dungeon,
            target_key: dungeon_bestiary_key(dungeon.id),
            enemy_id_for_slayer: None,
            display_name: dungeon.display_name.to_string(),
            combat_style: last_style,
            total_hp: total_hp.max(50),
            barrier: total_barrier,
            attack_power: peak_atk,
            defense: (dungeon.tier as i32) * 5,
            anomaly: Some(dungeon.anomaly),
            waves: dungeon.waves.len() as u8,
            orbs_range: dungeon.chest_orbs,
            xp_range: dungeon.chest_xp,
            drops,
            relic_boss_key: Some(dungeon.relic_boss_key.to_string()),
            relic_drop_chance_pct: 12,
        });
    }

    let enemy = find_enemy_flexible(query)?;
    let (combat_style, attack_power) = estimate_enemy_attack(&enemy);
    let boss_key = enemy.boss.map(boss_kind_to_key);
    let barrier = boss_key.map(default_barrier_for_boss).unwrap_or(0);
    let anomaly = boss_key.and_then(|k| default_anomalies_for_boss(k).first().copied());
    let drops = enemy
        .drop
        .items
        .iter()
        .map(|d| AutoFarmDropSpec {
            item_id: d.item.identifier.to_string(),
            min_qty: d.amount.0.max(1) as usize,
            max_qty: d.amount.1.max(d.amount.0).max(1) as usize,
            chance_pct: d.probability.value(),
        })
        .collect();

    Some(AutoFarmTargetSnapshot {
        target_kind: AutoFarmTargetKind::Enemy,
        target_key: enemy.identifier.to_string(),
        enemy_id_for_slayer: Some(enemy.identifier.to_string()),
        display_name: enemy.name.to_string(),
        combat_style,
        total_hp: (enemy.resistance + enemy.vitality).max(20),
        barrier,
        attack_power,
        defense: ((enemy.strength as i32) / 5).max(0),
        anomaly,
        waves: 1,
        orbs_range: (enemy.drop.orbs.0 as i64, enemy.drop.orbs.1 as i64),
        xp_range: (enemy.drop.xp.0.max(0) as u32, enemy.drop.xp.1.max(0) as u32),
        drops,
        relic_boss_key: boss_key.map(str::to_string),
        relic_drop_chance_pct: if boss_key.is_some() { 10 } else { 0 },
    })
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
