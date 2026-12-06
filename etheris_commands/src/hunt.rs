use std::collections::BTreeMap;

use etheris_core::{BattleSessionKind, BattleSessionStatus, EventLogKind};
use etheris_data::items;
use etheris_database::{
    character_model::DeathCause,
    common::ConcurrencyConflictError,
    session_service::{BattleSettlementOutcome, SessionError},
};
use etheris_discord::twilight_model::{
    channel::{message::component::ButtonStyle, Message},
    user::User,
};
use etheris_framework::{util::make_multiple_rows, watcher::WatcherOptions};
use etheris_rpg::{
    data::{
        enemies::{get_enemies_by_regions, Enemy},
        Reward,
    },
    encounter, start_pve_battle_from_enemies, FighterData,
};
use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};

use crate::{
    battle_session_ui::run_pve_battle_panel,
    prelude::*,
    util::{
        acquire_component_action_lock, truncate_chars, try_acquire_session,
        SESSION_INACTIVITY_TIMEOUT,
    },
};

const HUNT_FIGHT_ID: &str = "hunt_fight";
const HUNT_REROLL_ID: &str = "hunt_reroll";
const HUNT_END_ID: &str = "hunt_end";
const MAX_TIMELINE_VISIBLE: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HuntEndReason {
    UserEnded,
    OutOfActionPoints,
    CharacterDied,
    InactivityTimeout,
    NoEnemiesAvailable,
}

