use std::{
    collections::{HashMap, VecDeque},
    time::Duration,
};

use bitflags::bitflags;
use etheris_common::Color;
use etheris_core::{EventLogKind, QuestCompletionReport, QuestProgressUpdate};
use etheris_data::{
    emojis,
    items::{get_item, Item, ItemTag},
    world::regions::WorldRegion,
    ItemValue,
};
use etheris_database::{
    character_model::{CharacterModel, DeathCause},
    common::DatabaseDateTime,
    quest_service::{
        complete_character_quest_directly, ensure_legacy_tags_migrated, fail_character_quest,
        on_character_quest_event_flag, remove_character_quest_flag, start_character_quest,
    },
};
use etheris_discord::{
    twilight_model::{
        channel::{message::component::ButtonStyle, Message},
        user::User,
    },
    *,
};
use etheris_framework::{util::make_multiple_rows, watcher::WatcherOptions, UserCommandGuard, *};
use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};

use crate::{
    data::{enemies::Enemy, Reward},
    encounter,
    shop::Shop,
    FighterData,
};

use self::list::{prelude::get_enemies_by_regions, EventBuildState, ALL_EVENTS};

use super::*;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ControllerAction {
    PickAEvent,
}

bitflags! {
    #[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct ControllerFlag: u8 {
        const EXPLORING = 1 << 0;
    }
}

#[derive(Debug)]
pub struct ExplorationPanelHandle {
    pub current_event: Event,
    pub buttons: Vec<ButtonBuilder>,
    pub panel_message: Message,
    pub panel_owner_ctx: CommandContext,
    pub is_initial_reply: bool,
}

#[derive(Debug)]
pub struct EventController {
    pub user: User,
    pub ctx: CommandContext,
    pub event_queue: VecDeque<Event>,

    pub flags: ControllerFlag,
    pub ticks: usize,
    pub summary: ExplorationSessionSummary,

    last_interaction: Option<Interaction>,
    session_mode: bool,
    last_outcome_lines: Vec<String>,
    skipped_via_pick_event: bool,
    panel_needs_resend: bool,
    pending_click_ctx: Option<(CommandContext, Vec<ButtonBuilder>, String)>,
    active_click_lock: Option<UserCommandGuard>,
}

impl EventController {
    pub fn new(user: User, ctx: CommandContext, event_queue: Vec<Event>) -> Self {
        Self {
            user,
            ctx,
            event_queue: event_queue.into(),
            ticks: 0,
            last_interaction: None,
            flags: ControllerFlag::empty(),
            summary: ExplorationSessionSummary::default(),
            session_mode: false,
            last_outcome_lines: Vec::new(),
            skipped_via_pick_event: false,
            panel_needs_resend: false,
            pending_click_ctx: None,
            active_click_lock: None,
        }
    }

    pub async fn start_exploration_session(
        &mut self,
    ) -> anyhow::Result<Option<ExplorationPanelHandle>> {
        self.session_mode = true;
        self.flags.insert(ControllerFlag::EXPLORING);

        let Some(mut character) = self
            .ctx
            .db()
            .characters()
            .get_by_user(&self.user.id.to_string())
            .await?
        else {
            return Ok(None);
        };

        ensure_legacy_tags_migrated(&mut character, DatabaseDateTime::now().0);

        let Some((current_event, buttons)) = self.pop_next_actionable_event(&character).await?
        else {
            return Ok(None);
        };

        let response = self.build_event_panel_response(&character, &current_event, &buttons);
        let panel_message = self.ctx.send(response).await?;
        let panel_owner_ctx = self.ctx.clone();

        Ok(Some(ExplorationPanelHandle {
            current_event,
            buttons,
            panel_message,
            panel_owner_ctx,
            is_initial_reply: true,
        }))
    }

    pub async fn run_exploration_session(
        mut self,
        handle: ExplorationPanelHandle,
    ) -> anyhow::Result<()> {
        self.session_mode = true;
        self.flags.insert(ControllerFlag::EXPLORING);

        let ExplorationPanelHandle {
            mut current_event,
            mut buttons,
            mut panel_message,
            mut panel_owner_ctx,
            mut is_initial_reply,
        } = handle;

        let user_id = self.user.id;

        loop {
            let collected = self
                .ctx
                .watcher
                .await_single_component(
                    panel_message.id,
                    move |interaction| interaction.author_id() == Some(user_id),
                    WatcherOptions {
                        timeout: EXPLORATION_INACTIVITY_TIMEOUT,
                    },
                )
                .await;

            let Ok(Some(interaction)) = collected else {
                let (char_name, region, rem_ap, max_ap) = self.fetch_summary_meta().await;
                let summary_resp = self.build_summary_response(
                    &char_name,
                    region,
                    ExplorationEndReason::InactivityTimeout,
                    rem_ap,
                    max_ap,
                    None,
                );
                panel_owner_ctx
                    .update_panel_message(&panel_message, is_initial_reply, summary_resp)
                    .await
                    .ok();
                self.record_session_log(region, ExplorationEndReason::InactivityTimeout)
                    .await
                    .ok();
                break;
            };

            let data = interaction.parse_message_component_data()?;
            self.last_interaction = Some(interaction.clone());
            let mut click_ctx =
                CommandContext::from_with_interaction(&self.ctx, Box::new(interaction));

            let Some(click_lock) = self.acquire_click_lock(&mut click_ctx).await? else {
                continue;
            };

            let Some(mut character) = self
                .ctx
                .db()
                .characters()
                .get_by_user(&user_id.to_string())
                .await?
            else {
                drop(click_lock);
                break;
            };

            ensure_legacy_tags_migrated(&mut character, DatabaseDateTime::now().0);

            if !self.ensure_character_alive(&mut character).await? {
                let summary_resp = self.build_summary_response(
                    &character.name,
                    character.region,
                    ExplorationEndReason::CharacterDied,
                    character.action_points,
                    character.max_action_points,
                    Some("💀 Seu personagem não resistiu aos ferimentos."),
                );
                click_ctx.update_message(summary_resp).await.ok();
                self.record_session_log(character.region, ExplorationEndReason::CharacterDied)
                    .await
                    .ok();
                drop(click_lock);
                break;
            }

            if data.custom_id == END_EXPLORATION_CUSTOM_ID {
                let summary_resp = self.build_summary_response(
                    &character.name,
                    character.region,
                    ExplorationEndReason::UserEnded,
                    character.action_points,
                    character.max_action_points,
                    None,
                );
                click_ctx.update_message(summary_resp).await.ok();
                self.record_session_log(character.region, ExplorationEndReason::UserEnded)
                    .await
                    .ok();
                drop(click_lock);
                break;
            }

            if character.action_points == 0 {
                let summary_resp = self.build_summary_response(
                    &character.name,
                    character.region,
                    ExplorationEndReason::OutOfActionPoints,
                    0,
                    character.max_action_points,
                    Some("⚠️ Seus Pontos de Ação acabaram antes desta ação."),
                );
                click_ctx.update_message(summary_resp).await.ok();
                self.record_session_log(character.region, ExplorationEndReason::OutOfActionPoints)
                    .await
                    .ok();
                drop(click_lock);
                break;
            }

            let Some(action) = current_event
                .actions
                .iter()
                .find(|a| a.name == data.custom_id)
                .cloned()
            else {
                drop(click_lock);
                continue;
            };

            self.ticks += 1;
            self.last_outcome_lines.clear();
            self.skipped_via_pick_event = false;
            self.panel_needs_resend = false;
            self.pending_click_ctx = Some((click_ctx, buttons.clone(), data.custom_id.clone()));
            self.active_click_lock = Some(click_lock);

            self.execute_one_of_multiple_consequences(&character, action.consequences)
                .await?;

            for extra in action.extra_consequences {
                if extra.probability.generate_random_bool() {
                    self.execute_single_consequence(extra).await?;
                }
            }

            // Drain purely informative (actionless) events from the queue head so their outcome is shown.
            self.drain_actionless_events().await?;

            let Some(mut character) = self
                .ctx
                .db()
                .characters()
                .get_by_user(&user_id.to_string())
                .await?
            else {
                self.active_click_lock.take();
                break;
            };
            ensure_legacy_tags_migrated(&mut character, DatabaseDateTime::now().0);

            if !self.ensure_character_alive(&mut character).await? {
                self.active_click_lock.take();
                let final_note = self.joined_last_outcome();
                let summary_resp = self.build_summary_response(
                    &character.name,
                    character.region,
                    ExplorationEndReason::CharacterDied,
                    character.action_points,
                    character.max_action_points,
                    final_note.as_deref(),
                );
                self.deliver_session_response(
                    summary_resp,
                    &mut panel_message,
                    &mut panel_owner_ctx,
                    &mut is_initial_reply,
                )
                .await
                .ok();
                self.record_session_log(character.region, ExplorationEndReason::CharacterDied)
                    .await
                    .ok();
                break;
            }

            if self.skipped_via_pick_event {
                self.summary.events_ignored += 1;
                if self.last_outcome_lines.is_empty() {
                    self.last_outcome_lines
                        .push("⏭️ Você ignorou e seguiu explorando.".to_string());
                }
                self.summary.record_timeline("⏭️ Evento ignorado");
            } else if self.event_queue.is_empty() {
                // Root encounter completed -> charge 1 AP
                if character.action_points > 0 {
                    character.action_points = character.action_points.saturating_sub(1);
                    self.ctx.db().characters().save(character.clone()).await?;
                    self.summary.ap_spent += 1;
                }
                self.summary.encounters_resolved += 1;

                if character.action_points == 0 {
                    self.active_click_lock.take();
                    let final_note = self.joined_last_outcome();
                    let summary_resp = self.build_summary_response(
                        &character.name,
                        character.region,
                        ExplorationEndReason::OutOfActionPoints,
                        0,
                        character.max_action_points,
                        final_note.as_deref(),
                    );
                    self.deliver_session_response(
                        summary_resp,
                        &mut panel_message,
                        &mut panel_owner_ctx,
                        &mut is_initial_reply,
                    )
                    .await?;
                    self.record_session_log(
                        character.region,
                        ExplorationEndReason::OutOfActionPoints,
                    )
                    .await
                    .ok();
                    break;
                }
            }

            let next_event = self.pop_next_actionable_event(&character).await?;
            self.active_click_lock.take();

            let Some((next_ev, next_buttons)) = next_event else {
                let final_note = self.joined_last_outcome();
                let summary_resp = self.build_summary_response(
                    &character.name,
                    character.region,
                    ExplorationEndReason::NoEventsAvailable,
                    character.action_points,
                    character.max_action_points,
                    final_note.as_deref(),
                );
                self.deliver_session_response(
                    summary_resp,
                    &mut panel_message,
                    &mut panel_owner_ctx,
                    &mut is_initial_reply,
                )
                .await?;
                self.record_session_log(character.region, ExplorationEndReason::NoEventsAvailable)
                    .await
                    .ok();
                break;
            };

            current_event = next_ev;
            buttons = next_buttons;
            let next_panel = self.build_event_panel_response(&character, &current_event, &buttons);
            self.deliver_session_response(
                next_panel,
                &mut panel_message,
                &mut panel_owner_ctx,
                &mut is_initial_reply,
            )
            .await?;
        }

        self.active_click_lock.take();
        self.pending_click_ctx.take();
        Ok(())
    }

