use std::collections::{BTreeMap, HashSet};

use etheris_core::{
    get_dungeon, ActiveBattleSession, BattleFighterSnapshot, BattleSessionKind,
    BattleSessionStatus, BattleTurnAction, CombatLogKind, CombatLogLine, CombatStyle,
    PartyMemberStatus, PartyRow,
};
use etheris_data::items;
use etheris_database::{
    character_model::{skill_kind_from_str, CharacterModel},
    pvp_model::{PvpChallengeModel, PvpChallengeStatus},
    session_service::{
        execute_battle_action, pvp_execute_turn, BattleSettlementOutcome, SessionError,
    },
};
use etheris_discord::twilight_model::{
    channel::{message::component::ButtonStyle, Message},
    id::{marker::UserMarker, Id},
    user::User,
};
use etheris_framework::{util::make_multiple_rows, watcher::WatcherOptions};
use etheris_rpg::{list::get_boxed_skill_from_kind, Fighter};
use std::sync::Arc;

use crate::{
    prelude::*,
    util::{truncate_chars, SESSION_INACTIVITY_TIMEOUT},
};

const SUPPORTED_BATTLE_ITEM_IDS: &[&str] = &[
    "healing_potion",
    "vital_tonic",
    "ether_elixir",
    "ether_feast",
    "camp_ration",
    "hunter_ration",
    "cure_tonic",
    "party_elixir",
    "slice_of_bread",
    "bread",
];

struct FightingMarkGuard {
    client: Arc<EtherisClient>,
    user_id: Id<UserMarker>,
}

impl FightingMarkGuard {
    async fn acquire(client: Arc<EtherisClient>, user_id: Id<UserMarker>) -> Self {
        client.mark_user_as_fighter(user_id).await;
        Self { client, user_id }
    }
}