impl HuntEndReason {
    fn label(self) -> &'static str {
        match self {
            Self::UserEnded => "Encerrada pelo jogador",
            Self::OutOfActionPoints => "Pontos de Ação esgotados",
            Self::CharacterDied => "Personagem morreu",
            Self::InactivityTimeout => "Tempo esgotado por inatividade",
            Self::NoEnemiesAvailable => "Nenhum inimigo disponível na região",
        }
    }

    fn color(self) -> Color {
        match self {
            Self::UserEnded => Color::LIGHT_CYAN,
            Self::OutOfActionPoints => Color::YELLOW,
            Self::CharacterDied => Color::RED,
            Self::InactivityTimeout => Color::ORANGE,
            Self::NoEnemiesAvailable => Color::LIGHT_BLUE,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct HuntSessionSummary {
    pub searches: usize,
    pub skipped: usize,
    pub ap_spent: u32,
    pub battles_won: usize,
    pub battles_lost: usize,
    pub orbs_gained: i64,
    pub xp_gained: u64,
    pub items_gained: BTreeMap<String, (String, usize)>,
    pub timeline: Vec<String>,
    pub total_timeline_events: usize,
}

impl HuntSessionSummary {
    pub fn record_timeline(&mut self, entry: impl Into<String>) {
        let entry = truncate_chars(entry.into().trim(), 140);
        if entry.is_empty() {
            return;
        }
        self.total_timeline_events += 1;
        self.timeline.push(entry);
        if self.timeline.len() > 20 {
            let drain = self.timeline.len() - 20;
            self.timeline.drain(0..drain);
        }
    }

    #[allow(dead_code)]
    pub fn record_battle_reward(&mut self, reward: &Reward) {
        if reward.orbs > 0 {
            self.orbs_gained += reward.orbs as i64;
        }
        if reward.xp > 0 {
            self.xp_gained += reward.xp as u64;
        }
        for reward_item in &reward.items {
            if reward_item.amount > 0 {
                let label = format!(
                    "{} {}",
                    reward_item.item.emoji, reward_item.item.display_name
                );
                let entry = self
                    .items_gained
                    .entry(reward_item.item.identifier.to_string())
                    .or_insert((label, 0));
                entry.1 += reward_item.amount as usize;
            }
        }
    }

    pub fn record_settlement(&mut self, settlement: &BattleSettlementOutcome) {
        if settlement.orbs_gained > 0 {
            self.orbs_gained += settlement.orbs_gained;
        }
        if settlement.xp_gained > 0 {
            self.xp_gained += settlement.xp_gained as u64;
        }
        for (item_id, qty) in &settlement.items_gained {
            if *qty > 0 {
                let label = items::get_item(item_id)
                    .map(|it| format!("{} {}", it.emoji, it.display_name))
                    .unwrap_or_else(|| format!("`{item_id}`"));
                let entry = self
                    .items_gained
                    .entry(item_id.clone())
                    .or_insert((label, 0));
                entry.1 += *qty;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_summary_embed(
        &self,
        user: &User,
        character_name: &str,
        region: world::regions::WorldRegion,
        reason: HuntEndReason,
        remaining_ap: u32,
        max_ap: u32,
        final_note: Option<&str>,
    ) -> EmbedBuilder {
        let mut desc_lines = Vec::new();
        if let Some(note) = final_note.filter(|s| !s.trim().is_empty()) {
            desc_lines.push(note.trim().to_string());
            desc_lines.push(String::new());
        }
        desc_lines.push(format!("**Motivo:** {}", reason.label()));
        desc_lines.push(format!("**Região:** {region}"));
        desc_lines.push(format!(
            "**Buscas:** `{}` · **Ignorados:** `{}`",
            self.searches, self.skipped
        ));
        desc_lines.push(format!(
            "**AP:** `-{}` gasto(s) · `{}/{}` restante(s)",
            self.ap_spent, remaining_ap, max_ap
        ));

        let mut embed = EmbedBuilder::new_common()
            .set_color(reason.color())
            .set_author(EmbedAuthor {
                name: format!("🏹 Resumo da Caçada — {character_name}"),
                icon_url: Some(user.avatar_url()),
            })
            .set_description(truncate_chars(&desc_lines.join("\n"), 3800));

        if self.battles_won + self.battles_lost > 0 {
            embed = embed.add_inlined_field(
                "⚔️ Combates",
                format!(
                    "Vitórias: `{}`\nDerrotas: `{}`",
                    self.battles_won, self.battles_lost
                ),
            );
        }

        if self.orbs_gained > 0 || self.xp_gained > 0 {
            let mut parts = Vec::new();
            if self.orbs_gained > 0 {
                parts.push(format!("{} **Orbs:** +{} ◎", emojis::ORB, self.orbs_gained));
            }
            if self.xp_gained > 0 {
                parts.push(format!("{} **XP:** +{}", emojis::XP, self.xp_gained));
            }
            embed = embed.add_inlined_field("💰 Recompensas", parts.join("\n"));
        }

        if !self.items_gained.is_empty() {
            let text = self
                .items_gained
                .values()
                .map(|(label, qty)| format!("• `{qty}x` {label}"))
                .collect::<Vec<_>>()
                .join("\n");
            embed = embed.add_not_inlined_field("🎒 Itens Obtidos", truncate_chars(&text, 1000));
        }

        if !self.timeline.is_empty() {
            let hidden = self
                .total_timeline_events
                .saturating_sub(MAX_TIMELINE_VISIBLE);
            let mut lines = Vec::new();
            if hidden > 0 {
                lines.push(format!("_... e mais {hidden} acontecimento(s) anteriores_"));
            }
            let start = self.timeline.len().saturating_sub(MAX_TIMELINE_VISIBLE);
            for (idx, item) in self.timeline[start..].iter().enumerate() {
                lines.push(format!("{}. {}", hidden + idx + 1, item));
            }
            embed = embed.add_not_inlined_field(
                "📝 Linha do Tempo",
                truncate_chars(&lines.join("\n"), 1000),
            );
        }

        embed.add_footer_text("Use /caçar para iniciar uma nova sessão")
    }

    pub fn format_event_log_entry(
        &self,
        region: world::regions::WorldRegion,
        reason: HuntEndReason,
    ) -> Option<String> {
        if self.battles_won + self.battles_lost == 0 {
            return None;
        }

        let mut parts = vec![
            format!("{} vitória(s)", self.battles_won),
            format!("-{} AP", self.ap_spent),
        ];
        if self.battles_lost > 0 {
            parts.push(format!("{} derrota(s)", self.battles_lost));
        }
        if self.orbs_gained > 0 {
            parts.push(format!("+{} ◎", self.orbs_gained));
        }
        if self.xp_gained > 0 {
            parts.push(format!("+{} XP", self.xp_gained));
        }
        let total_items: usize = self.items_gained.values().map(|(_, q)| *q).sum();
        if total_items > 0 {
            parts.push(format!("{total_items} item(ns)"));
        }

        Some(format!(
            "Caçada em {} ({}): {}.",
            region,
            reason.label(),
            parts.join(", ")
        ))
    }
}

fn roll_hunt_enemies(
    character: &CharacterModel,
    attempts: usize,
) -> Result<(Vec<Enemy>, Vec<FighterData>), &'static str> {
    let region_enemies = get_enemies_by_regions(&[character.region]);
    if region_enemies.is_empty() {
        return Err(
            "você não encontrou nenhum inimigo! Tente viajar para outra região para encontrar mais coisas interessantes.",
        );
    }

    let mut rng = StdRng::from_entropy();
    for _ in 0..attempts.max(1) {
        let candidates = region_enemies
            .iter()
            .filter_map(|e| {
                if !e.base_probability.generate_random_bool() {
                    return None;
                }
                let regions = e.regions.iter().find(|r| r.0 == character.region)?;
                Some((e.clone(), *regions))
            })
            .collect::<Vec<_>>();

        let Ok((enemy, ..)) = candidates.choose_weighted(&mut rng, |(_, (_, prob))| *prob) else {
            continue;
        };

        let mut enemies = vec![enemy.clone()];
        let allies = enemy.allies.clone().unwrap_or_default();
        for ally in allies
            .into_iter()
            .filter(|e| e.0.generate_random_bool())
            .map(|e| e.1)
        {
            if enemies.len() >= 4 {
                break;
            }
            enemies.push((*ally).clone());
        }

        let fighters = enemies
            .iter()
            .map(|e| {
                let reward =
                    e.drop
                        .to_reward(&mut rng, character.pl, e.power_level(), e.boss.is_some());
                FighterData::new_from_enemy(1, reward, e.clone())
            })
            .collect::<Vec<_>>();

        return Ok((enemies, fighters));
    }

    Err("você não encontrou nenhum inimigo! Aproveite a paz.")
}

fn build_hunt_buttons(character: &CharacterModel, current_enemy_paid: bool) -> Vec<ButtonBuilder> {
    let fight_label = if current_enemy_paid {
        "Lutar"
    } else {
        "Lutar (-1 AP)"
    };
    vec![
        ButtonBuilder::new()
            .set_custom_id(HUNT_FIGHT_ID)
            .set_label(fight_label)
            .set_emoji(Emoji::from_unicode("⚔️"))
            .set_style(ButtonStyle::Success),
        ButtonBuilder::new()
            .set_custom_id(HUNT_REROLL_ID)
            .set_label("Procurar Outro (-1 AP)")
            .set_emoji(Emoji::from_unicode("🔄"))
            .set_style(ButtonStyle::Secondary)
            .set_disabled(character.action_points < 1),
        ButtonBuilder::new()
            .set_custom_id(HUNT_END_ID)
            .set_label("Encerrar Caçada")
            .set_emoji(Emoji::from_unicode("🚪"))
            .set_style(ButtonStyle::Danger),
    ]
}

fn build_hunt_panel_response(
    user: &User,
    character: &CharacterModel,
    fighters: &[FighterData],
    current_enemy_paid: bool,
    summary: &HuntSessionSummary,
    last_note: Option<&str>,
) -> (Response, Vec<ButtonBuilder>) {
    let mut embed = encounter::build_encounter_embed(user, character, fighters);
    embed = embed.add_footer_text(format!(
        "Caçada: {} vitória(s) · {} derrota(s) · AP: {}/{} · Sincronizado Web↔Bot",
        summary.battles_won,
        summary.battles_lost,
        character.action_points,
        character.max_action_points
    ));

    let prompt = match last_note.filter(|s| !s.trim().is_empty()) {
        Some(note) => format!("{note}\nVocê quer enfrentar este alvo?"),
        None => "você encontrou um inimigo! Deseja entrar em batalha?".to_string(),
    };

    let buttons = build_hunt_buttons(character, current_enemy_paid);
    let response = Response::new_user_reply(user, prompt)
        .add_emoji_prefix("⚔️")
        .add_embed(embed)
        .set_components(make_multiple_rows(buttons.clone()));

    (response, buttons)
}

#[allow(clippy::too_many_arguments)]
fn build_hunt_summary_response(
    user: &User,
    character_name: &str,
    region: world::regions::WorldRegion,
    reason: HuntEndReason,
    remaining_ap: u32,
    max_ap: u32,
    summary: &HuntSessionSummary,
    final_note: Option<&str>,
) -> Response {
    let embed = summary.build_summary_embed(
        user,
        character_name,
        region,
        reason,
        remaining_ap,
        max_ap,
        final_note,
    );
    Response::new_user_reply(user, "caçada encerrada!")
        .add_emoji_prefix("🏹")
        .add_embed(embed)
        .remove_all_components()
}

async fn record_hunt_log(
    ctx: &CommandContext,
    user: &User,
    region: world::regions::WorldRegion,
    reason: HuntEndReason,
    summary: &HuntSessionSummary,
) -> anyhow::Result<()> {
    let Some(entry) = summary.format_event_log_entry(region, reason) else {
        return Ok(());
    };
    let mut account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&user.id.to_string())
        .await?;
    account.state.event_log.push(EventLogKind::Combat, entry);
    let _ = ctx.db().accounts().save_checked(&mut account).await;
    Ok(())
}

async fn spend_one_ap_cas(
    ctx: &CommandContext,
    user_id: &str,
) -> anyhow::Result<Option<CharacterModel>> {
    for attempt in 0..2 {
        let Some(mut ch) = ctx.db().characters().get_by_user(user_id).await? else {
            return Ok(None);
        };
        if ch.action_points < 1 {
            return Ok(None);
        }
        ch.action_points = ch.action_points.saturating_sub(1);
        match ctx.db().characters().save_checked(&mut ch).await {
            Ok(()) => return Ok(Some(ch)),
            Err(err)
                if attempt == 0 && err.downcast_ref::<ConcurrencyConflictError>().is_some() =>
            {
                continue;
            }
            Err(err) => return Err(err),
        }
    }
    Ok(None)
}

async fn ensure_hunt_character_alive(
    ctx: &CommandContext,
    character: &mut CharacterModel,
) -> anyhow::Result<bool> {
    if !character.alive {
        let cause = character
            .death_info
            .as_ref()
            .map(|d| match &d.cause {
                DeathCause::Vitality => "Sem vitalidade".to_string(),
                DeathCause::KilledBy(k) => format!("Morto(a) por {k}"),
                DeathCause::Age => "Idade".to_string(),
            })
            .unwrap_or_else(|| "Morto(a) em caçada".to_string());
        let _ = ctx
            .db()
            .accounts()
            .record_death_for_character(character, cause)
            .await;
        return Ok(false);
    }

    if let Some(death_info) = character.check_for_death() {
        let _ = ctx.db().characters().save_checked(character).await;
        let cause = match death_info.cause {
            DeathCause::Vitality => "Sem vitalidade".to_string(),
            DeathCause::KilledBy(killer_name) => format!("Morto(a) por {killer_name}"),
            DeathCause::Age => "Idade".to_string(),
        };
        let _ = ctx
            .db()
            .accounts()
            .record_death_for_character(character, cause)
            .await;
        return Ok(false);
    }

    Ok(true)
}

#[command("Explore a região visando apenas inimigos para enfrentar!")]
#[name("caçar")]
#[character_required(true)]
pub async fn hunt(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let Some(session_guard) = try_acquire_session("caçar", author.id) else {
        ctx.send(
            Response::new_user_reply(
                &author,
                "você já está em uma caçada ativa! Encerre a sessão atual antes de iniciar outra.",
            )
            .add_emoji_prefix(emojis::ERROR)
            .set_ephemeral(),
        )
        .await?;
        return Ok(());
    };

    let character = parse_user_character!(ctx, author);

    if character.active_battle.is_some() {
        let mut panel_msg = ctx
            .send(
                Response::new_user_reply(&author, "retomando seu combate ativo...")
                    .add_emoji_prefix("⚔️"),
            )
            .await?;
        tokio::spawn(async move {
            let _session = session_guard;
            let mut is_initial = true;
            if let Err(err) = run_pve_battle_panel(
                &mut ctx,
                &author,
                &mut panel_msg,
                &mut is_initial,
                Some("⚔️ Combate ativo retomado da sessão Web/Discord!"),
            )
            .await
            {
                tracing::warn!(error = %err, "Failed to resume active battle in hunt");
            }
        });
        return Ok(());
    }

    if character.action_points < 1 {
        ctx.send(
            Response::new_user_reply(
                &author,
                "você precisa de **1 ponto de ação** para caçar! Veja quando seus pontos de ações recarregam em **/perfil**.\n❓ **Dica**: estudar (`/estudar`) faz seus pontos de ação aumentarem e recarregarem mais rápido!",
            )
            .add_emoji_prefix(emojis::ERROR)
            .set_ephemeral(),
        )
        .await?;
        return Ok(());
    }

    verify_user_cooldown!(ctx, author, "HUNT");

    let (initial_enemies, initial_fighters) = match roll_hunt_enemies(&character, 1) {
        Ok(res) => res,
        Err(msg) => {
            ctx.send(
                Response::new_user_reply(&author, msg)
                    .add_emoji_prefix(emojis::ERROR)
                    .set_ephemeral(),
            )
            .await?;
            return Ok(());
        }
    };

    ctx.db()
        .cooldowns()
        .create_cooldown(
            author.id,
            "HUNT",
            chrono::Duration::try_seconds(10).unwrap(),
        )
        .await?;

    let updated_char = spend_one_ap_cas(&ctx, &author.id.to_string())
        .await?
        .unwrap_or(character);

    let mut summary = HuntSessionSummary {
        searches: 1,
        ap_spent: 1,
        ..Default::default()
    };
    let enemy_label = initial_enemies
        .first()
        .map(|e| e.name.to_string())
        .unwrap_or_else(|| "Inimigo".to_string());
    summary.record_timeline(format!("🔎 Encontrou {enemy_label}"));

    let (panel_response, buttons) = build_hunt_panel_response(
        &author,
        &updated_char,
        &initial_fighters,
        true,
        &summary,
        None,
    );

    let panel_msg = ctx.send(panel_response).await?;

    tokio::spawn(async move {
        let _session = session_guard;
        if let Err(err) =
            run_hunt_session(ctx, author, panel_msg, initial_enemies, buttons, summary).await
        {
            tracing::warn!(error = %err, "Failed to handle hunt session");
        }
    });

    Ok(())
}

async fn run_hunt_session(
    mut ctx: CommandContext,
    author: User,
    mut panel_msg: Message,
    mut current_enemies: Vec<Enemy>,
    mut current_buttons: Vec<ButtonBuilder>,
    mut summary: HuntSessionSummary,
) -> anyhow::Result<()> {
    let author_id = author.id;
    let user_id_str = author_id.to_string();
    let mut panel_owner_ctx = ctx.clone();
    let mut is_initial_reply = true;
    let mut current_enemy_paid = true;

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
            let (name, region, rem_ap, max_ap) =
                if let Ok(Some(ch)) = ctx.db().characters().get_by_user(&user_id_str).await {
                    (ch.name, ch.region, ch.action_points, ch.max_action_points)
                } else {
                    (
                        author.name.clone(),
                        world::regions::WorldRegion::Greenagis,
                        0,
                        10,
                    )
                };
            let summary_resp = build_hunt_summary_response(
                &author,
                &name,
                region,
                HuntEndReason::InactivityTimeout,
                rem_ap,
                max_ap,
                &summary,
                None,
            );
            panel_owner_ctx
                .update_panel_message(&panel_msg, is_initial_reply, summary_resp)
                .await
                .ok();
            record_hunt_log(
                &ctx,
                &author,
                region,
                HuntEndReason::InactivityTimeout,
                &summary,
            )
            .await
            .ok();
            break;
        };

        let data = collected.parse_message_component_data()?;
        let mut click_ctx = CommandContext::from_with_interaction(&ctx, Box::new(collected));

        let Some(click_lock) =
            acquire_component_action_lock(&mut click_ctx, &author, "caçar").await?
        else {
            continue;
        };

        let Some(mut character) = click_ctx
            .db()
            .characters()
            .get_by_user(&user_id_str)
            .await?
        else {
            drop(click_lock);
            break;
        };

        if !ensure_hunt_character_alive(&click_ctx, &mut character).await? {
            let summary_resp = build_hunt_summary_response(
                &author,
                &character.name,
                character.region,
                HuntEndReason::CharacterDied,
                character.action_points,
                character.max_action_points,
                &summary,
                Some("💀 Seu personagem não resistiu aos ferimentos."),
            );
            click_ctx.update_message(summary_resp).await.ok();
            record_hunt_log(
                &click_ctx,
                &author,
                character.region,
                HuntEndReason::CharacterDied,
                &summary,
            )
            .await
            .ok();
            drop(click_lock);
            break;
        }

        if character.active_battle.is_some() {
            drop(click_lock);
            ctx = click_ctx.clone();
            is_initial_reply = true;
            let _ = run_pve_battle_panel(
                &mut ctx,
                &author,
                &mut panel_msg,
                &mut is_initial_reply,
                Some("⚔️ Combate ativo retomado!"),
            )
            .await?;
            break;
        }

        match data.custom_id.as_str() {
            HUNT_END_ID => {
                let summary_resp = build_hunt_summary_response(
                    &author,
                    &character.name,
                    character.region,
                    HuntEndReason::UserEnded,
                    character.action_points,
                    character.max_action_points,
                    &summary,
                    None,
                );
                click_ctx.update_message(summary_resp).await.ok();
                record_hunt_log(
                    &click_ctx,
                    &author,
                    character.region,
                    HuntEndReason::UserEnded,
                    &summary,
                )
                .await
                .ok();
                drop(click_lock);
                break;
            }
            HUNT_REROLL_ID => {
                if character.action_points < 1 {
                    click_ctx
                        .reply(
                            Response::new_user_reply(
                                &author,
                                "você precisa de **1 ponto de ação** para procurar outro inimigo!",
                            )
                            .add_emoji_prefix(emojis::ERROR)
                            .set_ephemeral(),
                        )
                        .await?;
                    drop(click_lock);
                    continue;
                }

                let (next_enemies, next_fighters) = match roll_hunt_enemies(&character, 3) {
                    Ok(res) => res,
                    Err(msg) => {
                        let summary_resp = build_hunt_summary_response(
                            &author,
                            &character.name,
                            character.region,
                            HuntEndReason::NoEnemiesAvailable,
                            character.action_points,
                            character.max_action_points,
                            &summary,
                            Some(msg),
                        );
                        click_ctx.update_message(summary_resp).await.ok();
                        record_hunt_log(
                            &click_ctx,
                            &author,
                            character.region,
                            HuntEndReason::NoEnemiesAvailable,
                            &summary,
                        )
                        .await
                        .ok();
                        drop(click_lock);
                        break;
                    }
                };

                character = spend_one_ap_cas(&click_ctx, &user_id_str)
                    .await?
                    .unwrap_or(character);

                summary.ap_spent += 1;
                summary.skipped += 1;
                summary.searches += 1;
                let next_name = next_enemies
                    .first()
                    .map(|e| e.name.to_string())
                    .unwrap_or_else(|| "Inimigo".to_string());
                summary.record_timeline(format!("🔄 Trocou de alvo para {next_name}"));

                current_enemies = next_enemies;
                current_enemy_paid = true;

                let (panel, next_buttons) = build_hunt_panel_response(
                    &author,
                    &character,
                    &next_fighters,
                    current_enemy_paid,
                    &summary,
                    Some("🔄 Você deixou o alvo anterior para trás e encontrou outro inimigo (-1 AP)."),
                );
                current_buttons = next_buttons;
                click_ctx.update_message(panel).await?;
                ctx = click_ctx.clone();
                panel_owner_ctx = click_ctx;
                is_initial_reply = true;
                drop(click_lock);
            }
            HUNT_FIGHT_ID => {
                if !current_enemy_paid {
                    let Some(_after_spend) = spend_one_ap_cas(&click_ctx, &user_id_str).await?
                    else {
                        let summary_resp = build_hunt_summary_response(
                            &author,
                            &character.name,
                            character.region,
                            HuntEndReason::OutOfActionPoints,
                            0,
                            character.max_action_points,
                            &summary,
                            Some("⚠️ Seus Pontos de Ação acabaram antes deste combate."),
                        );
                        click_ctx.update_message(summary_resp).await.ok();
                        record_hunt_log(
                            &click_ctx,
                            &author,
                            character.region,
                            HuntEndReason::OutOfActionPoints,
                            &summary,
                        )
                        .await
                        .ok();
                        drop(click_lock);
                        break;
                    };
                    summary.ap_spent += 1;
                }

                let disabled_buttons = current_buttons
                    .clone()
                    .into_iter()
                    .map(|b| {
                        let cid = b.data.custom_id.clone().unwrap_or_default();
                        b.set_disabled(true).set_style(if cid == HUNT_FIGHT_ID {
                            ButtonStyle::Success
                        } else {
                            ButtonStyle::Secondary
                        })
                    })
                    .collect::<Vec<_>>();

                click_ctx
                    .update_message(
                        Response::default().set_components(make_multiple_rows(disabled_buttons)),
                    )
                    .await
                    .ok();

                let seed = StdRng::from_entropy().gen::<u64>();
                if let Err(err) = start_pve_battle_from_enemies(
                    &click_ctx.db(),
                    &user_id_str,
                    BattleSessionKind::WildEncounter,
                    true,
                    seed,
                    vec![],
                    &current_enemies,
                    0,
                )
                .await
                {
                    if matches!(err, SessionError::BattleInProgress) {
                        drop(click_lock);
                        ctx = click_ctx;
                        is_initial_reply = true;
                        let _ = run_pve_battle_panel(
                            &mut ctx,
                            &author,
                            &mut panel_msg,
                            &mut is_initial_reply,
                            Some("⚔️ Retomando batalha em andamento!"),
                        )
                        .await?;
                        break;
                    }
                    click_ctx
                        .reply(
                            Response::new_user_reply(&author, format!("{err}"))
                                .add_emoji_prefix(emojis::ERROR)
                                .set_ephemeral(),
                        )
                        .await
                        .ok();
                    drop(click_lock);
                    break;
                }

                ctx = click_ctx;
                drop(click_lock);

                let enemy_name = current_enemies
                    .first()
                    .map(|e| e.name.to_string())
                    .unwrap_or_else(|| "Inimigo".to_string());

                is_initial_reply = true;
                let Some(settlement) = run_pve_battle_panel(
                    &mut ctx,
                    &author,
                    &mut panel_msg,
                    &mut is_initial_reply,
                    None,
                )
                .await?
                else {
                    break;
                };

                let last_note = match settlement.status {
                    BattleSessionStatus::Victory => {
                        summary.battles_won += 1;
                        summary.record_settlement(&settlement);
                        summary.record_timeline(format!("⚔️ Venceu {enemy_name}"));
                        format!("⚔️ Você venceu **{enemy_name}**!")
                    }
                    BattleSessionStatus::Fled => {
                        summary.record_timeline(format!("🏃 Recuou de {enemy_name}"));
                        format!("🏃 Você recuou do combate contra **{enemy_name}**.")
                    }
                    _ => {
                        summary.battles_lost += 1;
                        summary.record_timeline(format!("💥 Derrotado por {enemy_name}"));
                        format!("💥 Você foi derrotado por **{enemy_name}**.")
                    }
                };

                let Some(mut fresh_char) = ctx.db().characters().get_by_user(&user_id_str).await?
                else {
                    break;
                };

                if !ensure_hunt_character_alive(&ctx, &mut fresh_char).await? {
                    let summary_resp = build_hunt_summary_response(
                        &author,
                        &fresh_char.name,
                        fresh_char.region,
                        HuntEndReason::CharacterDied,
                        fresh_char.action_points,
                        fresh_char.max_action_points,
                        &summary,
                        Some(&last_note),
                    );
                    ctx.send(summary_resp).await.ok();
                    record_hunt_log(
                        &ctx,
                        &author,
                        fresh_char.region,
                        HuntEndReason::CharacterDied,
                        &summary,
                    )
                    .await
                    .ok();
                    break;
                }

                if fresh_char.action_points < 1 {
                    let summary_resp = build_hunt_summary_response(
                        &author,
                        &fresh_char.name,
                        fresh_char.region,
                        HuntEndReason::OutOfActionPoints,
                        0,
                        fresh_char.max_action_points,
                        &summary,
                        Some(&last_note),
                    );
                    ctx.send(summary_resp).await?;
                    record_hunt_log(
                        &ctx,
                        &author,
                        fresh_char.region,
                        HuntEndReason::OutOfActionPoints,
                        &summary,
                    )
                    .await
                    .ok();
                    break;
                }

                let (next_enemies, next_fighters) = match roll_hunt_enemies(&fresh_char, 3) {
                    Ok(res) => res,
                    Err(msg) => {
                        let note = format!("{last_note}\n{msg}");
                        let summary_resp = build_hunt_summary_response(
                            &author,
                            &fresh_char.name,
                            fresh_char.region,
                            HuntEndReason::NoEnemiesAvailable,
                            fresh_char.action_points,
                            fresh_char.max_action_points,
                            &summary,
                            Some(&note),
                        );
                        ctx.send(summary_resp).await?;
                        record_hunt_log(
                            &ctx,
                            &author,
                            fresh_char.region,
                            HuntEndReason::NoEnemiesAvailable,
                            &summary,
                        )
                        .await
                        .ok();
                        break;
                    }
                };

                current_enemies = next_enemies;
                current_enemy_paid = false;
                summary.searches += 1;

                let (panel, next_buttons) = build_hunt_panel_response(
                    &author,
                    &fresh_char,
                    &next_fighters,
                    current_enemy_paid,
                    &summary,
                    Some(&last_note),
                );
                current_buttons = next_buttons;
                panel_msg = ctx.send(panel).await?;
                panel_owner_ctx = ctx.clone();
                is_initial_reply = false;
            }
            _ => {
                drop(click_lock);
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy_user() -> User {
        User {
            accent_color: None,
            avatar: None,
            avatar_decoration: None,
            banner: None,
            bot: false,
            discriminator: 0,
            email: None,
            flags: None,
            global_name: Some("Hunter".to_string()),
            id: Id::new(42),
            locale: None,
            mfa_enabled: None,
            name: "hunter".to_string(),
            premium_type: None,
            public_flags: None,
            system: None,
            verified: None,
        }
    }

    #[test]
    fn test_hunt_summary_and_log_entry() {
        let mut summary = HuntSessionSummary {
            searches: 3,
            skipped: 1,
            ap_spent: 3,
            ..Default::default()
        };
        assert!(summary
            .format_event_log_entry(
                world::regions::WorldRegion::Greenagis,
                HuntEndReason::UserEnded
            )
            .is_none());

        summary.battles_won = 2;
        summary.orbs_gained = 55;
        summary.xp_gained = 90;
        summary.record_timeline("⚔️ Venceu Bandido");

        let entry = summary
            .format_event_log_entry(
                world::regions::WorldRegion::Greenagis,
                HuntEndReason::UserEnded,
            )
            .expect("should produce log entry after battle");
        assert!(entry.contains("Greenagis"));
        assert!(entry.contains("2 vitória(s)"));
        assert!(entry.contains("-3 AP"));
        assert!(entry.contains("+55 ◎"));
        assert!(entry.contains("+90 XP"));

        let embed = summary
            .build_summary_embed(
                &dummy_user(),
                "Kael",
                world::regions::WorldRegion::Greenagis,
                HuntEndReason::UserEnded,
                7,
                10,
                None,
            )
            .build();
        assert!(embed.fields.iter().any(|f| f.name == "⚔️ Combates"));
        assert!(embed.fields.iter().any(|f| f.name == "💰 Recompensas"));
    }
}