    async fn acquire_click_lock(
        &self,
        click_ctx: &mut CommandContext,
    ) -> anyhow::Result<Option<UserCommandGuard>> {
        if click_ctx.client.is_user_fighting(self.user.id).await {
            click_ctx
                .reply(
                    Response::new_user_reply(
                        &self.user,
                        "termine sua batalha antes de usar um comando!",
                    )
                    .add_emoji_prefix(emojis::ERROR)
                    .set_ephemeral(),
                )
                .await?;
            return Ok(None);
        }

        let guard = match click_ctx
            .client
            .try_lock_user_for_timeout(self.user.id, "explorar", Duration::from_millis(1500))
            .await
        {
            Ok(guard) => guard,
            Err(active) => {
                tracing::warn!(
                    user_id = %self.user.id,
                    command = "explorar",
                    active_command = ?active,
                    "Rejected exploration component action because user already has an active command lock"
                );
                click_ctx
                    .reply(
                        Response::new_user_reply(
                            &self.user,
                            format_busy_command_message(active.as_deref()),
                        )
                        .add_emoji_prefix(emojis::ERROR)
                        .set_ephemeral(),
                    )
                    .await?;
                return Ok(None);
            }
        };

        if click_ctx.client.is_user_fighting(self.user.id).await {
            click_ctx
                .reply(
                    Response::new_user_reply(
                        &self.user,
                        "termine sua batalha antes de usar um comando!",
                    )
                    .add_emoji_prefix(emojis::ERROR)
                    .set_ephemeral(),
                )
                .await?;
            return Ok(None);
        }

        Ok(Some(guard))
    }