impl Drop for FightingMarkGuard {
    fn drop(&mut self) {
        let client = Arc::clone(&self.client);
        let user_id = self.user_id;
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            handle.spawn(async move {
                client.remove_user_fighting_mark(user_id).await;
            });
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattlePanelSubmenu {
    Main,
    PickSkill,
    PickItem,
}

fn combat_style_label(style: CombatStyle) -> &'static str {
    match style {
        CombatStyle::Melee => "⚔️",
        CombatStyle::Ranged => "🏹",
        CombatStyle::Ether => "🔮",
    }
}

fn skill_ether_cost(skill_id: &str) -> i32 {
    match skill_id {
        "simple_cut" => 6,
        "defensive_jump" | "instinctive_reaction" | "mirror_damage" | "overcoming" => 8,
        "charge" => 10,
        "thermal_fists" | "fire_punch" | "icy_shot" | "paralyzing_bet" | "ether_flow"
        | "water_blessing" | "refresh" => 12,
        "suplex" | "tornado_kick" | "cyclone_push" | "icy_breath" | "water_jet"
        | "poisonous_gas" => 14,
        "flaming_ball" => 15,
        "wound_healing" => 16,
        "earthquake" | "resplendent_punch" | "final_crucifix" => 18,
        "ether_shadow" | "cursed_blood" | "atomic_hollow" | "yinyang" => 22,
        _ => 10,
    }
}

fn is_heal_skill(skill_id: &str) -> bool {
    matches!(
        skill_id,
        "ether_flow" | "water_blessing" | "refresh" | "wound_healing"
    )
}

fn skill_display_name(skill_id: &str) -> String {
    if let Some(kind) = skill_kind_from_str(skill_id) {
        let fighter = Fighter::default();
        return get_boxed_skill_from_kind(kind)
            .data(&fighter)
            .name
            .to_string();
    }
    match skill_id {
        "simple_cut" => "Corte Simples".into(),
        "charge" => "Investida".into(),
        "icy_shot" => "Disparo Glacial".into(),
        "ether_flow" => "Fluxo de Éter".into(),
        "wound_healing" => "Cura de Ferimentos".into(),
        other => other.replace('_', " "),
    }
}

fn collect_usable_battle_items(character: &CharacterModel) -> Vec<(String, String, usize, bool)> {
    let mut map: BTreeMap<String, (String, usize, bool)> = BTreeMap::new();

    for inv in &character.battle_inventory {
        if !SUPPORTED_BATTLE_ITEM_IDS.contains(&inv.identifier.as_str()) || inv.quantity == 0 {
            continue;
        }
        let label = items::get_item(&inv.identifier)
            .map(|i| i.display_name.to_string())
            .unwrap_or_else(|| inv.identifier.clone());
        let entry = map
            .entry(inv.identifier.clone())
            .or_insert((label, 0, true));
        entry.1 += inv.quantity;
        entry.2 = true;
    }

    for inv in &character.inventory {
        if !SUPPORTED_BATTLE_ITEM_IDS.contains(&inv.identifier.as_str()) || inv.quantity == 0 {
            continue;
        }
        let label = items::get_item(&inv.identifier)
            .map(|i| i.display_name.to_string())
            .unwrap_or_else(|| inv.identifier.clone());
        let entry = map
            .entry(inv.identifier.clone())
            .or_insert((label, 0, false));
        entry.1 += inv.quantity;
    }

    map.into_iter()
        .map(|(id, (label, qty, in_belt))| (id, label, qty, in_belt))
        .collect()
}

fn format_fighter_line(f: &BattleFighterSnapshot, selected: bool) -> String {
    let prefix = if selected { "🎯 " } else { "" };
    let row_tag = match f.row {
        PartyRow::Frontline => "FR",
        PartyRow::Backline => "RT",
    };
    let status_tag = match f.status {
        PartyMemberStatus::Ready => "",
        PartyMemberStatus::Incapacitated => " · 💫 Incapacitado",
        PartyMemberStatus::Dead => " · 💀 Morto",
    };
    let barrier_tag = if f.barrier.value > 0 {
        format!(" · 🛡️ `{}/{}`", f.barrier.value, f.barrier.max)
    } else {
        String::new()
    };
    let guard_tag = if f.guarding { " · 🛡️Guarda" } else { "" };
    let intent_tag = f
        .intent_hint
        .filter(|_| !f.is_ally && f.is_alive_and_ready())
        .map(|i| format!(" · Intenção: {i}"))
        .unwrap_or_default();
    let status_fx = if f.statuses.is_empty() {
        String::new()
    } else {
        let names = f
            .statuses
            .iter()
            .map(|s| format!("{}({}t)", s.kind.display_name(), s.remaining_turns))
            .collect::<Vec<_>>()
            .join(", ");
        format!(" · [{names}]")
    };

    format!(
        "{prefix}{} **{}** `[{}]`{status_tag}\n  {} `{}/{}` · {} `{}/{}` · {} `{}/{}`{barrier_tag}{guard_tag}{status_fx}{intent_tag}",
        combat_style_label(f.style),
        f.name,
        row_tag,
        emojis::RESISTANCE,
        f.resistance.value,
        f.resistance.max,
        emojis::VITALITY,
        f.vitality.value,
        f.vitality.max,
        emojis::ETHER,
        f.ether.value,
        f.ether.max,
    )
}

fn battle_kind_label(kind: &BattleSessionKind) -> String {
    match kind {
        BattleSessionKind::WildEncounter => "Encontro Selvagem".into(),
        BattleSessionKind::DungeonWave {
            dungeon_id,
            wave_index,
            total_waves,
        } => {
            let name = get_dungeon(dungeon_id)
                .map(|d| d.display_name)
                .unwrap_or(dungeon_id);
            format!("Dungeon {name} (Onda {}/{})", wave_index + 1, total_waves)
        }
        BattleSessionKind::BossFight { boss_key } => format!("Chefe ({boss_key})"),
        BattleSessionKind::PvpDuel { .. } => "Duelo PvP".into(),
    }
}

fn alive_enemies_indices(battle: &ActiveBattleSession) -> Vec<usize> {
    battle
        .enemies
        .iter()
        .enumerate()
        .filter(|(_, e)| e.is_alive_and_ready())
        .map(|(idx, _)| idx)
        .collect()
}

pub fn build_battle_embed(
    author: &User,
    title_prefix: &str,
    battle: &ActiveBattleSession,
    selected_enemy_idx: usize,
    notice: Option<&str>,
) -> EmbedBuilder {
    let kind_str = battle_kind_label(&battle.kind);
    let mut header_lines = Vec::new();
    if let Some(n) = notice.filter(|s| !s.trim().is_empty()) {
        header_lines.push(n.trim().to_string());
    }
    header_lines.push(format!(
        "**Modo:** {kind_str} · **Turno:** `{}`{}",
        battle.turn,
        if battle.has_consequences {
            " · 💀 **Permadeath Ativo**"
        } else {
            " · 🛡️ **Casual**"
        }
    ));
    if !battle.anomalies.is_empty() {
        let anoms = battle
            .anomalies
            .iter()
            .map(|a| a.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        header_lines.push(format!("⚠️ **Anomalias:** {anoms}"));
    }
    if let Some(combo) = battle.last_combo {
        header_lines.push(format!(
            "{} **Último Combo:** {}",
            combo.emoji(),
            combo.display_name()
        ));
    }
    if battle.status == BattleSessionStatus::AwaitingRiskLifeChoice {
        header_lines.push(
            "\n🔥 **RESISTÊNCIA ZERADA!** Escolha **Arriscar Vida** (`+15% ATK`, `+20 Éter`, risco de **Permadeath** na Vitalidade) ou **Recuar Agora**.".to_string(),
        );
    }

    let allies_text = battle
        .allies
        .iter()
        .map(|a| format_fighter_line(a, false))
        .collect::<Vec<_>>()
        .join("\n");

    let alive_indices = alive_enemies_indices(battle);
    let clamped_target = alive_indices
        .get(selected_enemy_idx % alive_indices.len().max(1))
        .copied();
    let enemies_text = battle
        .enemies
        .iter()
        .enumerate()
        .map(|(idx, e)| format_fighter_line(e, clamped_target == Some(idx)))
        .collect::<Vec<_>>()
        .join("\n");

    let recent_log = if battle.log.is_empty() {
        "Combate iniciado. Escolha sua ação!".to_string()
    } else {
        let start = battle.log.len().saturating_sub(6);
        battle.log[start..]
            .iter()
            .map(|l| format!("`T{}` {}", l.turn, l.text))
            .collect::<Vec<_>>()
            .join("\n")
    };

    EmbedBuilder::new_common()
        .set_color(
            if battle.status == BattleSessionStatus::AwaitingRiskLifeChoice {
                Color::RED
            } else {
                Color::ORANGE
            },
        )
        .set_author(EmbedAuthor {
            name: format!("{title_prefix} — Turno {}", battle.turn),
            icon_url: Some(author.avatar_url()),
        })
        .set_description(truncate_chars(&header_lines.join("\n"), 3600))
        .add_not_inlined_field("🛡️ Aliados", truncate_chars(&allies_text, 1000))
        .add_not_inlined_field("👹 Inimigos", truncate_chars(&enemies_text, 1000))
        .add_not_inlined_field("📜 Log Tático", truncate_chars(&recent_log, 1000))
        .add_footer_text("Sessão persistida no MongoDB · Continue no Discord ou no Cockpit Web")
}

pub fn build_battle_components(
    character: &CharacterModel,
    battle: &ActiveBattleSession,
    selected_enemy_idx: usize,
    submenu: BattlePanelSubmenu,
    pvp_prefix: &str,
) -> Vec<ActionRowBuilder> {
    if battle.status == BattleSessionStatus::AwaitingRiskLifeChoice {
        return make_multiple_rows(vec![
            ButtonBuilder::new()
                .set_custom_id(format!("{pvp_prefix}battle_risk_accept"))
                .set_label("Arriscar Vida (+15% ATK, +20 Éter)")
                .set_emoji(Emoji::from_unicode("🔥"))
                .set_style(ButtonStyle::Danger),
            ButtonBuilder::new()
                .set_custom_id(format!("{pvp_prefix}battle_risk_flee"))
                .set_label("Recuar Agora")
                .set_emoji(Emoji::from_unicode("🏃"))
                .set_style(ButtonStyle::Secondary),
            ButtonBuilder::new()
                .set_custom_id(format!("{pvp_prefix}battle_refresh"))
                .set_label("Atualizar")
                .set_emoji(Emoji::from_unicode("🔄"))
                .set_style(ButtonStyle::Secondary),
        ]);
    }

    let hero = battle
        .allies
        .iter()
        .find(|a| a.is_hero())
        .or_else(|| battle.allies.first());
    let hero_ether = hero.map(|h| h.ether.value).unwrap_or(0);
    let hero_skills = hero.map(|h| h.skills.clone()).unwrap_or_default();
    let usable_items = collect_usable_battle_items(character);

    match submenu {
        BattlePanelSubmenu::PickSkill => {
            let mut buttons = Vec::new();
            for skill_id in hero_skills.into_iter().take(20) {
                let cost = skill_ether_cost(&skill_id);
                let name = truncate_chars(&skill_display_name(&skill_id), 55);
                buttons.push(
                    ButtonBuilder::new()
                        .set_custom_id(format!("{pvp_prefix}battle_skill:{skill_id}"))
                        .set_label(format!("{name} ({cost} ETR)"))
                        .set_style(ButtonStyle::Primary)
                        .set_disabled(hero_ether < cost),
                );
            }
            buttons.push(
                ButtonBuilder::new()
                    .set_custom_id(format!("{pvp_prefix}battle_menu_back"))
                    .set_label("Voltar")
                    .set_emoji(Emoji::from_unicode("⬅️"))
                    .set_style(ButtonStyle::Secondary),
            );
            make_multiple_rows(buttons)
        }
        BattlePanelSubmenu::PickItem => {
            let mut buttons = Vec::new();
            for (item_id, label, qty, in_belt) in usable_items.into_iter().take(20) {
                let tag = if in_belt { "" } else { " [Mochila]" };
                let text = truncate_chars(&format!("{label} x{qty}{tag}"), 75);
                buttons.push(
                    ButtonBuilder::new()
                        .set_custom_id(format!("{pvp_prefix}battle_item:{item_id}"))
                        .set_label(text)
                        .set_style(ButtonStyle::Success),
                );
            }
            buttons.push(
                ButtonBuilder::new()
                    .set_custom_id(format!("{pvp_prefix}battle_menu_back"))
                    .set_label("Voltar")
                    .set_emoji(Emoji::from_unicode("⬅️"))
                    .set_style(ButtonStyle::Secondary),
            );
            make_multiple_rows(buttons)
        }
        BattlePanelSubmenu::Main => {
            let mut row1 = vec![
                ButtonBuilder::new()
                    .set_custom_id(format!("{pvp_prefix}battle_attack"))
                    .set_label("Atacar")
                    .set_emoji(Emoji::from_unicode("⚔️"))
                    .set_style(ButtonStyle::Danger),
                ButtonBuilder::new()
                    .set_custom_id(format!("{pvp_prefix}battle_open_skills"))
                    .set_label("Habilidade")
                    .set_emoji(Emoji::from_unicode("✨"))
                    .set_style(ButtonStyle::Primary)
                    .set_disabled(hero_skills.is_empty()),
                ButtonBuilder::new()
                    .set_custom_id(format!("{pvp_prefix}battle_open_items"))
                    .set_label("Item")
                    .set_emoji(Emoji::from_unicode("🧪"))
                    .set_style(ButtonStyle::Success)
                    .set_disabled(usable_items.is_empty()),
                ButtonBuilder::new()
                    .set_custom_id(format!("{pvp_prefix}battle_guard"))
                    .set_label("Defender")
                    .set_emoji(Emoji::from_unicode("🛡️"))
                    .set_style(ButtonStyle::Secondary),
            ];

            let mut row2 = vec![
                ButtonBuilder::new()
                    .set_custom_id(format!("{pvp_prefix}battle_swap_row"))
                    .set_label("Trocar Fila")
                    .set_emoji(Emoji::from_unicode("🔄"))
                    .set_style(ButtonStyle::Secondary),
                ButtonBuilder::new()
                    .set_custom_id(format!("{pvp_prefix}battle_flee"))
                    .set_label("Recuar")
                    .set_emoji(Emoji::from_unicode("🏃"))
                    .set_style(ButtonStyle::Danger),
            ];

            let alive_enemies = alive_enemies_indices(battle);
            if alive_enemies.len() > 1 {
                let idx = alive_enemies[selected_enemy_idx % alive_enemies.len()];
                let target_name = truncate_chars(&battle.enemies[idx].name, 30);
                row2.push(
                    ButtonBuilder::new()
                        .set_custom_id(format!("{pvp_prefix}battle_next_target"))
                        .set_label(format!("Alvo: {target_name}"))
                        .set_emoji(Emoji::from_unicode("🎯"))
                        .set_style(ButtonStyle::Secondary),
                );
            }

            row2.push(
                ButtonBuilder::new()
                    .set_custom_id(format!("{pvp_prefix}battle_refresh"))
                    .set_label("Atualizar")
                    .set_emoji(Emoji::from_unicode("🔁"))
                    .set_style(ButtonStyle::Secondary),
            );

            let mut rows = vec![ActionRowBuilder::new().add_buttons(row1.drain(..).collect())];
            rows.push(ActionRowBuilder::new().add_buttons(row2));
            rows
        }
    }
}

pub fn build_settlement_summary_embed(
    author: &User,
    last_logs: &[CombatLogLine],
    settlement: &BattleSettlementOutcome,
) -> EmbedBuilder {
    let (title, color) = match settlement.status {
        BattleSessionStatus::Victory => ("🏆 Vitória no Combate!", Color::LIGHT_GREEN),
        BattleSessionStatus::Fled => ("🏃 Retirada Estratégica", Color::YELLOW),
        BattleSessionStatus::DefeatHeroPermadeath => ("💀 Derrota em Combate", Color::RED),
        _ => ("⚔️ Combate Encerrado", Color::ORANGE),
    };

    let mut lines = settlement.messages.clone();
    if settlement.style_level_after > settlement.style_level_before {
        lines.push(format!(
            "{} **{}** avançou para `Nv {}`!",
            settlement.style_used.emoji(),
            settlement.style_used.display_name(),
            settlement.style_level_after
        ));
    }

    if !settlement.items_gained.is_empty() {
        let loot_str = settlement
            .items_gained
            .iter()
            .map(|(id, qty)| {
                items::get_item(id)
                    .map(|i| format!("• **{}x** {} {}", qty, i.emoji, i.display_name))
                    .unwrap_or_else(|| format!("• **{}x** `{id}`", qty))
            })
            .collect::<Vec<_>>()
            .join("\n");
        lines.push(format!("\n**Espólios:**\n{loot_str}"));
    }

    if !settlement.relics_gained.is_empty() {
        for relic in &settlement.relics_gained {
            lines.push(format!(
                "\n🌟 **Relíquia:** **{}** ({} · {} {})",
                relic.display_name,
                relic.rarity,
                relic.slot.emoji(),
                relic.slot.display_name()
            ));
        }
    }

    if let Some(chest) = &settlement.dungeon_chest {
        let mut chest_line = format!(
            "\n🏰 **Baú de {}:** `+{} ◎` · `+{} XP`",
            chest.dungeon_name, chest.orbs_gained, chest.xp_gained
        );
        if chest.newly_unlocked_autofarm {
            chest_line.push_str(" · 🔓 **Auto-Farm Desbloqueado!**");
        }
        lines.push(chest_line);
    }

    if !settlement.newly_unlocked_autofarm.is_empty() {
        let names = settlement.newly_unlocked_autofarm.join(", ");
        lines.push(format!(
            "🔓 **Auto-Farm desbloqueado:** `{names}` (`/autofarm iniciar`)"
        ));
    }

    for upd in &settlement.quest_updates {
        if let Some(ref rep) = upd.completed {
            lines.push(format!(
                "🎉 **Quest concluída:** {} **{}** (+{} ◎ · +{} XP)",
                rep.quest_emoji, rep.quest_title, rep.orbs_awarded, rep.xp_awarded
            ));
        } else {
            lines.push(format!(
                "📜 **Quest atualizada:** {} **{}** (etapa `{}`)",
                upd.quest_emoji,
                upd.quest_title,
                upd.new_stage_index + 1
            ));
        }
    }

    if let Some(ref death) = settlement.death_report {
        lines.push(format!(
            "\n🧬 **Linhagem:** +{} pontos (Geração atual: `#{}`). Use `/registrar` para criar seu sucessor!",
            death.points_awarded, death.new_generation
        ));
    }

    let mut embed = EmbedBuilder::new_common()
        .set_color(color)
        .set_author_to_user(author)
        .set_title(title)
        .set_description(truncate_chars(&lines.join("\n"), 3600));

    if !last_logs.is_empty() {
        let start = last_logs.len().saturating_sub(4);
        let tail = last_logs[start..]
            .iter()
            .filter(|l| l.kind != CombatLogKind::System || start == 0)
            .map(|l| format!("`T{}` {}", l.turn, l.text))
            .collect::<Vec<_>>()
            .join("\n");
        if !tail.trim().is_empty() {
            embed = embed.add_not_inlined_field("Últimos Lances", truncate_chars(&tail, 900));
        }
    }

    embed
}

fn resolve_target_enemy_id(battle: &ActiveBattleSession, selected_enemy_idx: usize) -> String {
    let alive = alive_enemies_indices(battle);
    if let Some(&idx) = alive.get(selected_enemy_idx % alive.len().max(1)) {
        battle.enemies[idx].id.clone()
    } else {
        battle
            .enemies
            .first()
            .map(|e| e.id.clone())
            .unwrap_or_default()
    }
}

pub async fn run_pve_battle_panel(
    ctx: &mut CommandContext,
    author: &User,
    panel_msg: &mut Message,
    is_initial_reply: &mut bool,
    initial_notice: Option<&str>,
) -> anyhow::Result<Option<BattleSettlementOutcome>> {
    let author_id = author.id;
    let _fighting_guard = FightingMarkGuard::acquire(Arc::clone(&ctx.client), author_id).await;
    let mut panel_owner_ctx = ctx.clone();
    let mut selected_enemy_idx = 0usize;
    let mut submenu = BattlePanelSubmenu::Main;
    let mut notice = initial_notice.map(str::to_string);

    let Some(mut character) = ctx
        .db()
        .characters()
        .get_by_user(&author_id.to_string())
        .await?
    else {
        return Ok(None);
    };
    let Some(mut battle) = character.active_battle.clone() else {
        return Ok(None);
    };

    let render_panel = |ch: &CharacterModel,
                        b: &ActiveBattleSession,
                        sel_idx: usize,
                        sub: BattlePanelSubmenu,
                        note: Option<&str>| {
        let embed =
            build_battle_embed(author, &format!("Combate de {}", ch.name), b, sel_idx, note);
        let rows = build_battle_components(ch, b, sel_idx, sub, "");
        Response::new_user_reply(author, "escolha sua próxima ação tática:")
            .add_emoji_prefix("⚔️")
            .add_embed(embed)
            .set_components(rows)
    };

    panel_owner_ctx
        .update_panel_message(
            panel_msg,
            *is_initial_reply,
            render_panel(
                &character,
                &battle,
                selected_enemy_idx,
                submenu,
                notice.as_deref(),
            ),
        )
        .await?;

    loop {
        let Ok(Some(collected)) = ctx
            .watcher
            .await_single_component(
                panel_msg.id,
                move |interaction| interaction.author_id() == Some(author_id),
                WatcherOptions {
                    timeout: SESSION_INACTIVITY_TIMEOUT,
                },
            )
            .await
        else {
            let paused = EmbedBuilder::new_common()
                .set_color(Color::LIGHT_GRAY)
                .set_author_to_user(author)
                .set_title("⏸️ Combate Pausado")
                .set_description("O painel expirou por inatividade, mas o combate continua salvo no MongoDB.\nRetome a qualquer momento com `/explorar`, `/batalhar` ou no Cockpit Web!");
            panel_owner_ctx
                .update_panel_message(
                    panel_msg,
                    *is_initial_reply,
                    Response::from(paused).remove_all_components(),
                )
                .await
                .ok();
            return Ok(None);
        };

        let data = collected.parse_message_component_data()?;
        let mut int_ctx = CommandContext::from_with_interaction(&ctx, Box::new(collected));

        let Ok(click_lock) = int_ctx
            .client
            .try_lock_user_for_timeout(
                author_id,
                "batalhar",
                std::time::Duration::from_millis(1500),
            )
            .await
        else {
            int_ctx
                .reply(
                    Response::new_user_reply(
                        author,
                        "aguarde o processamento do seu comando anterior!",
                    )
                    .add_emoji_prefix(emojis::ERROR)
                    .set_ephemeral(),
                )
                .await
                .ok();
            continue;
        };

        let Some(fresh_char) = int_ctx
            .db()
            .characters()
            .get_by_user(&author_id.to_string())
            .await?
        else {
            drop(click_lock);
            return Ok(None);
        };
        character = fresh_char;
        let Some(fresh_battle) = character.active_battle.clone() else {
            let ended_embed = EmbedBuilder::new_common()
                .set_color(Color::LIGHT_BLUE)
                .set_author_to_user(author)
                .set_title("ℹ️ Combate Já Finalizado")
                .set_description("Esta batalha já foi concluída em outra sessão (Web/Discord).");
            int_ctx
                .update_message(Response::from(ended_embed).remove_all_components())
                .await
                .ok();
            *ctx = int_ctx;
            *is_initial_reply = true;
            drop(click_lock);
            return Ok(None);
        };
        battle = fresh_battle;

        let cid = data.custom_id.as_str();
        if cid == "battle_refresh" {
            submenu = BattlePanelSubmenu::Main;
            notice = Some("🔄 Turno sincronizado com o MongoDB.".to_string());
            int_ctx
                .update_message(render_panel(
                    &character,
                    &battle,
                    selected_enemy_idx,
                    submenu,
                    notice.as_deref(),
                ))
                .await?;
            *ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            *is_initial_reply = true;
            drop(click_lock);
            continue;
        }
        if cid == "battle_next_target" {
            let count = alive_enemies_indices(&battle).len().max(1);
            selected_enemy_idx = (selected_enemy_idx + 1) % count;
            int_ctx
                .update_message(render_panel(
                    &character,
                    &battle,
                    selected_enemy_idx,
                    submenu,
                    None,
                ))
                .await?;
            *ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            *is_initial_reply = true;
            drop(click_lock);
            continue;
        }
        if cid == "battle_open_skills" {
            submenu = BattlePanelSubmenu::PickSkill;
            int_ctx
                .update_message(render_panel(
                    &character,
                    &battle,
                    selected_enemy_idx,
                    submenu,
                    Some("✨ Escolha a habilidade para este turno:"),
                ))
                .await?;
            *ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            *is_initial_reply = true;
            drop(click_lock);
            continue;
        }
        if cid == "battle_open_items" {
            submenu = BattlePanelSubmenu::PickItem;
            int_ctx
                .update_message(render_panel(
                    &character,
                    &battle,
                    selected_enemy_idx,
                    submenu,
                    Some("🧪 Escolha o consumível para usar neste turno:"),
                ))
                .await?;
            *ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            *is_initial_reply = true;
            drop(click_lock);
            continue;
        }
        if cid == "battle_menu_back" {
            submenu = BattlePanelSubmenu::Main;
            int_ctx
                .update_message(render_panel(
                    &character,
                    &battle,
                    selected_enemy_idx,
                    submenu,
                    None,
                ))
                .await?;
            *ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            *is_initial_reply = true;
            drop(click_lock);
            continue;
        }

        let hero_id = battle
            .allies
            .iter()
            .find(|a| a.is_hero())
            .map(|a| a.id.clone())
            .unwrap_or_else(|| "hero".to_string());
        let enemy_target_id = resolve_target_enemy_id(&battle, selected_enemy_idx);

        let action_opt = if cid == "battle_attack" {
            Some(BattleTurnAction::BasicAttack {
                actor_id: hero_id.clone(),
                target_id: enemy_target_id,
            })
        } else if let Some(skill_id) = cid.strip_prefix("battle_skill:") {
            let target = if is_heal_skill(skill_id) {
                hero_id.clone()
            } else {
                enemy_target_id
            };
            Some(BattleTurnAction::UseSkill {
                actor_id: hero_id.clone(),
                skill_id: skill_id.to_string(),
                target_id: target,
            })
        } else if let Some(item_id) = cid.strip_prefix("battle_item:") {
            let target = if item_id == "cure_tonic" {
                battle
                    .allies
                    .iter()
                    .find(|a| a.status == PartyMemberStatus::Incapacitated)
                    .map(|a| a.id.clone())
                    .unwrap_or_else(|| hero_id.clone())
            } else {
                hero_id.clone()
            };
            Some(BattleTurnAction::UseItem {
                actor_id: hero_id.clone(),
                item_id: item_id.to_string(),
                target_id: target,
            })
        } else if cid == "battle_guard" {
            Some(BattleTurnAction::Guard { actor_id: hero_id })
        } else if cid == "battle_swap_row" {
            Some(BattleTurnAction::SwapRow { actor_id: hero_id })
        } else if cid == "battle_flee" {
            Some(BattleTurnAction::Flee)
        } else if cid == "battle_risk_accept" {
            Some(BattleTurnAction::AcceptRiskLife)
        } else if cid == "battle_risk_flee" {
            Some(BattleTurnAction::RefuseRiskLifeFlee)
        } else {
            None
        };

        let Some(action) = action_opt else {
            drop(click_lock);
            continue;
        };

        let user_id_str = author_id.to_string();
        let res = execute_battle_action(&int_ctx.db(), &user_id_str, action).await;
        match res {
            Ok(outcome) => {
                submenu = BattlePanelSubmenu::Main;
                if let Some(settlement) = outcome.settlement {
                    let end_embed = build_settlement_summary_embed(
                        author,
                        &outcome.turn_result.new_logs,
                        &settlement,
                    );
                    int_ctx
                        .update_message(Response::from(end_embed).remove_all_components())
                        .await?;
                    *ctx = int_ctx;
                    *is_initial_reply = true;
                    drop(click_lock);
                    return Ok(Some(settlement));
                }

                character = outcome.character;
                if let Some(next_battle) = character.active_battle.clone() {
                    battle = next_battle;
                }
                int_ctx
                    .update_message(render_panel(
                        &character,
                        &battle,
                        selected_enemy_idx,
                        submenu,
                        None,
                    ))
                    .await?;
                *ctx = int_ctx.clone();
                panel_owner_ctx = int_ctx;
                *is_initial_reply = true;
                drop(click_lock);
            }
            Err(SessionError::Conflict(_)) => {
                submenu = BattlePanelSubmenu::Main;
                if let Some(reloaded) = int_ctx.db().characters().get_by_user(&user_id_str).await? {
                    character = reloaded;
                    if let Some(b) = character.active_battle.clone() {
                        battle = b;
                        notice = Some(
                            "🔄 Conflito Web/Bot detectado: estado atualizado com o turno mais recente."
                                .to_string(),
                        );
                        int_ctx
                            .update_message(render_panel(
                                &character,
                                &battle,
                                selected_enemy_idx,
                                submenu,
                                notice.as_deref(),
                            ))
                            .await?;
                        *ctx = int_ctx.clone();
                        panel_owner_ctx = int_ctx;
                        *is_initial_reply = true;
                        drop(click_lock);
                        continue;
                    }
                }
                let ended_embed = EmbedBuilder::new_common()
                    .set_color(Color::LIGHT_BLUE)
                    .set_author_to_user(author)
                    .set_title("ℹ️ Combate Concluído na Web")
                    .set_description("O combate já foi finalizado na sessão paralela.");
                int_ctx
                    .update_message(Response::from(ended_embed).remove_all_components())
                    .await
                    .ok();
                *ctx = int_ctx;
                *is_initial_reply = true;
                drop(click_lock);
                return Ok(None);
            }
            Err(err) => {
                submenu = BattlePanelSubmenu::Main;
                notice = Some(format!("⚠️ {err}"));
                int_ctx
                    .update_message(render_panel(
                        &character,
                        &battle,
                        selected_enemy_idx,
                        submenu,
                        notice.as_deref(),
                    ))
                    .await?;
                *ctx = int_ctx.clone();
                panel_owner_ctx = int_ctx;
                *is_initial_reply = true;
                drop(click_lock);
            }
        }
    }
}

fn format_pvp_embed(
    challenger: &User,
    challenged: &User,
    challenge: &PvpChallengeModel,
    selected_enemy_idx: usize,
    notice: Option<&str>,
) -> EmbedBuilder {
    let Some(battle) = challenge.battle.as_ref() else {
        return EmbedBuilder::new_common()
            .set_color(Color::ORANGE)
            .set_title("⚔️ Duelo PvP")
            .set_description("Duelo aguardando inicialização.");
    };

    let turn_user = match challenge.current_turn_user_id.as_deref() {
        Some(uid) if uid == challenge.challenger_user_id => {
            format!("{} ({})", challenge.challenger_name, challenger.mention())
        }
        Some(uid) if uid == challenge.challenged_user_id => {
            format!("{} ({})", challenge.challenged_name, challenged.mention())
        }
        _ => "Concluído".to_string(),
    };

    let mut header = Vec::new();
    if let Some(n) = notice.filter(|s| !s.trim().is_empty()) {
        header.push(n.trim().to_string());
    }
    header.push(format!(
        "**{}** vs **{}** · Aposta: `{} ◎` · {}",
        challenge.challenger_name,
        challenge.challenged_name,
        challenge.wager_orbs,
        if challenge.has_consequences {
            "💀 Sério"
        } else {
            "🛡️ Casual"
        }
    ));
    header.push(format!("🎯 **Vez de:** {turn_user}"));

    let p1_is_acting =
        challenge.current_turn_user_id.as_deref() == Some(challenge.challenger_user_id.as_str());
    let (acting_side, defending_side) = if p1_is_acting {
        (&battle.allies, &battle.enemies)
    } else {
        (&battle.enemies, &battle.allies)
    };

    let alive_def: Vec<usize> = defending_side
        .iter()
        .enumerate()
        .filter(|(_, f)| f.is_alive_and_ready())
        .map(|(i, _)| i)
        .collect();
    let sel_def = alive_def
        .get(selected_enemy_idx % alive_def.len().max(1))
        .copied();

    let p1_text = battle
        .allies
        .iter()
        .enumerate()
        .map(|(i, a)| format_fighter_line(a, !p1_is_acting && sel_def == Some(i)))
        .collect::<Vec<_>>()
        .join("\n");
    let p2_text = battle
        .enemies
        .iter()
        .enumerate()
        .map(|(i, e)| format_fighter_line(e, p1_is_acting && sel_def == Some(i)))
        .collect::<Vec<_>>()
        .join("\n");
    let _ = acting_side;

    let recent_log = if battle.log.is_empty() {
        "Duelo iniciado!".to_string()
    } else {
        let start = battle.log.len().saturating_sub(6);
        battle.log[start..]
            .iter()
            .map(|l| format!("`T{}` {}", l.turn, l.text))
            .collect::<Vec<_>>()
            .join("\n")
    };

    EmbedBuilder::new_common()
        .set_color(Color::ORANGE)
        .set_title(format!("⚔️ Duelo PvP — Turno {}", battle.turn))
        .set_description(truncate_chars(&header.join("\n"), 3600))
        .add_not_inlined_field(
            format!("🔵 {}", challenge.challenger_name),
            truncate_chars(&p1_text, 1000),
        )
        .add_not_inlined_field(
            format!("🔴 {}", challenge.challenged_name),
            truncate_chars(&p2_text, 1000),
        )
        .add_not_inlined_field("📜 Log do Duelo", truncate_chars(&recent_log, 1000))
        .add_footer_text("PvP multiplataforma Discord ↔ Web (CAS)")
}

fn build_pvp_view_battle(
    challenge: &PvpChallengeModel,
    acting_user_id: &str,
) -> Option<ActiveBattleSession> {
    let battle = challenge.battle.as_ref()?.clone();
    let is_p1 = challenge.challenger_user_id == acting_user_id;
    let (allies, enemies) = if is_p1 {
        (battle.allies.clone(), battle.enemies.clone())
    } else {
        (battle.enemies.clone(), battle.allies.clone())
    };
    Some(ActiveBattleSession {
        allies,
        enemies,
        ..battle
    })
}

pub async fn run_pvp_battle_panel(
    ctx: &mut CommandContext,
    challenger: &User,
    challenged: &User,
    challenge_id: &str,
    panel_msg: &mut Message,
    is_initial_reply: &mut bool,
) -> anyhow::Result<()> {
    let p1_id = challenger.id;
    let p2_id = challenged.id;
    let _guard1 = FightingMarkGuard::acquire(Arc::clone(&ctx.client), p1_id).await;
    let _guard2 = FightingMarkGuard::acquire(Arc::clone(&ctx.client), p2_id).await;

    let mut panel_owner_ctx = ctx.clone();
    let mut selected_enemy_idx = 0usize;
    let mut submenu = BattlePanelSubmenu::Main;
    let mut notice: Option<String> = None;

    let Some(mut challenge) = ctx
        .db()
        .pvp_challenges()
        .get_by_challenge_id(challenge_id)
        .await?
    else {
        return Ok(());
    };

    let render_pvp = |ch_model: &CharacterModel,
                      chal: &PvpChallengeModel,
                      sel_idx: usize,
                      sub: BattlePanelSubmenu,
                      note: Option<&str>| {
        let embed = format_pvp_embed(challenger, challenged, chal, sel_idx, note);
        let acting_id = chal
            .current_turn_user_id
            .as_deref()
            .unwrap_or(&chal.challenger_user_id);
        let rows = if let Some(view_battle) = build_pvp_view_battle(chal, acting_id) {
            build_battle_components(ch_model, &view_battle, sel_idx, sub, "pvp_")
        } else {
            vec![]
        };
        let ping = chal
            .current_turn_user_id
            .as_deref()
            .map(|uid| format!("<@{uid}>, é a sua vez no duelo PvP!"))
            .unwrap_or_else(|| "Duelo PvP".to_string());
        Response::from(embed)
            .add_string_content(ping)
            .set_components(rows)
    };

    let acting_uid = challenge
        .current_turn_user_id
        .clone()
        .unwrap_or_else(|| challenge.challenger_user_id.clone());
    if let Some(acting_char) = ctx.db().characters().get_by_user(&acting_uid).await? {
        panel_owner_ctx
            .update_panel_message(
                panel_msg,
                *is_initial_reply,
                render_pvp(
                    &acting_char,
                    &challenge,
                    selected_enemy_idx,
                    submenu,
                    notice.as_deref(),
                ),
            )
            .await?;
    }

    let allowed_users: HashSet<Id<UserMarker>> = [p1_id, p2_id].into_iter().collect();

    loop {
        let allowed = allowed_users.clone();
        let Ok(Some(collected)) = ctx
            .watcher
            .await_single_component(
                panel_msg.id,
                move |interaction| {
                    interaction
                        .author_id()
                        .is_some_and(|id| allowed.contains(&id))
                },
                WatcherOptions {
                    timeout: SESSION_INACTIVITY_TIMEOUT,
                },
            )
            .await
        else {
            let paused = EmbedBuilder::new_common()
                .set_color(Color::LIGHT_GRAY)
                .set_title("⏸️ Duelo PvP Pausado")
                .set_description("O painel expirou por inatividade, mas o duelo continua ativo no MongoDB.\nRetome com `/batalhar` ou no Cockpit Web!");
            panel_owner_ctx
                .update_panel_message(
                    panel_msg,
                    *is_initial_reply,
                    Response::from(paused).remove_all_components(),
                )
                .await
                .ok();
            break;
        };

        let clicker_id = collected.author_id().unwrap_or(p1_id);
        let clicker_str = clicker_id.to_string();
        let data = collected.parse_message_component_data()?;
        let mut int_ctx = CommandContext::from_with_interaction(&ctx, Box::new(collected));

        let Some(fresh_chal) = int_ctx
            .db()
            .pvp_challenges()
            .get_by_challenge_id(challenge_id)
            .await?
        else {
            break;
        };
        challenge = fresh_chal;

        if challenge.status != PvpChallengeStatus::Active {
            let done_embed = format_pvp_embed(
                challenger,
                challenged,
                &challenge,
                selected_enemy_idx,
                Some("🏆 Este duelo PvP já foi encerrado."),
            );
            int_ctx
                .update_message(Response::from(done_embed).remove_all_components())
                .await
                .ok();
            break;
        }

        let cid = data.custom_id.as_str();
        let acting_uid = challenge
            .current_turn_user_id
            .clone()
            .unwrap_or_else(|| challenge.challenger_user_id.clone());

        if cid == "pvp_battle_refresh" {
            submenu = BattlePanelSubmenu::Main;
            if let Some(acting_char) = int_ctx.db().characters().get_by_user(&acting_uid).await? {
                int_ctx
                    .update_message(render_pvp(
                        &acting_char,
                        &challenge,
                        selected_enemy_idx,
                        submenu,
                        Some("🔄 Turno sincronizado."),
                    ))
                    .await?;
                *ctx = int_ctx.clone();
                panel_owner_ctx = int_ctx;
                *is_initial_reply = true;
            }
            continue;
        }

        if clicker_str != acting_uid {
            int_ctx
                .reply(
                    Response::from_string(format!("⏳ Aguarde! Agora é a vez de <@{acting_uid}>."))
                        .add_emoji_prefix(emojis::ERROR)
                        .set_ephemeral(),
                )
                .await
                .ok();
            continue;
        }

        let Some(acting_char) = int_ctx.db().characters().get_by_user(&acting_uid).await? else {
            break;
        };
        let Some(view_battle) = build_pvp_view_battle(&challenge, &acting_uid) else {
            break;
        };

        if cid == "pvp_battle_next_target" {
            let count = alive_enemies_indices(&view_battle).len().max(1);
            selected_enemy_idx = (selected_enemy_idx + 1) % count;
            int_ctx
                .update_message(render_pvp(
                    &acting_char,
                    &challenge,
                    selected_enemy_idx,
                    submenu,
                    None,
                ))
                .await?;
            *ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            *is_initial_reply = true;
            continue;
        }
        if cid == "pvp_battle_open_skills" {
            submenu = BattlePanelSubmenu::PickSkill;
            int_ctx
                .update_message(render_pvp(
                    &acting_char,
                    &challenge,
                    selected_enemy_idx,
                    submenu,
                    Some("✨ Escolha sua habilidade:"),
                ))
                .await?;
            *ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            *is_initial_reply = true;
            continue;
        }
        if cid == "pvp_battle_open_items" {
            submenu = BattlePanelSubmenu::PickItem;
            int_ctx
                .update_message(render_pvp(
                    &acting_char,
                    &challenge,
                    selected_enemy_idx,
                    submenu,
                    Some("🧪 Escolha o item:"),
                ))
                .await?;
            *ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            *is_initial_reply = true;
            continue;
        }
        if cid == "pvp_battle_menu_back" {
            submenu = BattlePanelSubmenu::Main;
            int_ctx
                .update_message(render_pvp(
                    &acting_char,
                    &challenge,
                    selected_enemy_idx,
                    submenu,
                    None,
                ))
                .await?;
            *ctx = int_ctx.clone();
            panel_owner_ctx = int_ctx;
            *is_initial_reply = true;
            continue;
        }

        let hero_id = view_battle
            .allies
            .iter()
            .find(|a| a.is_hero())
            .map(|a| a.id.clone())
            .unwrap_or_else(|| "hero".to_string());
        let enemy_target_id = resolve_target_enemy_id(&view_battle, selected_enemy_idx);

        let action_opt = if cid == "pvp_battle_attack" {
            Some(BattleTurnAction::BasicAttack {
                actor_id: hero_id.clone(),
                target_id: enemy_target_id,
            })
        } else if let Some(skill_id) = cid.strip_prefix("pvp_battle_skill:") {
            let target = if is_heal_skill(skill_id) {
                hero_id.clone()
            } else {
                enemy_target_id
            };
            Some(BattleTurnAction::UseSkill {
                actor_id: hero_id.clone(),
                skill_id: skill_id.to_string(),
                target_id: target,
            })
        } else if let Some(item_id) = cid.strip_prefix("pvp_battle_item:") {
            Some(BattleTurnAction::UseItem {
                actor_id: hero_id.clone(),
                item_id: item_id.to_string(),
                target_id: hero_id.clone(),
            })
        } else if cid == "pvp_battle_guard" {
            Some(BattleTurnAction::Guard { actor_id: hero_id })
        } else if cid == "pvp_battle_swap_row" {
            Some(BattleTurnAction::SwapRow { actor_id: hero_id })
        } else if cid == "pvp_battle_flee" {
            Some(BattleTurnAction::Flee)
        } else if cid == "pvp_battle_risk_accept" {
            Some(BattleTurnAction::AcceptRiskLife)
        } else if cid == "pvp_battle_risk_flee" {
            Some(BattleTurnAction::RefuseRiskLifeFlee)
        } else {
            None
        };

        let Some(action) = action_opt else {
            continue;
        };

        match pvp_execute_turn(&int_ctx.db(), &clicker_str, challenge_id, action).await {
            Ok(outcome) => {
                submenu = BattlePanelSubmenu::Main;
                challenge = outcome.challenge;
                if challenge.status == PvpChallengeStatus::Completed {
                    let final_note = if outcome.messages.is_empty() {
                        None
                    } else {
                        Some(outcome.messages.join("\n"))
                    };
                    let end_embed = format_pvp_embed(
                        challenger,
                        challenged,
                        &challenge,
                        selected_enemy_idx,
                        final_note.as_deref(),
                    );
                    int_ctx
                        .update_message(Response::from(end_embed).remove_all_components())
                        .await?;
                    *ctx = int_ctx;
                    *is_initial_reply = true;
                    break;
                }

                let next_uid = challenge
                    .current_turn_user_id
                    .clone()
                    .unwrap_or_else(|| challenge.challenger_user_id.clone());
                let next_char = int_ctx
                    .db()
                    .characters()
                    .get_by_user(&next_uid)
                    .await?
                    .unwrap_or(acting_char);
                selected_enemy_idx = 0;
                int_ctx
                    .update_message(render_pvp(
                        &next_char,
                        &challenge,
                        selected_enemy_idx,
                        submenu,
                        None,
                    ))
                    .await?;
                *ctx = int_ctx.clone();
                panel_owner_ctx = int_ctx;
                *is_initial_reply = true;
            }
            Err(err) => {
                submenu = BattlePanelSubmenu::Main;
                notice = Some(format!("⚠️ {err}"));
                int_ctx
                    .update_message(render_pvp(
                        &acting_char,
                        &challenge,
                        selected_enemy_idx,
                        submenu,
                        notice.as_deref(),
                    ))
                    .await?;
                *ctx = int_ctx.clone();
                panel_owner_ctx = int_ctx;
                *is_initial_reply = true;
            }
        }
    }

    Ok(())
}