    async fn freeze_panel_for_subflow(&mut self) -> anyhow::Result<Option<Message>> {
        let mut panel_msg = None;
        if let Some((mut click_ctx, buttons, chosen_id)) = self.pending_click_ctx.take() {
            panel_msg = click_ctx.interaction.message.clone();
            let disabled_buttons = buttons
                .into_iter()
                .map(|b| {
                    let custom_id = b.data.custom_id.clone().unwrap_or_default();
                    b.set_disabled(true).set_style(if custom_id == chosen_id {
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
            self.ctx = click_ctx;
        }

        self.active_click_lock.take();
        self.panel_needs_resend = true;
        Ok(panel_msg)
    }

    async fn deliver_session_response(
        &mut self,
        response: Response,
        panel_message: &mut Message,
        panel_owner_ctx: &mut CommandContext,
        is_initial_reply: &mut bool,
    ) -> anyhow::Result<()> {
        if !self.panel_needs_resend {
            if let Some((mut click_ctx, _, _)) = self.pending_click_ctx.take() {
                click_ctx.update_message(response).await?;
                self.ctx = click_ctx.clone();
                *panel_owner_ctx = click_ctx;
                *is_initial_reply = true;
                return Ok(());
            }
        }

        let new_message = self.ctx.send(response).await?;
        *panel_message = new_message;
        *panel_owner_ctx = self.ctx.clone();
        *is_initial_reply = false;
        self.panel_needs_resend = false;
        Ok(())
    }

    fn format_event_message(&self, character: &CharacterModel, event: &Event) -> String {
        let message = match &event.message {
            EventMessage::Single(message) => (*message).to_string(),
            EventMessage::SingleString(message) => message.clone(),
            EventMessage::Multiple(messages) => messages
                .choose(&mut StdRng::from_entropy())
                .copied()
                .unwrap_or("TEXTO INVÁLIDO")
                .to_string(),
            EventMessage::MultipleString(messages) => messages
                .choose(&mut StdRng::from_entropy())
                .cloned()
                .unwrap_or_else(|| String::from("TEXTO INVÁLIDO")),
            EventMessage::Conditional(messages) => messages
                .iter()
                .filter(|m| self.compute_condition(character, &m.0))
                .map(|m| m.1.clone())
                .collect::<Vec<_>>()
                .first()
                .cloned()
                .unwrap_or_else(|| {
                    "TEXTO INVÁLIDO OU NENHUMA CONDIÇÃO TEXTUAL CUMPRIDA.".to_string()
                }),
        };

        message
            .replace("[REGION]", &format!("{}", character.region))
            .replace("[NAME]", &character.name)
    }

    fn build_event_buttons(
        &self,
        character: &CharacterModel,
        event: &Event,
    ) -> (Vec<ButtonBuilder>, Vec<ButtonBuilder>) {
        let mut action_buttons = Vec::new();
        for action in event.actions.iter() {
            if !action.probability.generate_random_bool() {
                continue;
            }

            let mut button = ButtonBuilder::new()
                .set_custom_id(&action.name)
                .set_label(&action.name);

            if action
                .conditions
                .iter()
                .any(|c| !self.compute_condition(character, c))
            {
                button = button.set_disabled(true);
            }

            if let Some(emoji) = action.emoji {
                button = button.set_emoji(emoji);
            }

            action_buttons.push(button);
        }

        if action_buttons.is_empty() {
            return (Vec::new(), Vec::new());
        }

        let mut all_buttons = action_buttons.clone();
        all_buttons.push(
            ButtonBuilder::new()
                .set_custom_id(END_EXPLORATION_CUSTOM_ID)
                .set_label("Encerrar Exploração")
                .set_emoji(Emoji::from_unicode("🚪"))
                .set_style(ButtonStyle::Danger),
        );

        (action_buttons, all_buttons)
    }

    async fn drain_actionless_events(&mut self) -> anyhow::Result<()> {
        let Some(mut character) = self
            .ctx
            .db()
            .characters()
            .get_by_user(&self.user.id.to_string())
            .await?
        else {
            return Ok(());
        };
        ensure_legacy_tags_migrated(&mut character, DatabaseDateTime::now().0);

        while self
            .event_queue
            .front()
            .is_some_and(|ev| ev.actions.is_empty())
        {
            let ev = self.event_queue.pop_front().unwrap();
            let msg = self.format_event_message(&character, &ev);
            let formatted = format!("{} {msg}", ev.emoji);
            self.last_outcome_lines.push(formatted.clone());
            self.summary.record_timeline(formatted);
        }

        Ok(())
    }

    async fn pop_next_actionable_event(
        &mut self,
        character: &CharacterModel,
    ) -> anyhow::Result<Option<(Event, Vec<ButtonBuilder>)>> {
        for _ in 0..8 {
            if let Some(ev) = self.event_queue.pop_front() {
                if ev.actions.is_empty() {
                    let msg = self.format_event_message(character, &ev);
                    let formatted = format!("{} {msg}", ev.emoji);
                    self.last_outcome_lines.push(formatted.clone());
                    self.summary.record_timeline(formatted);
                    continue;
                }

                let (action_buttons, all_buttons) = self.build_event_buttons(character, &ev);
                if action_buttons.is_empty() {
                    let msg = self.format_event_message(character, &ev);
                    let formatted = format!("{} {msg}", ev.emoji);
                    self.last_outcome_lines.push(formatted.clone());
                    self.summary.record_timeline(formatted);
                    continue;
                }

                return Ok(Some((ev, all_buttons)));
            }

            let Some(picked) = self.pick_event(character.clone()) else {
                return Ok(None);
            };
            self.event_queue.push_back(picked);
        }

        Ok(None)
    }

    fn build_event_panel_response(
        &self,
        character: &CharacterModel,
        event: &Event,
        buttons: &[ButtonBuilder],
    ) -> Response {
        let event_message = self.format_event_message(character, event);
        let outcome_desc = if self.last_outcome_lines.is_empty() {
            "Escolha uma ação abaixo para continuar explorando ou encerre a sessão para ver o resumo."
                .to_string()
        } else {
            truncate_chars(&self.last_outcome_lines.join("\n"), 3800)
        };

        let embed = EmbedBuilder::new_common()
            .set_color(Color::LIGHT_CYAN)
            .set_author(EmbedAuthor {
                name: format!("🧭 Exploração — {}", character.name),
                icon_url: Some(self.user.avatar_url()),
            })
            .set_description(outcome_desc)
            .add_footer_text(format!(
                "Encontros: {} · AP: {}/{} · Região: {} · Expira em 3 min",
                self.summary.encounters_resolved,
                character.action_points,
                character.max_action_points,
                character.region
            ));

        Response::new_user_reply(&self.user, event_message)
            .add_emoji_prefix(event.emoji)
            .add_embed(embed)
            .set_components(make_multiple_rows(buttons.to_vec()))
    }

    fn build_summary_response(
        &self,
        character_name: &str,
        region: WorldRegion,
        reason: ExplorationEndReason,
        remaining_ap: u32,
        max_ap: u32,
        final_note: Option<&str>,
    ) -> Response {
        let embed = self.summary.build_summary_embed(
            &self.user,
            character_name,
            region,
            reason,
            remaining_ap,
            max_ap,
            final_note,
        );

        Response::new_user_reply(&self.user, "exploração encerrada!")
            .add_emoji_prefix("🧭")
            .add_embed(embed)
            .remove_all_components()
    }

    fn joined_last_outcome(&self) -> Option<String> {
        if self.last_outcome_lines.is_empty() {
            None
        } else {
            Some(self.last_outcome_lines.join("\n"))
        }
    }

    async fn fetch_summary_meta(&self) -> (String, WorldRegion, u32, u32) {
        if let Ok(Some(ch)) = self
            .ctx
            .db()
            .characters()
            .get_by_user(&self.user.id.to_string())
            .await
        {
            (ch.name, ch.region, ch.action_points, ch.max_action_points)
        } else {
            (self.user.name.clone(), WorldRegion::Greenagis, 0, 10)
        }
    }

    async fn ensure_character_alive(&self, character: &mut CharacterModel) -> anyhow::Result<bool> {
        if !character.alive {
            let cause = character
                .death_info
                .as_ref()
                .map(|d| match &d.cause {
                    DeathCause::Vitality => "Sem vitalidade".to_string(),
                    DeathCause::KilledBy(k) => format!("Morto(a) por {k}"),
                    DeathCause::Age => "Idade".to_string(),
                })
                .unwrap_or_else(|| "Morto(a) em exploração".to_string());
            let _ = self
                .ctx
                .db()
                .accounts()
                .record_death_for_character(character, cause)
                .await;
            return Ok(false);
        }

        if let Some(death_info) = character.check_for_death() {
            self.ctx.db().characters().save(character.clone()).await?;
            let cause = match death_info.cause {
                DeathCause::Vitality => "Sem vitalidade".to_string(),
                DeathCause::KilledBy(killer_name) => format!("Morto(a) por {killer_name}"),
                DeathCause::Age => "Idade".to_string(),
            };
            let _ = self
                .ctx
                .db()
                .accounts()
                .record_death_for_character(character, cause)
                .await;
            return Ok(false);
        }

        Ok(true)
    }

    async fn record_session_log(
        &self,
        region: WorldRegion,
        reason: ExplorationEndReason,
    ) -> anyhow::Result<()> {
        let Some(entry) = self.summary.format_event_log_entry(region, reason) else {
            return Ok(());
        };

        let mut account = self
            .ctx
            .db()
            .accounts()
            .get_or_create_by_user(&self.user.id.to_string())
            .await?;
        account.state.event_log.push(EventLogKind::System, entry);
        self.ctx.db().accounts().save(account).await?;
        Ok(())
    }

    pub async fn execute(&mut self) -> anyhow::Result<()> {
        while let Some(event) = self.event_queue.pop_front() {
            self.ticks += 1;
            self.execute_single_event(event).await?;
            tokio::time::sleep(Duration::from_secs(1)).await;
        }

        Ok(())
    }

    pub async fn execute_action(&mut self, action: ControllerAction) -> anyhow::Result<()> {
        match action {
            ControllerAction::PickAEvent => {
                let Some(character) = self
                    .ctx
                    .db()
                    .characters()
                    .get_by_user(&self.user.id.to_string())
                    .await?
                else {
                    return Ok(());
                };

                self.skipped_via_pick_event = true;

                let Some(event) = self.pick_event(character) else {
                    return Ok(());
                };

                self.event_queue.push_back(event);
            }
        }

        Ok(())
    }

    pub fn pick_event(&self, mut character: CharacterModel) -> Option<Event> {
        ensure_legacy_tags_migrated(&mut character, DatabaseDateTime::now().0);
        let mut rng = StdRng::from_entropy();
        let mut events = vec![];
        for event in ALL_EVENTS.iter() {
            let event = event(EventBuildState::new(character.clone()));

            if !event.spawn.base_probability.generate_random_bool() {
                continue;
            }

            if event
                .spawn
                .conditions
                .iter()
                .any(|c| !self.compute_condition(&character, c))
            {
                continue;
            }

            events.push(event.clone());
        }

        events.shuffle(&mut rng);

        let events: Vec<(Event, i32)> = events
            .into_iter()
            .filter_map(|e| {
                Some((
                    e.clone(),
                    e.spawn
                        .weighted_regions
                        .iter()
                        .find(|r| r.0 == character.region)?
                        .1,
                ))
            })
            .collect();

        if events.is_empty() {
            return None;
        }

        let events = events.choose_weighted(&mut rng, |(_, prob)| *prob).unwrap();

        Some(events.0.clone())
    }

    fn compute_condition(&self, character: &CharacterModel, condition: &Condition) -> bool {
        let pl_range = (character.pl as f64 * 0.9)..(character.pl as f64 * 1.1);

        match condition {
            Condition::None => true,
            Condition::Not(condition) => !self.compute_condition(character, condition),
            Condition::Or(a, b) => {
                self.compute_condition(character, a) || self.compute_condition(character, b)
            }
            Condition::HasOrbs(orbs) => character.orbs >= *orbs,
            Condition::HasItem(item, amount) => character.has_item(item, *amount),
            Condition::HasTag(tag) => character.has_tag(tag),
            Condition::HasPersonality(personality) => character.personalities.contains(personality),
            Condition::HasEther(ether) => character.stats.ether.value >= *ether,
            Condition::HasKarma(karma) => character.karma >= *karma,
            Condition::DefeatedBoss(boss_kind) => character.defeated_bosses.contains(boss_kind),
            Condition::QuestActive(quest_id) => character.quests.is_active(quest_id),
            Condition::QuestCompleted(quest_id) => character.quests.is_completed(quest_id),
            Condition::QuestFailed(quest_id) => character.quests.is_failed(quest_id),
            Condition::QuestStage(quest_id, stage_idx) => {
                character.quests.stage_index(quest_id) == Some(*stage_idx)
            }
            Condition::QuestFlag(quest_id, flag) => character.quests.has_flag(quest_id, flag),
            Condition::SimilarPowerTo(enemy) => pl_range.contains(&(enemy.power_level() as f64)),
            Condition::StrongerThan(enemy) => character.pl > enemy.power_level(),
            Condition::WeakerThan(enemy) => character.pl < enemy.power_level(),
            Condition::IsFlagSet(flag) => self.flags.contains(*flag),
            Condition::Probability(probability) => probability.generate_random_bool(),
        }
    }

    async fn execute_single_event(&mut self, event: Event) -> anyhow::Result<()> {
        let Some(mut character) = self
            .ctx
            .db()
            .characters()
            .get_by_user(&self.user.id.to_string())
            .await?
        else {
            return Ok(());
        };

        ensure_legacy_tags_migrated(&mut character, DatabaseDateTime::now().0);

        let message = match event.message {
            EventMessage::Single(message) => message.to_string(),
            EventMessage::SingleString(message) => message,
            EventMessage::Multiple(messages) => messages
                .choose(&mut StdRng::from_entropy())
                .copied()
                .unwrap_or("TEXTO INVÁLIDO")
                .to_string(),
            EventMessage::MultipleString(messages) => messages
                .choose(&mut StdRng::from_entropy())
                .cloned()
                .unwrap_or(String::from("TEXTO INVÁLIDO")),
            EventMessage::Conditional(messages) => messages
                .iter()
                .filter(|m| self.compute_condition(&character, &m.0))
                .map(|m| m.1.clone())
                .collect::<Vec<_>>()
                .first()
                .cloned()
                .unwrap_or("TEXTO INVÁLIDO OU NENHUMA CONDIÇÃO TEXTUAL CUMPRIDA.".to_string()),
        };

        let message = message.replace("[REGION]", &format!("{}", character.region));
        let message = message.replace("[NAME]", &character.name);

        let response = Response::new_user_reply(&self.user, message).add_emoji_prefix(event.emoji);

        if event.actions.is_empty() {
            self.ctx.send(response).await?;
            return Ok(());
        }

        let Some(mut character) = self
            .ctx
            .db()
            .characters()
            .get_by_user(&self.user.id.to_string())
            .await?
        else {
            return Ok(());
        };

        ensure_legacy_tags_migrated(&mut character, DatabaseDateTime::now().0);

        let mut buttons = vec![];
        for action in event.actions.iter() {
            if !action.probability.generate_random_bool() {
                continue;
            }

            let mut button = ButtonBuilder::new()
                .set_custom_id(&action.name)
                .set_label(&action.name);

            if action
                .conditions
                .iter()
                .any(|c| !self.compute_condition(&character, c))
            {
                button = button.set_disabled(true);
            }

            if let Some(emoji) = action.emoji {
                button = button.set_emoji(emoji);
            }

            buttons.push(button);
        }

        let message = self
            .ctx
            .send(response.set_components(make_multiple_rows(buttons.clone())))
            .await?;

        let user_id = self.user.id;
        let Ok(Some(interaction)) = self
            .ctx
            .watcher
            .await_single_component(
                message.id,
                move |interaction| interaction.author_id() == Some(user_id),
                WatcherOptions {
                    timeout: Duration::from_secs(120),
                },
            )
            .await
        else {
            return Ok(());
        };

        let data = interaction.parse_message_component_data()?;
        self.last_interaction = Some(interaction.clone());

        let mut ctx = CommandContext::from_with_interaction(&self.ctx, Box::new(interaction));
        let buttons = buttons
            .into_iter()
            .map(|b| {
                let custom_id = b.data.custom_id.clone().unwrap_or_default();
                b.set_disabled(true)
                    .set_style(if custom_id == data.custom_id {
                        ButtonStyle::Success
                    } else {
                        ButtonStyle::Secondary
                    })
            })
            .collect::<Vec<_>>();

        ctx.update_message(Response::default().set_components(make_multiple_rows(buttons)))
            .await?;

        let action = event
            .actions
            .iter()
            .find(|a| a.name == data.custom_id)
            .expect("Action not found");

        self.execute_one_of_multiple_consequences(&character, action.consequences.clone())
            .await?;

        for extra in action.extra_consequences.clone() {
            if extra.probability.generate_random_bool() {
                self.execute_single_consequence(extra).await?;
            }
        }

        Ok(())
    }

    async fn execute_one_of_multiple_consequences(
        &mut self,
        character: &CharacterModel,
        consequences: Vec<Consequence>,
    ) -> anyhow::Result<()> {
        let valid_consequences = consequences
            .iter()
            .filter(|c| {
                c.conditions
                    .iter()
                    .all(|c| self.compute_condition(character, c))
            })
            .cloned()
            .collect::<Vec<_>>();

        if valid_consequences.is_empty() {
            return Ok(());
        }

        let consequence = valid_consequences
            .choose_weighted(&mut StdRng::from_entropy(), |c| c.probability.value())
            .ok();

        let consequence = match consequence {
            Some(consequence) => consequence,
            None => valid_consequences
                .iter()
                .fold(&valid_consequences[0], |acc, c| {
                    if c.probability.value() > acc.probability.value() {
                        c
                    } else {
                        acc
                    }
                }),
        };

        self.execute_single_consequence(consequence.clone()).await?;

        for extra in consequence.extra_consequences.clone() {
            if extra.probability.generate_random_bool() {
                self.execute_single_consequence(extra).await?;
            }
        }

        Ok(())
    }

    #[async_recursion::async_recursion]
    async fn execute_single_consequence(
        &mut self,
        mut consequence: Consequence,
    ) -> anyhow::Result<()> {
        let Some(mut character) = self
            .ctx
            .db()
            .characters()
            .get_by_user(&self.user.id.to_string())
            .await?
        else {
            return Ok(());
        };

        ensure_legacy_tags_migrated(&mut character, DatabaseDateTime::now().0);

        if consequence.kind == ConsequenceKind::FindARegionEnemy {
            consequence.kind =
                ConsequenceKind::MultiplePossibleEncounters(get_enemies_by_regions(&[
                    character.region
                ]));
        }

        match consequence.kind {
            ConsequenceKind::FindARegionEnemy => unreachable!(),
            ConsequenceKind::Message { message, emoji } => {
                if self.session_mode {
                    let formatted = match emoji {
                        Some(emoji) => format!("{emoji} {message}"),
                        None => message,
                    };
                    self.last_outcome_lines.push(formatted.clone());
                    self.summary.record_timeline(formatted);
                } else {
                    let mut response = Response::new_user_reply(&self.user, message);
                    if let Some(emoji) = emoji {
                        response = response.add_emoji_prefix(emoji);
                    }

                    self.ctx.send(response).await?;
                }
            }
            ConsequenceKind::ConditionalConsequence {
                condition,
                consequence,
                else_consequence,
            } => {
                if self.compute_condition(&character, &condition) {
                    let consequence = Consequence {
                        kind: *(consequence.clone()),
                        ..Default::default()
                    };

                    self.execute_single_consequence(consequence).await?;
                } else if let Some(else_consequence) = else_consequence {
                    let consequence = Consequence {
                        kind: *(else_consequence.clone()),
                        ..Default::default()
                    };

                    self.execute_single_consequence(consequence).await?;
                }
            }
            ConsequenceKind::Event(event) => {
                self.event_queue
                    .push_front(event(EventBuildState::new(character)));
            }
            ConsequenceKind::Action(action) => {
                self.execute_action(action).await?;
            }
            ConsequenceKind::Battle(battle) => {
                let main_enemy = battle.enemies.first().unwrap().clone();

                let player_pl = character.pl;

                let mut rng = StdRng::from_entropy();
                let enemies = battle.enemies;
                let enemies_fighter_data = enemies
                    .iter()
                    .map(|e| {
                        FighterData::new_from_enemy(
                            1,
                            e.drop.to_reward(
                                &mut rng,
                                player_pl,
                                e.power_level(),
                                e.boss.is_some(),
                            ),
                            e.clone(),
                        )
                    })
                    .collect::<Vec<_>>();

                let allies_fighter_data = battle
                    .allies
                    .iter()
                    .map(|e| {
                        FighterData::new_from_enemy(
                            0,
                            e.drop.to_reward(
                                &mut rng,
                                player_pl,
                                e.power_level(),
                                e.boss.is_some(),
                            ),
                            e.clone(),
                        )
                    })
                    .collect::<Vec<_>>();

                let frozen_panel = if self.session_mode {
                    self.freeze_panel_for_subflow().await?
                } else {
                    None
                };

                let result = if battle.prompt {
                    encounter::prompt_encounter(
                        &mut self.ctx,
                        self.user.clone(),
                        enemies_fighter_data,
                        allies_fighter_data,
                    )
                    .await?
                } else {
                    Some(
                        encounter::run_encounter_battle_on_message(
                            &mut self.ctx,
                            frozen_panel,
                            self.user.clone(),
                            &character,
                            enemies_fighter_data,
                            allies_fighter_data,
                        )
                        .await?,
                    )
                };

                let Some(result) = result else {
                    if self.session_mode {
                        self.summary.battles_declined += 1;
                        self.last_outcome_lines.push(format!(
                            "🏃 Você evitou a batalha contra **{}**.",
                            main_enemy.name
                        ));
                        self.summary.record_timeline(format!(
                            "🏃 Evitou combate contra {}",
                            main_enemy.name
                        ));
                    }
                    return Ok(());
                };

                let all_fighters = result
                    .winners
                    .iter()
                    .chain(result.losers.iter())
                    .cloned()
                    .collect::<Vec<_>>();
                let user_fighter_index = all_fighters
                    .iter()
                    .find(|f| f.user.as_ref().map(|u| u.id) == Some(self.user.id))
                    .unwrap()
                    .index;

                let won = result.winners.iter().any(|w| w.index == user_fighter_index);
                let is_alive = all_fighters
                    .iter()
                    .find(|f| f.index == user_fighter_index)
                    .unwrap()
                    .killed_by
                    .is_none();

                let killed = result
                    .losers
                    .iter()
                    .any(|w| w.name == main_enemy.name && w.killed_by == Some(user_fighter_index));

                if self.session_mode {
                    if won {
                        self.summary.battles_won += 1;
                        self.summary.record_battle_reward(&result.reward);
                        let reward_note = format_battle_reward_inline(&result.reward);
                        self.last_outcome_lines.push(format!(
                            "⚔️ Você venceu **{}**!{reward_note}",
                            main_enemy.name
                        ));
                        self.summary
                            .record_timeline(format!("⚔️ Venceu {}", main_enemy.name));
                    } else {
                        self.summary.battles_lost += 1;
                        let msg = if is_alive {
                            format!("💥 Você foi derrotado por **{}**.", main_enemy.name)
                        } else {
                            format!("💀 Você morreu lutando contra **{}**.", main_enemy.name)
                        };
                        self.last_outcome_lines.push(msg.clone());
                        self.summary.record_timeline(msg);
                    }
                }

                if !won {
                    if !is_alive {
                        if let Some(on_lose_kill_event) = battle.on_lose_die_event {
                            self.event_queue
                                .push_front(on_lose_kill_event(EventBuildState::new(character)));
                        }
                    } else if let Some(on_lose_knockout_event) = battle.on_lose_knockout_event {
                        self.event_queue
                            .push_front(on_lose_knockout_event(EventBuildState::new(character)));
                    }
                } else if killed {
                    if let Some(on_win_kill_event) = battle.on_win_kill_event {
                        self.event_queue
                            .push_front(on_win_kill_event(EventBuildState::new(character)));
                    }
                } else if let Some(on_win_knockout_event) = battle.on_win_knockout_event {
                    self.event_queue
                        .push_front(on_win_knockout_event(EventBuildState::new(character)));
                }
            }
            ConsequenceKind::Encounter(enemy) => {
                self.execute_single_encounter(enemy, false).await?
            }
            ConsequenceKind::InstantBattle(enemy) => {
                self.execute_single_encounter(enemy, true).await?
            }
            ConsequenceKind::MultiplePossibleEncounters(encounters) => {
                let enemies = encounters
                    .iter()
                    .filter_map(|e| {
                        if !e.base_probability.generate_random_bool() {
                            return None;
                        }

                        let regions = e.regions.iter().find(|r| r.0 == character.region)?;

                        Some((e.clone(), *regions))
                    })
                    .collect::<Vec<_>>();

                let Ok((enemy, ..)) =
                    enemies.choose_weighted(&mut StdRng::from_entropy(), |(_, (_, prob))| *prob)
                else {
                    if self.session_mode {
                        let msg =
                            "😕 Você não encontrou nenhum inimigo! Aproveite a paz.".to_string();
                        self.last_outcome_lines.push(msg.clone());
                        self.summary.record_timeline(msg);
                    } else {
                        self.ctx
                            .send(
                                Response::new_user_reply(
                                    &self.user,
                                    "você não encontrou nenhum inimigo! Aproveite a paz.",
                                )
                                .add_emoji_prefix(emojis::ERROR)
                                .set_ephemeral(),
                            )
                            .await?;
                    }
                    return Ok(());
                };

                self.execute_single_encounter(enemy.clone(), false).await?;
            }
            ConsequenceKind::Rewards {
                message,
                iterations,
                items,
                orbs,
                xp,
            } => {
                let rng = &mut StdRng::from_entropy();

                let mut rewarded_items = HashMap::new();
                for _ in 0..iterations {
                    let items = items
                        .iter()
                        .filter(|(p, ..)| p.generate_random_bool())
                        .collect::<Vec<_>>();
                    let Some((_, item, item_amount)) = items.choose(rng).cloned() else {
                        continue;
                    };

                    let item_amount = rng.gen_range(item_amount.0..=item_amount.1);
                    if item_amount == 0 {
                        continue;
                    }

                    let amount = rewarded_items.entry(item).or_insert(0);
                    *amount += item_amount;
                }

                let orbs = rng.gen_range(orbs.0..=orbs.1);

                let is_xp_zero = xp.is_empty();
                let strength_xp = rng.gen_range(xp.strength.0..=xp.strength.1);
                let health_xp = rng.gen_range(xp.health.0..=xp.health.1);
                let intelligence_xp = rng.gen_range(xp.intelligence.0..=xp.intelligence.1);
                let knowledge_xp = rng.gen_range(xp.knowledge.0..=xp.knowledge.1);

                let items = rewarded_items.into_iter().collect::<Vec<_>>();

                let mut embed = EmbedBuilder::new_common()
                    .set_color(Color::LIGHT_CYAN)
                    .set_author(EmbedAuthor {
                        name: "💰 Recompensas".into(),
                        icon_url: Some(self.user.avatar_url()),
                    });

                if orbs > 0 {
                    embed = embed.add_field_with_emoji(
                        emojis::ORB,
                        EmbedField {
                            name: "Orbs".into(),
                            value: format!("{} ◎", orbs),
                            inline: true,
                        },
                    );
                }

                if !is_xp_zero {
                    let mut xp_texts = vec![];
                    if strength_xp > 0 {
                        xp_texts.push(format!("**Força**: {} XP", strength_xp));
                    }
                    if health_xp > 0 {
                        xp_texts.push(format!("**Vida**: {} XP", health_xp));
                    }
                    if intelligence_xp > 0 {
                        xp_texts.push(format!("**Inteligência**: {} XP", intelligence_xp));
                    }
                    if knowledge_xp > 0 {
                        xp_texts.push(format!("**Conhecimento**: {} XP", knowledge_xp));
                    }

                    embed = embed.add_field_with_emoji(
                        emojis::XP,
                        EmbedField {
                            name: "XP".into(),
                            value: xp_texts.join("\n"),
                            inline: true,
                        },
                    );
                }

                if !items.is_empty() {
                    embed = embed.add_field_with_emoji(
                        items[0].0.emoji,
                        EmbedField {
                            name: "Itens".into(),
                            value: items
                                .iter()
                                .map(|(item, amount)| {
                                    format!("{} {amount}x {}", item.emoji, item.display_name)
                                })
                                .collect::<Vec<_>>()
                                .join("\n"),
                            inline: false,
                        },
                    );
                }

                character.add_orbs(orbs);
                character.strength_xp += strength_xp as u32;
                character.health_xp += health_xp as u32;
                character.intelligence_xp += intelligence_xp as u32;
                character.knowledge_xp += knowledge_xp as u32;

                self.summary.orbs_gained += orbs;
                self.summary.strength_xp += strength_xp as u32;
                self.summary.health_xp += health_xp as u32;
                self.summary.intelligence_xp += intelligence_xp as u32;
                self.summary.knowledge_xp += knowledge_xp as u32;

                for (item, amount) in &items {
                    character.add_item(**item, *amount as usize, None);
                    self.summary.record_item_gained(item, *amount as usize);
                }

                self.ctx.db().characters().save(character).await?;

                if self.session_mode {
                    let mut reward_parts = Vec::new();
                    if orbs > 0 {
                        reward_parts.push(format!("+{orbs} ◎"));
                    }
                    let total_xp = strength_xp + health_xp + intelligence_xp + knowledge_xp;
                    if total_xp > 0 {
                        reward_parts.push(format!("+{total_xp} XP"));
                    }
                    if !items.is_empty() {
                        let items_txt = items
                            .iter()
                            .map(|(item, amount)| {
                                format!("{} {amount}x {}", item.emoji, item.display_name)
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        reward_parts.push(items_txt);
                    }

                    let line = if reward_parts.is_empty() {
                        format!("💰 {message}")
                    } else {
                        format!("💰 {message} ({})", reward_parts.join(" · "))
                    };
                    self.last_outcome_lines.push(line.clone());
                    self.summary.record_timeline(line);
                } else {
                    self.ctx
                        .send(Response::new_user_reply(&self.user, message).add_embed(embed))
                        .await?;
                }
            }
            ConsequenceKind::Prejudice {
                message,
                items_amount,
                max_item_valuability,
                fixed_orbs,
                orbs_percentage,
                specific_items,
                damage_percentage,
                damage_limit,
            } => {
                let rng = &mut StdRng::from_entropy();
                let steal_amount = rng.gen_range(items_amount.0..=items_amount.1);

                let mut stealed_items: HashMap<Item, usize> = HashMap::new();
                let mut total_valiability = 0;
                let mut stealed_amount = 0;

                for (item, amount) in specific_items {
                    stealed_items.insert(item, amount);
                    total_valiability += item.purchase_properties.base_price * amount as i64;
                    stealed_amount += amount;
                }

                let health = character.stats.resistance.max + character.stats.vitality.max;
                let damage = (health as f64 * damage_percentage) as i32;
                let damage = damage.min(damage_limit);

                const MAX_ITEM_ITERATIONS: usize = 30;
                for _ in 0..MAX_ITEM_ITERATIONS {
                    let mut last_valuable_steal = false;
                    if stealed_amount >= steal_amount {
                        break;
                    }

                    if character.inventory.is_empty()
                        || stealed_items.len() >= character.inventory.len()
                    {
                        break;
                    }

                    let Some(inventory_item) = character.inventory.choose(rng) else {
                        break;
                    };

                    let item = get_item(&inventory_item.identifier).unwrap();
                    if item.tags.contains(&ItemTag::Specific)
                        && item.tags.contains(&ItemTag::Special)
                    {
                        continue;
                    }

                    let amount = rng.gen_range(items_amount.0..=items_amount.1);
                    let amount = amount.clamp(1, inventory_item.quantity);

                    let valuability = item.purchase_properties.base_price * amount as i64;
                    if valuability + total_valiability > max_item_valuability as i64 {
                        if rng.gen_bool(0.2) {
                            last_valuable_steal = true;
                        } else {
                            continue;
                        }
                    }

                    if amount > inventory_item.quantity {
                        continue;
                    }

                    total_valiability += valuability;

                    let entry_amount = stealed_items.entry(item).or_insert(0);
                    stealed_amount += amount;
                    *entry_amount += amount;

                    if !item.stackable {
                        *entry_amount = 1;
                    }

                    if last_valuable_steal {
                        break;
                    }
                }

                let stealed_items = stealed_items.into_iter().collect::<Vec<_>>();
                let mut stealed_orbs = rng.gen_range(fixed_orbs.0..=fixed_orbs.1);
                stealed_orbs += (character.orbs as f64 * orbs_percentage) as i64;

                let actual_lost_orbs = stealed_orbs.clamp(0, character.orbs);
                character.remove_orbs(actual_lost_orbs);
                character.take_damage(damage);
                let mut actually_lost_items = Vec::new();
                for (item, amount) in &stealed_items {
                    let owned = character
                        .get_inventory_item(item)
                        .map(|i| i.quantity)
                        .unwrap_or(0);
                    let lost_qty = (*amount).min(owned);
                    if lost_qty > 0 {
                        actually_lost_items.push((*item, lost_qty));
                        self.summary.record_item_lost(item, lost_qty);
                    }
                    character.remove_item(*item, *amount);
                }

                self.summary.orbs_lost += actual_lost_orbs;
                self.summary.damage_taken += damage;

                if let Some(death_info) = character.check_for_death() {
                    self.ctx.db().characters().save(character.clone()).await?;
                    let cause = match death_info.cause {
                        DeathCause::Vitality => "Sem vitalidade".to_string(),
                        DeathCause::KilledBy(killer_name) => format!("Morto(a) por {killer_name}"),
                        DeathCause::Age => "Idade".to_string(),
                    };
                    let _ = self
                        .ctx
                        .db()
                        .accounts()
                        .record_death_for_character(&character, cause)
                        .await;
                } else {
                    self.ctx.db().characters().save(character).await?;
                }

                if self.session_mode {
                    let mut loss_parts = Vec::new();
                    if actual_lost_orbs > 0 {
                        loss_parts.push(format!("-{actual_lost_orbs} ◎"));
                    }
                    if damage > 0 {
                        loss_parts.push(format!("-{damage} vida"));
                    }
                    if !actually_lost_items.is_empty() {
                        let items_txt = actually_lost_items
                            .iter()
                            .map(|(item, amount)| {
                                format!("{} {amount}x {}", item.emoji, item.display_name)
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        loss_parts.push(items_txt);
                    }
                    let line = if loss_parts.is_empty() {
                        format!("☹️ {message}")
                    } else {
                        format!("☹️ {message} ({})", loss_parts.join(" · "))
                    };
                    self.last_outcome_lines.push(line.clone());
                    self.summary.record_timeline(line);
                } else {
                    let mut embed = EmbedBuilder::new_common()
                        .set_color(Color::LIGHT_RED)
                        .set_author(EmbedAuthor {
                            name: "☹️ Prejuízo".into(),
                            icon_url: Some(self.user.avatar_url()),
                        });

                    if stealed_orbs > 0 {
                        embed = embed.add_field_with_emoji(
                            emojis::ORB,
                            EmbedField {
                                name: "Orbs Perdidos".into(),
                                value: format!("{} ◎", stealed_orbs),
                                inline: true,
                            },
                        );
                    }

                    if damage > 0 {
                        embed = embed.add_field_with_emoji(
                            emojis::HEALTH,
                            EmbedField {
                                name: "Dano".into(),
                                value: format!("**{} dano**", damage),
                                inline: true,
                            },
                        );
                    }

                    if !stealed_items.is_empty() {
                        embed = embed.add_field_with_emoji(
                            stealed_items[0].0.emoji,
                            EmbedField {
                                name: "Itens Perdidos".into(),
                                value: stealed_items
                                    .iter()
                                    .map(|(item, amount)| {
                                        format!("{} {amount}x {}", item.emoji, item.display_name)
                                    })
                                    .collect::<Vec<_>>()
                                    .join("\n"),
                                inline: false,
                            },
                        );
                    }

                    self.ctx
                        .send(Response::new_user_reply(&self.user, message).add_embed(embed))
                        .await?;
                }
            }
            ConsequenceKind::Shop { name, items } => {
                if self.session_mode {
                    let _ = self.freeze_panel_for_subflow().await?;
                }
                let shop = Shop::new(name.clone(), None, items);
                shop.prompt(self.user.clone(), &mut self.ctx).await?;
                if self.session_mode {
                    self.last_outcome_lines
                        .push(format!("🛒 Você visitou a loja **{name}**."));
                    self.summary
                        .record_timeline(format!("🛒 Visitou a loja {name}"));
                }
            }
            ConsequenceKind::RemoveItemDurability(item, amount) => {
                let Some(inventory_item) = character.get_inventory_item_mut(&item) else {
                    return Ok(());
                };

                let mut broke = false;
                for value in inventory_item.values.values.iter_mut() {
                    if let ItemValue::Durability(durability) = value {
                        *durability = durability.saturating_sub(amount);
                        if *durability == 0 {
                            broke = true;
                            break;
                        }
                    }
                }

                if broke {
                    character.remove_item(item, amount as usize);
                    self.summary.record_item_lost(&item, 1);
                    if self.session_mode {
                        let line =
                            format!("{} Seu item **{}** quebrou!", item.emoji, item.display_name);
                        self.last_outcome_lines.push(line.clone());
                        self.summary.record_timeline(line);
                    } else {
                        self.ctx
                            .send_in_channel(
                                Response::new_user_reply(
                                    &self.user,
                                    format!("seu item **{}** quebrou!", item.display_name),
                                )
                                .add_emoji_prefix(item.emoji),
                            )
                            .await?;
                    }
                }

                self.ctx.db().characters().save(character).await?;
            }
            ConsequenceKind::RemoveItem(item, amount) => {
                let owned = character
                    .get_inventory_item(&item)
                    .map(|i| i.quantity)
                    .unwrap_or(0);
                let lost_qty = amount.min(owned);
                character.remove_item(item, amount);
                self.summary.record_item_lost(&item, lost_qty);
                self.ctx.db().characters().save(character).await?;
            }
            ConsequenceKind::AddActionPoint(amount) => {
                let before = character.action_points;
                character.action_points =
                    (character.action_points + amount).min(character.max_action_points);
                let gained = character.action_points.saturating_sub(before);
                self.summary.ap_gained += gained;
                self.ctx.db().characters().save(character).await?;
                if self.session_mode && gained > 0 {
                    let line = format!("⚡ Você recuperou **+{gained} AP**!");
                    self.last_outcome_lines.push(line.clone());
                    self.summary.record_timeline(line);
                }
            }
            ConsequenceKind::AddEther(ether) => {
                character.stats.ether.value =
                    (character.stats.ether.value + ether).min(character.stats.ether.max);
                self.ctx.db().characters().save(character).await?;
            }
            ConsequenceKind::RemoveEther(ether) => {
                character.stats.ether.value = character.stats.ether.value.saturating_sub(ether);
                self.ctx.db().characters().save(character).await?;
            }
            ConsequenceKind::AddTag(tag) => {
                character.insert_tag(tag);
                self.ctx.db().characters().save(character).await?;
            }
            ConsequenceKind::RemoveTag(tag) => {
                character.remove_tag(&tag);
                self.ctx.db().characters().save(character).await?;
            }
            ConsequenceKind::StartQuest(quest_id) => {
                let mut account = self
                    .ctx
                    .db()
                    .accounts()
                    .get_or_create_by_user(&self.user.id.to_string())
                    .await?;
                if let Ok(update) = start_character_quest(
                    &mut character,
                    &mut account.state,
                    quest_id,
                    DatabaseDateTime::now().0,
                    true,
                ) {
                    self.ctx.db().accounts().save(account).await?;
                    self.ctx.db().characters().save(character).await?;
                    let msg = if let Some(ref rep) = update.completed {
                        self.format_quest_completion_message(rep)
                    } else {
                        format!(
                            "📜 **Quest Iniciada:** {} **{}**! Acompanhe com `/quests`.",
                            update.quest_emoji, update.quest_title
                        )
                    };
                    if self.session_mode {
                        self.summary.quest_notes.push(msg.clone());
                        self.last_outcome_lines.push(msg.clone());
                        self.summary.record_timeline(msg);
                    } else {
                        self.ctx
                            .send(Response::new_user_reply(&self.user, msg))
                            .await?;
                    }
                }
            }
            ConsequenceKind::SetQuestFlag(quest_id, flag) => {
                let mut account = self
                    .ctx
                    .db()
                    .accounts()
                    .get_or_create_by_user(&self.user.id.to_string())
                    .await?;
                let updates = on_character_quest_event_flag(
                    &mut character,
                    &mut account.state,
                    quest_id,
                    flag,
                    DatabaseDateTime::now().0,
                );
                self.ctx.db().accounts().save(account).await?;
                self.ctx.db().characters().save(character).await?;
                for update in updates {
                    self.send_quest_progress_notice(&update).await?;
                }
            }
            ConsequenceKind::RemoveQuestFlag(quest_id, flag) => {
                remove_character_quest_flag(&mut character, quest_id, flag);
                self.ctx.db().characters().save(character).await?;
            }
            ConsequenceKind::CompleteQuest(quest_id) => {
                let mut account = self
                    .ctx
                    .db()
                    .accounts()
                    .get_or_create_by_user(&self.user.id.to_string())
                    .await?;
                if let Some(rep) = complete_character_quest_directly(
                    &mut character,
                    &mut account.state,
                    quest_id,
                    DatabaseDateTime::now().0,
                ) {
                    self.ctx.db().accounts().save(account).await?;
                    self.ctx.db().characters().save(character).await?;
                    let msg = self.format_quest_completion_message(&rep);
                    if self.session_mode {
                        self.summary.quest_notes.push(msg.clone());
                        self.last_outcome_lines.push(msg.clone());
                        self.summary.record_timeline(msg);
                    } else {
                        self.ctx
                            .send(Response::new_user_reply(&self.user, msg))
                            .await?;
                    }
                }
            }
            ConsequenceKind::FailQuest(quest_id, reason_note) => {
                let mut account = self
                    .ctx
                    .db()
                    .accounts()
                    .get_or_create_by_user(&self.user.id.to_string())
                    .await?;
                fail_character_quest(&mut character, &mut account.state, quest_id, &reason_note);
                self.ctx.db().accounts().save(account).await?;
                self.ctx.db().characters().save(character).await?;
            }
            ConsequenceKind::AddKarma(amount) => {
                character.add_karma(amount);
                self.ctx.db().characters().save(character).await?;
            }
            ConsequenceKind::RemoveKarma(amount) => {
                character.remove_karma(amount);
                self.ctx.db().characters().save(character).await?;
            }
        }

        Ok(())
    }

    fn format_quest_completion_message(&self, rep: &QuestCompletionReport) -> String {
        let lp_note = if rep.lineage_points_awarded > 0 {
            format!(" · +{} pts linhagem", rep.lineage_points_awarded)
        } else {
            String::new()
        };
        let items_note = if rep.items_awarded.is_empty() {
            String::new()
        } else {
            let formatted = rep
                .items_awarded
                .iter()
                .filter_map(|(id, qty)| {
                    get_item(id).map(|it| format!("{} {}x {}", it.emoji, qty, it.display_name))
                })
                .collect::<Vec<_>>()
                .join(", ");
            if formatted.is_empty() {
                String::new()
            } else {
                format!("\n🎁 **Itens:** {formatted}")
            }
        };
        format!(
            "🎉 **Quest Concluída:** {} **{}**! (+{} ◎ · +{} XP{lp_note}){items_note}",
            rep.quest_emoji, rep.quest_title, rep.orbs_awarded, rep.xp_awarded
        )
    }

    async fn send_quest_progress_notice(
        &mut self,
        update: &QuestProgressUpdate,
    ) -> anyhow::Result<()> {
        if let Some(ref rep) = update.completed {
            let msg = self.format_quest_completion_message(rep);
            if self.session_mode {
                self.summary.quest_notes.push(msg.clone());
                self.last_outcome_lines.push(msg.clone());
                self.summary.record_timeline(msg);
            } else {
                self.ctx
                    .send(Response::new_user_reply(&self.user, msg))
                    .await?;
            }
        } else if update.stage_advanced {
            let msg = format!(
                "📜 **Quest Atualizada:** {} **{}** avançou para a etapa `{}`! (`/quests`)",
                update.quest_emoji,
                update.quest_title,
                update.new_stage_index + 1
            );
            if self.session_mode {
                self.summary.quest_notes.push(msg.clone());
                self.last_outcome_lines.push(msg.clone());
                self.summary.record_timeline(msg);
            } else {
                self.ctx
                    .send(Response::new_user_reply(&self.user, msg))
                    .await?;
            }
        }
        Ok(())
    }

    async fn execute_single_encounter(
        &mut self,
        enemy: Enemy,
        instant: bool,
    ) -> anyhow::Result<()> {
        let Some(character) = self
            .ctx
            .db()
            .characters()
            .get_by_user(&self.user.id.to_string())
            .await?
        else {
            return Ok(());
        };

        let frozen_panel = if self.session_mode {
            self.freeze_panel_for_subflow().await?
        } else {
            None
        };

        let enemy_name = enemy.name.to_string();
        let mut enemies = vec![enemy.clone()];

        let allies = enemy.allies.unwrap_or_default();
        for ally in allies
            .into_iter()
            .filter(|e| e.0.generate_random_bool())
            .map(|e| e.1)
        {
            enemies.push((*ally).clone());
        }

        let enemies = enemies
            .into_iter()
            .map(|e| {
                let reward = e.drop.to_reward(
                    &mut StdRng::from_entropy(),
                    character.pl,
                    e.power_level(),
                    e.boss.is_some(),
                );
                FighterData::new_from_enemy(1, reward, e)
            })
            .collect::<Vec<_>>();

        let result = if !instant {
            encounter::prompt_encounter(&mut self.ctx, self.user.clone(), enemies, vec![]).await?
        } else {
            Some(
                encounter::run_encounter_battle_on_message(
                    &mut self.ctx,
                    frozen_panel,
                    self.user.clone(),
                    &character,
                    enemies,
                    vec![],
                )
                .await?,
            )
        };

        if self.session_mode {
            match result {
                None => {
                    self.summary.battles_declined += 1;
                    self.last_outcome_lines
                        .push(format!("🏃 Você evitou a batalha contra **{enemy_name}**."));
                    self.summary
                        .record_timeline(format!("🏃 Evitou combate contra {enemy_name}"));
                }
                Some(result) => {
                    let won = result
                        .winners
                        .iter()
                        .any(|w| w.user.as_ref().map(|u| u.id) == Some(self.user.id));
                    if won {
                        self.summary.battles_won += 1;
                        self.summary.record_battle_reward(&result.reward);
                        let reward_note = format_battle_reward_inline(&result.reward);
                        self.last_outcome_lines
                            .push(format!("⚔️ Você venceu **{enemy_name}**!{reward_note}"));
                        self.summary
                            .record_timeline(format!("⚔️ Venceu {enemy_name}"));
                    } else {
                        self.summary.battles_lost += 1;
                        let alive = result
                            .losers
                            .iter()
                            .find(|f| f.user.as_ref().map(|u| u.id) == Some(self.user.id))
                            .is_some_and(|f| f.killed_by.is_none());
                        let msg = if alive {
                            format!("💥 Você foi derrotado por **{enemy_name}**.")
                        } else {
                            format!("💀 Você morreu lutando contra **{enemy_name}**.")
                        };
                        self.last_outcome_lines.push(msg.clone());
                        self.summary.record_timeline(msg);
                    }
                }
            }
        }

        Ok(())
    }
}

fn format_battle_reward_inline(reward: &Reward) -> String {
    let mut parts = Vec::new();
    if reward.orbs > 0 {
        parts.push(format!("+{} ◎", reward.orbs));
    }
    if reward.xp > 0 {
        parts.push(format!("+{} XP", reward.xp));
    }
    if !reward.items.is_empty() {
        let items_txt = reward
            .items
            .iter()
            .filter(|i| i.amount > 0)
            .map(|i| format!("{} {}x {}", i.item.emoji, i.amount, i.item.display_name))
            .collect::<Vec<_>>()
            .join(", ");
        if !items_txt.is_empty() {
            parts.push(items_txt);
        }
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!(" ({})", parts.join(" · "))
    }
}
