use std::{
    ops::{Add, Sub},
    time::Duration,
};

use anyhow::bail;
use etheris_common::{Color, Probability};
use etheris_core::{
    create_boss_relic, record_bestiary_victory, CombatStyle, EquippedGear, EquippedItem,
    EventLogKind,
};
use etheris_data::{items::get_item_by_weapon, BossKind, ItemValues};
use etheris_database::{
    bson::oid::ObjectId,
    character_model::{DeathCause, DeathInfo},
    combat_v2_service::record_character_slayer_kill,
    common::{DatabaseDateTime, InventoryItem},
    equipment_service::{boss_kind_to_key, effective_character_loadout},
    quest_service::{
        ensure_legacy_tags_migrated, on_character_boss_defeated, on_character_enemy_defeated,
    },
};
use etheris_discord::{
    twilight_model::{
        channel::{
            message::{component::ButtonStyle, ReactionType},
            *,
        },
        id::{marker::UserMarker, Id},
        user::User,
    },
    *,
};
use etheris_framework::{watcher::WatcherOptions, CommandContext, EmbedPagination, Response};
use etheris_util::math;
use rand::{seq::SliceRandom, Rng};

use crate::{common::*, get_input, *};

use self::{
    controller_helper::create_fighter_embed_fields,
    data::{weapons::execute_weapon_attack, Reward},
};

#[derive(Debug, Clone, Default)]
pub struct BattleResult {
    pub reward: Reward,
    pub winners: Vec<Fighter>,
    pub losers: Vec<Fighter>,
}

pub struct BattleController {
    pub battle: Battle,
    pub ctx: CommandContext,
    pub last_message: Option<Message>,
    pub last_interaction: Option<Interaction>,
    pub current_turn_history: TurnHistory,
    pub newly_defeated_bosses: Vec<(Id<UserMarker>, BossKind)>,

    panel_ctx: Option<CommandContext>,
    panel_is_initial_reply: bool,
    should_reinput: bool,
}

impl BattleController {
    pub fn new(battle: Battle, ctx: CommandContext) -> Self {
        Self {
            battle,
            ctx,
            last_message: None,
            last_interaction: None,
            current_turn_history: TurnHistory::default(),
            newly_defeated_bosses: Vec::new(),
            panel_ctx: None,
            panel_is_initial_reply: false,
            should_reinput: false,
        }
    }

    pub fn with_panel_message(mut self, message: Message, is_initial_reply: bool) -> Self {
        self.panel_ctx = Some(self.ctx.clone());
        self.panel_is_initial_reply = is_initial_reply;
        self.last_message = Some(message);
        self
    }

    pub fn set_panel_ctx(&mut self, ctx: CommandContext, is_initial_reply: bool) {
        self.panel_ctx = Some(ctx.clone());
        self.panel_is_initial_reply = is_initial_reply;
        if should_replace_author_ctx(self.ctx.author_id(), ctx.author_id()) {
            self.ctx = ctx;
        }
    }

    pub async fn upsert_battle_message(&mut self, response: Response) -> anyhow::Result<Message> {
        if let Some(message) = self.last_message.clone() {
            let edit_result = self
                .panel_ctx
                .as_ref()
                .unwrap_or(&self.ctx)
                .update_panel_message(&message, self.panel_is_initial_reply, response.clone())
                .await;

            match edit_result {
                Ok(()) => return Ok(message),
                Err(err) => {
                    tracing::warn!(
                        error = %err,
                        message_id = %message.id,
                        "Failed to update battle card in place, sending replacement message"
                    );
                }
            }
        }

        if let Some(mut send_ctx) = self.panel_ctx.take() {
            let is_initial_reply = !send_ctx.already_replied;
            let message = send_ctx.send(response).await?;
            self.last_message = Some(message.clone());
            self.set_panel_ctx(send_ctx, is_initial_reply);
            return Ok(message);
        }

        let is_initial_reply = !self.ctx.already_replied;
        let message = self.ctx.send(response).await?;
        self.last_message = Some(message.clone());
        self.panel_ctx = Some(self.ctx.clone());
        self.panel_is_initial_reply = is_initial_reply;
        Ok(message)
    }

    pub async fn prompt_battle_confirmation(
        &mut self,
        user: &User,
        title: impl Into<String>,
        description: impl Into<String>,
        color: Color,
    ) -> anyhow::Result<bool> {
        let user_id = user.id;
        let (response, buttons) =
            build_battle_confirmation_response(user, title, description, color);
        let message = self.upsert_battle_message(response.clone()).await?;

        let Ok(Some(component)) = self
            .ctx
            .watcher
            .await_single_component(
                message.id,
                move |interaction| interaction.author_id() == Some(user_id),
                WatcherOptions {
                    timeout: Duration::from_secs(30),
                },
            )
            .await
        else {
            return Ok(false);
        };

        self.last_interaction = Some(component.clone());
        let data = component.parse_message_component_data()?;
        let mut click_ctx = CommandContext::from_with_interaction(&self.ctx, Box::new(component));

        let disabled_buttons = buttons
            .into_iter()
            .map(|button| {
                if button.data.custom_id.as_ref() == Some(&data.custom_id) {
                    button.set_style(ButtonStyle::Success)
                } else {
                    button.set_style(ButtonStyle::Secondary)
                }
                .set_disabled(true)
            })
            .collect();

        click_ctx
            .update_message(
                response
                    .set_components(vec![ActionRowBuilder::new().add_buttons(disabled_buttons)]),
            )
            .await?;
        self.set_panel_ctx(click_ctx, true);

        Ok(data.custom_id == "yes")
    }

    pub async fn send_full_history(
        &mut self,
        allowed_users: Vec<Id<UserMarker>>,
    ) -> anyhow::Result<()> {
        const TURNS_PER_PAGE: usize = 5;
        if self.battle.history.is_empty() {
            return Ok(());
        }

        let mut pages = vec![];

        for i in (0..self.battle.history.len()).step_by(TURNS_PER_PAGE) {
            let mut embed = EmbedBuilder::new_common()
                .set_color(Color::LIGHT_YELLOW)
                .set_description(
                    self.battle
                        .fighters
                        .iter()
                        .map(|f| bold(&f.name))
                        .collect::<Vec<_>>()
                        .join(" vs "),
                )
                .set_author(EmbedAuthor {
                    name: "Histórico da Luta".to_string(),
                    icon_url: None,
                });

            for j in 0..TURNS_PER_PAGE {
                let Some(turn) = self.battle.history.get(i + j) else {
                    break;
                };

                let turn_fighter = self.battle.get_fighter(turn.fighter);

                embed = embed.add_not_inlined_field(
                    format!("• [{}] Turno de {}", i + j + 1, turn_fighter.name),
                    turn.messages.join("\n"),
                );
            }

            pages.push(embed);
        }

        EmbedPagination::new(self.ctx.clone(), pages)
            .set_allowed_users(allowed_users)
            .set_timeout(Duration::from_secs(1000))
            .send()
            .await
    }

    async fn prepare(&mut self) -> anyhow::Result<()> {
        controller_helper::on_start(self).await?;

        for (user, fighter) in self
            .battle
            .fighters
            .iter()
            .filter_map(|f| f.user.as_ref().map(|u| (u, f)))
        {
            self.ctx.client.mark_user_as_fighter(user.id).await;

            if self.battle.settings.has_consequences {
                let Some(mut character) = self
                    .ctx
                    .db()
                    .characters()
                    .get_by_user(&user.id.to_string())
                    .await?
                else {
                    continue;
                };

                character.remove_orbs(fighter.drop.orbs.into());
                for item in &fighter.drop.items {
                    character.remove_item(item.item, item.amount as usize);
                }

                self.ctx.db().characters().save(character).await?;
            }
        }

        self.battle.reallocate_all_targets();

        Ok(())
    }

    pub async fn run(&mut self) -> anyhow::Result<BattleResult> {
        self.prepare().await?;

        let mut turn_errors = 0;

        while self.battle.state == BattleState::Running {
            match self.turn().await {
                Ok(()) => (),
                Err(e) => {
                    tracing::warn!(error = %e, turn_errors, "battle_controller::run turn failed");
                    // Error tolerancy of 10
                    if turn_errors < 10 {
                        turn_errors += 1;
                        continue;
                    }

                    for user in self.battle.fighters.iter().filter_map(|f| f.user.as_ref()) {
                        self.ctx.client.remove_user_fighting_mark(user.id).await;
                    }

                    return Err(e);
                }
            }

            if self.battle.state != BattleState::Running {
                self.save_user_characters().await.ok();
            }

            tokio::time::sleep(Duration::from_millis(300)).await;

            if self.battle.turn_counter % 10 == 0 {
                self.save_user_characters().await.ok();
            }
        }

        for user in self.battle.fighters.iter().filter_map(|f| f.user.as_ref()) {
            self.ctx.client.remove_user_fighting_mark(user.id).await;
        }

        let winners: Vec<Fighter> = match &self.battle.state {
            BattleState::Running => {
                unreachable!()
            }
            BattleState::Ended { winners, .. } => winners
                .iter()
                .map(|w| self.battle.get_fighter(*w).to_owned())
                .collect(),
        };

        if winners.is_empty() {
            bail!("A battle can't draw");
        }

        let losers = self
            .battle
            .fighters
            .iter()
            .filter(|f| !winners.contains(f))
            .cloned()
            .collect();

        let rewards = self
            .battle
            .defeated_fighters
            .iter()
            .map(|f| self.battle.get_fighter(*f).drop.clone())
            .fold(Reward::default(), |acc, r| acc.add(r));

        self.finish_battle(rewards.clone(), &winners).await?;

        Ok(BattleResult {
            reward: rewards,
            winners,
            losers,
        })
    }

    async fn finish_battle(&mut self, rewards: Reward, winners: &[Fighter]) -> anyhow::Result<()> {
        self.save_user_characters_stats().await?;
        let winner_team = winners[0].team;
        let mut teams = self.battle.full_teams().into_iter().collect::<Vec<_>>();
        teams.sort_unstable_by_key(|(x, _)| *x);

        let mut embed = EmbedBuilder::new_common()
            .set_color(Color::GREEN)
            .set_title("Fim da batalha! ⚔️")
            .set_description(
                teams
                    .into_iter()
                    .map(|(n, fighters)| {
                        format!(
                            "## {}**Time [{n}]**\n{}",
                            if n == winner_team { "🌟 " } else { "" },
                            fighters
                                .iter()
                                .map(|f| f.name.to_owned())
                                .collect::<Vec<_>>()
                                .join(", ")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
            );

        if let Some(human_winner) = winners.iter().find_map(|w| w.user.clone()) {
            let mut dropped_relics = Vec::new();
            let mut defeated_enemies: Vec<(String, String, Option<BossKind>)> = Vec::new();
            if self.battle.settings.has_consequences {
                for defeated_idx in self.battle.defeated_fighters.iter().copied() {
                    let defeated = self.battle.get_fighter(defeated_idx);
                    if let Some(eid) = &defeated.enemy_id {
                        defeated_enemies.push((eid.clone(), defeated.name.clone(), defeated.boss));
                    }
                    let Some(boss_kind) = defeated.boss else {
                        continue;
                    };
                    let is_first_kill = self
                        .newly_defeated_bosses
                        .iter()
                        .any(|(uid, bk)| *uid == human_winner.id && *bk == boss_kind);
                    let should_drop = is_first_kill || self.battle.rng.gen_bool(0.25);
                    if should_drop {
                        let key = boss_kind_to_key(boss_kind);
                        if let Some(relic) = create_boss_relic(key, ObjectId::new().to_hex()) {
                            dropped_relics.push((boss_kind, relic));
                        }
                    }
                }
            }

            if !rewards.is_empty() || !dropped_relics.is_empty() || !defeated_enemies.is_empty() {
                if let Some(mut character) = self
                    .ctx
                    .db()
                    .characters()
                    .get_by_user(&human_winner.id.to_string())
                    .await?
                {
                    let orbs = rewards.orbs as i64;
                    let xp = rewards.xp as u32;
                    let items = rewards.items;

                    if !rewards_is_zero(orbs, xp, &items) {
                        character.add_orbs(orbs);
                        character.health_xp += (xp + 2) / 3;
                        character.intelligence_xp += (xp + 2) / 3;
                        character.knowledge_xp += (xp + 2) / 5;
                        character.strength_xp += (xp + 2) / 3;

                        for item in items.iter() {
                            character.add_item(item.item, item.amount as usize, None);
                        }
                    }

                    let mut style_note = None;
                    if !defeated_enemies.is_empty() {
                        let active_style =
                            effective_character_loadout(&character).active_combat_style();
                        let style_xp = (xp.max(15)) as u64;
                        let (sb, sa) = character.combat_styles.add_xp(active_style, style_xp);
                        if sa > sb {
                            style_note = Some(format!(
                                "{} **{}** subiu para o nível **{}**!",
                                active_style.emoji(),
                                active_style.display_name(),
                                sa
                            ));
                        }
                    }

                    let mut relic_lines = Vec::new();
                    let mut unlocked_autofarm_names = Vec::new();
                    let mut slayer_notes = Vec::new();
                    let mut quest_notes = Vec::new();

                    if !dropped_relics.is_empty() || !defeated_enemies.is_empty() {
                        let mut account = self
                            .ctx
                            .db()
                            .accounts()
                            .get_or_create_by_user(&human_winner.id.to_string())
                            .await?;

                        let now = DatabaseDateTime::now().0;
                        ensure_legacy_tags_migrated(&mut character, now);

                        for (boss_kind, relic) in dropped_relics.iter() {
                            account.state.event_log.push(
                                EventLogKind::Relic,
                                format!(
                                    "Relíquia '{}' ({}) obtida ao derrotar {}.",
                                    relic.display_name,
                                    relic.rarity,
                                    boss_kind.name()
                                ),
                            );
                            relic_lines.push(format!(
                                "🌟 **{}** ({} · {})\n> Use `/equipar` ou `/reliquias guardar`!",
                                relic.display_name,
                                relic.rarity,
                                relic.slot.display_name()
                            ));
                            character.relic_bag.push(relic.clone());
                        }

                        let dropped_item_ids: Vec<String> = items
                            .iter()
                            .map(|i| i.item.identifier.to_string())
                            .collect();
                        for (eid, ename, boss_opt) in defeated_enemies.iter() {
                            let rep = record_bestiary_victory(
                                &mut account.state,
                                eid,
                                now,
                                &dropped_item_ids,
                                true,
                            );
                            if rep.newly_unlocked_autofarm {
                                unlocked_autofarm_names.push(ename.clone());
                            }
                            if let Some(slayer_rep) = record_character_slayer_kill(
                                &mut character,
                                &mut account.state,
                                eid,
                            ) {
                                let coins = slayer_rep
                                    .coins_awarded
                                    .saturating_add(slayer_rep.streak_bonus_coins);
                                slayer_notes.push(format!(
                                    "🎯 **Contrato Slayer concluído** ({})! +{} 🪙 · +{} XP (sequência `{}`)",
                                    slayer_rep.enemy_name,
                                    coins,
                                    slayer_rep.xp_awarded,
                                    slayer_rep.new_streak
                                ));
                            } else if let Some(c) = &character.slayer.active_contract {
                                if c.enemy_id == *eid {
                                    slayer_notes.push(format!(
                                        "🎯 **Slayer:** `{}/{}` {}",
                                        c.progress, c.required_kills, c.enemy_name
                                    ));
                                }
                            }

                            let mut q_updates = on_character_enemy_defeated(
                                &mut character,
                                &mut account.state,
                                eid,
                                now,
                            );
                            if let Some(bk) = boss_opt {
                                q_updates.extend(on_character_boss_defeated(
                                    &mut character,
                                    &mut account.state,
                                    boss_kind_to_key(*bk),
                                    now,
                                ));
                            }
                            for upd in q_updates {
                                if let Some(ref qrep) = upd.completed {
                                    quest_notes.push(format!(
                                        "📜 **Quest concluída:** {} **{}**! (+{} ◎ · +{} XP)",
                                        qrep.quest_emoji,
                                        qrep.quest_title,
                                        qrep.orbs_awarded,
                                        qrep.xp_awarded
                                    ));
                                } else if upd.stage_advanced {
                                    quest_notes.push(format!(
                                        "📜 **Quest atualizada:** {} **{}** (etapa `{}`)",
                                        upd.quest_emoji,
                                        upd.quest_title,
                                        upd.new_stage_index + 1
                                    ));
                                } else {
                                    quest_notes.push(format!(
                                        "📜 **{}:** `{}/{}`",
                                        upd.quest_title, upd.stage_progress, upd.stage_target
                                    ));
                                }
                            }
                        }

                        self.ctx.db().accounts().save(account).await?;
                    }

                    self.ctx.db().characters().save(character).await?;

                    let mut reward_text = format!(
                        "-> {}\n**Orbs**: {}\n**XP**: {}\n{}",
                        human_winner.mention(),
                        orbs,
                        xp,
                        items
                            .iter()
                            .map(|i| format!(
                                "**{} {}x {}**",
                                i.item.emoji, i.amount, i.item.display_name
                            ))
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                    if let Some(note) = style_note {
                        reward_text.push_str(&format!("\n{note}"));
                    }
                    if !unlocked_autofarm_names.is_empty() {
                        reward_text.push_str(&format!(
                            "\n🔓 **Auto-Farm desbloqueado no Bestiário:** `{}`",
                            unlocked_autofarm_names.join("`, `")
                        ));
                    }
                    for s_note in slayer_notes {
                        reward_text.push_str(&format!("\n{s_note}"));
                    }
                    for q_note in quest_notes {
                        reward_text.push_str(&format!("\n{q_note}"));
                    }
                    if !relic_lines.is_empty() {
                        reward_text.push_str("\n\n**Relíquias Obtidas:**\n");
                        reward_text.push_str(&relic_lines.join("\n"));
                    }

                    embed = embed.add_field_with_emoji(
                        "💰",
                        EmbedField {
                            name: "Recompensas".into(),
                            value: reward_text,
                            inline: true,
                        },
                    );
                }
            }
        }

        let history_button = ButtonBuilder::new()
            .set_label("Ver Histórico")
            .set_custom_id("show_history");
        let message = self
            .upsert_battle_message(build_finish_battle_response(embed, history_button.clone()))
            .await?;

        let allowed_users = self
            .battle
            .fighters
            .iter()
            .filter_map(|u| u.user.as_ref().map(|u| u.id))
            .collect::<Vec<_>>();

        {
            let allowed = allowed_users.clone();
            let ctx = self.ctx.clone();
            let battle = self.battle.clone();
            tokio::spawn(async move {
                let controller_ctx = ctx.clone();
                let mut controller = Self::new(battle, controller_ctx);

                let Ok(Some(component)) = controller
                    .ctx
                    .watcher
                    .await_single_component(
                        message.id,
                        move |interaction| {
                            interaction
                                .author_id()
                                .is_some_and(|id| allowed.contains(&id))
                        },
                        WatcherOptions {
                            timeout: Duration::from_secs(120),
                        },
                    )
                    .await
                else {
                    return Ok::<(), anyhow::Error>(());
                };

                let mut temp_ctx =
                    CommandContext::from_with_interaction(&controller.ctx, Box::new(component));
                temp_ctx
                    .update_message(Response::default().set_components(
                        vec![ActionRowBuilder::new().add_button(
                            history_button
                                .clone()
                                .set_disabled(true)
                                .set_style(ButtonStyle::Success),
                        )],
                    ))
                    .await?;

                controller.ctx = temp_ctx;
                controller.send_full_history(allowed_users).await?;
                Ok(())
            });
        }

        Ok(())
    }

    pub async fn turn(&mut self) -> anyhow::Result<()> {
        let fighter = self.battle.get_current_fighter().clone();

        self.current_turn_history = TurnHistory {
            round: self.battle.history.len() + 1,
            fighter: fighter.index,
            target: fighter.target,
            messages: vec![],
        };

        if fighter.has_effect(EffectKind::Frozen) {
            self.emit_turn_message(format!(
                "**{}** está congelado e não pode lutar.",
                fighter.name
            ));
            self.should_reinput = false;
        } else if let Some(paralyzed) = fighter.get_effect(EffectKind::Paralyzed) {
            self.battle
                .get_current_fighter_mut()
                .remove_effect(Effect::new(EffectKind::Paralyzed, 1, paralyzed.culprit));
            self.emit_turn_message(format!(
                "**{}** está paralisado e não pode lutar. Turnos de paralisia restantes: `{}`",
                fighter.name,
                paralyzed.amount - 1
            ));
            self.should_reinput = false;
        } else {
            let input = self.get_input().await?;
            self.process_input(input).await?;
        }

        if !self.should_reinput {
            self.update_turn_history_message().await?;
            self.next_turn().await?;
        }

        self.should_reinput = false;

        Ok(())
    }

    pub async fn update_turn_history_message(&mut self) -> anyhow::Result<()> {
        let response = build_turn_history_response(self.create_turn_embed());
        self.upsert_battle_message(response).await?;
        tokio::time::sleep(Duration::from_secs(
            2 + (self.current_turn_history.messages.len() as u64).saturating_sub(2),
        ))
        .await;

        Ok(())
    }

    pub async fn save_user_characters(&mut self) -> anyhow::Result<()> {
        if !self.battle.settings.has_consequences {
            return Ok(());
        }

        for (user, fighter) in self
            .battle
            .fighters
            .iter()
            .filter_map(|f| f.user.as_ref().map(|user| (user.clone(), f.clone())))
        {
            let fighter_index = fighter.index;
            let Some(mut character) = self
                .ctx
                .db()
                .characters()
                .get_by_user(&user.id.to_string())
                .await?
            else {
                continue;
            };

            // Check if the character defeated a boss
            for fighter in self.battle.fighters.clone() {
                if fighter.defeated_by != Some(fighter_index)
                    && fighter.killed_by != Some(fighter_index)
                {
                    continue;
                }

                if let Some(boss) = fighter.boss {
                    if character.defeated_bosses.insert(boss)
                        && !self
                            .newly_defeated_bosses
                            .iter()
                            .any(|(uid, bk)| *uid == user.id && *bk == boss)
                    {
                        self.newly_defeated_bosses.push((user.id, boss));
                    }
                }
            }

            // Kill the character
            if character.alive && fighter.killed_by.is_some() {
                let killer = fighter.killed_by.unwrap();
                let killer_name = self.battle.get_fighter(killer).name.clone();
                let cause = format!("Morto(a) por {killer_name}");
                character.alive = false;
                character.death_info = Some(DeathInfo {
                    cause: DeathCause::KilledBy(killer_name),
                    date: DatabaseDateTime::now(),
                });
                self.ctx
                    .db()
                    .accounts()
                    .record_death_for_character(&character, cause)
                    .await
                    .ok();
            }

            for fighter in self.battle.fighters.clone() {
                if fighter.is_defeated {
                    continue;
                }

                for skill in fighter.skills.clone() {
                    let skill = skill.dynamic_skill.lock().await;
                    let kind = skill.save_kind();
                    if skill
                        .data(&fighter)
                        .complexity
                        .prob_of_aknowleding()
                        .generate_random_bool()
                        && Probability::new(30).generate_random_bool()
                    {
                        character.aknowledge_skill(kind);
                    }
                }
            }

            let mut skills = Vec::with_capacity(fighter.skills.capacity());
            for skill in fighter.skills.clone() {
                skills.push(skill.dynamic_skill.lock().await.save_kind());
            }

            let fighter_weapon_kind = fighter.weapon.map(|w| w.kind);
            if fighter_weapon_kind != character.weapon {
                character.weapon = fighter_weapon_kind;
                character.equipment.main_hand = fighter_weapon_kind.map(|wk| {
                    EquippedItem::Standard(EquippedGear::new_base(
                        get_item_by_weapon(wk).identifier,
                    ))
                });
            }

            character.stats.resistance =
                unscale_attribute_to_base(fighter.resistance, character.stats.resistance.max)
                    .into();
            character.stats.vitality =
                unscale_attribute_to_base(fighter.vitality, character.stats.vitality.max).into();
            character.stats.ether =
                unscale_attribute_to_base(fighter.ether, character.stats.ether.max).into();
            character.battle_inventory = fighter
                .inventory
                .iter()
                .map(|i| InventoryItem {
                    identifier: i.item.identifier.to_string(),
                    quantity: i.quantity,
                    values: i.values.clone(),
                })
                .collect();
            character.skills = skills;
            self.ctx.db().characters().save(character).await?;
        }

        Ok(())
    }

    pub async fn save_user_characters_stats(&mut self) -> anyhow::Result<()> {
        if !self.battle.settings.has_consequences {
            return Ok(());
        }

        for (user, fighter) in self
            .battle
            .fighters
            .iter()
            .filter_map(|f| f.user.as_ref().map(|user| (user.clone(), f.clone())))
        {
            let fighter_index = fighter.index;
            let Some(mut character) = self
                .ctx
                .db()
                .characters()
                .get_by_user(&user.id.to_string())
                .await?
            else {
                continue;
            };

            let is_pvp = self
                .battle
                .fighters
                .iter()
                .filter_map(|f| f.user.clone())
                .filter(|u| u.id != user.id)
                .count()
                > 0;
            let is_pve = self
                .battle
                .fighters
                .iter()
                .filter(|f| f.user.is_none())
                .count()
                > 0;

            // Update stats
            for fighter in self.battle.fighters.clone() {
                if fighter.index == fighter_index {
                    continue;
                }

                let is_ai = fighter.user.is_none();

                if fighter.killed_by == Some(fighter_index) {
                    if is_ai {
                        character.stats.pve.kills += 1;
                    } else {
                        character.stats.pvp.kills += 1;
                    }
                } else if fighter.defeated_by == Some(fighter_index) {
                    if is_ai {
                        character.stats.pve.knockouts += 1;
                    } else {
                        character.stats.pvp.knockouts += 1;
                    }
                }
            }

            if let BattleState::Ended { winners, .. } = &self.battle.state {
                if winners.contains(&fighter.index) {
                    if is_pvp {
                        character.stats.pvp.wins += 1;
                    } else if is_pve {
                        character.stats.pve.wins += 1;
                    }
                } else if is_pvp {
                    character.stats.pvp.losses += 1;
                } else {
                    character.stats.pve.losses += 1;
                }
            }

            if fighter.flags.contains(FighterFlags::RISKING_LIFE) {
                if is_pvp {
                    character.stats.pvp.life_risks += 1;
                } else if is_pve {
                    character.stats.pve.life_risks += 1;
                }
            } else if fighter.is_defeated {
                if is_pvp {
                    character.stats.pvp.withdrawals += 1;
                } else if is_pve {
                    character.stats.pve.withdrawals += 1;
                }
            }

            self.ctx.db().characters().save(character).await?;
        }

        Ok(())
    }

    pub async fn next_turn(&mut self) -> anyhow::Result<()> {
        let alive_fighters = self.battle.alive_fighters.clone();

        controller_helper::tick_every_modifier(&alive_fighters, self).await?;
        controller_helper::tick_every_effect(&alive_fighters, self).await?;
        controller_helper::passives(self).await?;

        // Ask every fighter to check if it should risk life
        controller_helper::should_risk_life(&alive_fighters, self).await?;

        // Move to next turn
        let before_message_len = self.current_turn_history.messages.len();
        self.battle.next_turn(&mut self.current_turn_history);

        // Update the turn message
        if before_message_len != self.current_turn_history.messages.len() {
            tokio::time::sleep(Duration::from_secs(1)).await;
            self.update_turn_history_message().await?;
            tokio::time::sleep(Duration::from_secs(1)).await;
        }

        let before_message_len = self.current_turn_history.messages.len();
        if self.battle.fighters_queue.is_empty() {
            self.battle.cycle_counter += 1;
            controller_helper::tick_cycle(&self.battle.alive_fighters.clone(), self).await?;
        }

        // Update the turn message - cycle tick
        if before_message_len != self.current_turn_history.messages.len() {
            self.update_turn_history_message().await?;
            tokio::time::sleep(Duration::from_secs(1)).await;
        }

        self.battle.next_fighter();

        Ok(())
    }

    pub async fn process_input(&mut self, input: BattleInput) -> anyhow::Result<()> {
        let fighter = self.battle.get_current_fighter().clone();
        let fighter_name = fighter.name.clone();

        match input {
            BattleInput::Nothing => {
                self.emit_turn_message(format!("**{}** não fez nada!", fighter.name));
            }
            BattleInput::Reinput => {
                self.should_reinput = true;
                return Ok(());
            }
            BattleInput::ChangeTarget(target) => {
                self.should_reinput = true;
                if target != fighter.index {
                    self.battle.get_current_fighter_mut().target = target;
                }

                return Ok(());
            }
            BattleInput::ChangeTeam(team) => {
                self.should_reinput = true;
                self.battle.get_current_fighter_mut().team = team;
                self.battle.reallocate_all_targets();

                return Ok(());
            }
            BattleInput::Attack | BattleInput::Upkick => {
                let is_kick = input == BattleInput::Upkick;
                let mut api = BattleApi::new(self);

                if !is_kick && api.fighter().composure != Composure::OnGround {
                    if let Some(weapon) = api.fighter().weapon {
                        execute_weapon_attack(api, weapon).await?;
                        return Ok(());
                    }
                }

                // Default / Style attack
                let mut damage = api.rng().gen_range(10..=15);
                if is_kick {
                    damage += api.rng().gen_range(3..=6);
                }

                let (mult, kind, verb) = if is_kick {
                    (
                        api.fighter().strength_multiplier() * 1.1,
                        DamageKind::Physical,
                        "chutou",
                    )
                } else {
                    match api.fighter().combat_style {
                        CombatStyle::Ether => (
                            api.fighter().intelligence_multiplier() * 1.1,
                            DamageKind::Special,
                            "canalizou uma rajada de éter em",
                        ),
                        CombatStyle::Ranged => (
                            api.fighter().mixed_multiplier(0.65, 0.35) * 1.1,
                            DamageKind::Physical,
                            "disparou contra",
                        ),
                        CombatStyle::Melee => (
                            api.fighter().strength_multiplier() * 1.1,
                            DamageKind::Physical,
                            "atacou",
                        ),
                    }
                };

                let damage = (damage as f32 * mult) as i32;

                let damage = api
                    .apply_damage(
                        api.target_index,
                        DamageSpecifier {
                            culprit: fighter.index,
                            amount: damage,
                            kind,
                            balance_effectiveness: 5 + if is_kick { 10 } else { 0 },
                            accuracy: if is_kick { 60 } else { 90 },
                            effect: None,
                        },
                    )
                    .await;

                let target_name = api.target().name.to_owned();
                api.emit_message(format!(
                    "**{}** {} **{}** e causou **{damage}**",
                    fighter_name, verb, target_name
                ));
            }
            BattleInput::Defend => {
                if fighter.composure == Composure::OnGround {
                    self.emit_random_turn_message(&[
                        format!("**{}** tentou se defender mas está no chão!", fighter_name),
                        format!("**{}** não conseguiu se defender no chão!", fighter_name),
                    ]);
                } else {
                    let mut message = format!("**{}** está defendendo!", fighter_name);
                    if fighter.balance < 90 {
                        message.push_str(" Um pouco de sua postura foi restaurada.");
                    }

                    self.emit_turn_message(message);

                    let fighter = self.battle.get_current_fighter_mut();
                    fighter.defense += 2; // One will be removed at the end of the turn, so we add an extra defense turn
                    fighter.balance = fighter.balance.saturating_add(10).min(100);
                    fighter.ether.add((fighter.ether.max as f32 * 0.05) as i32);
                }
            }
            BattleInput::UseSkill(skill) => {
                let fighter = self.battle.get_current_fighter_mut();
                let mut dynamic_skill = skill.dynamic_skill.lock().await;
                fighter.ether.value = fighter
                    .ether
                    .value
                    .sub(dynamic_skill.data(fighter).use_cost.ether)
                    .max(0);

                dynamic_skill.on_use(BattleApi::new(self)).await?;
            }
            BattleInput::Finish(finisher) => {
                if finisher.fail_probability().generate_random_bool() {
                    self.emit_turn_message(format!(
                        "**{}** tentou executar uma finalização mas não conseguiu!",
                        fighter.name
                    ));
                    return Ok(());
                }

                finisher.execute_finisher(BattleApi::new(self)).await?;
                tokio::time::sleep(Duration::from_millis(300)).await;
                self.update_turn_history_message().await?;
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            BattleInput::GetUp => {
                let fighter = self.battle.get_current_fighter_mut();
                let extreme_low_balance = fighter.balance < 40;
                let prob_to_fail = Probability::new(if extreme_low_balance { 30 } else { 15 });

                if prob_to_fail.generate_random_bool() {
                    fighter.balance = fighter.balance.add(10).min(100);

                    self.emit_random_turn_message(&[
                        format!("**{}** tentou levantar e caiu novamente!", fighter_name),
                        format!(
                            "**{}** tentou ficar em pé e perdeu o equilíbrio!",
                            fighter_name
                        ),
                        format!("**{}** falhou em levantar!", fighter_name),
                    ]);
                } else {
                    fighter.composure = Composure::Standing;
                    fighter.balance = fighter.balance.add(30).min(100);

                    self.emit_random_turn_message(&[
                        format!("**{}** recuperou sua postura e ficou em pé!", fighter_name),
                        format!("**{}** levantou do chão!", fighter_name),
                    ]);
                }
            }
            BattleInput::UseItem(item) => {
                if !fighter
                    .inventory
                    .iter()
                    .any(|i| i.item.identifier == item.identifier)
                {
                    self.emit_turn_message(format!(
                        "**{}** não possui o item {}!",
                        fighter.name, item.display_name
                    ));
                    return Ok(());
                }

                if let Some(weapon) = item.weapon {
                    {
                        let fighter = self.battle.get_fighter_mut(fighter.index);
                        if let Some(weapon) = fighter.weapon {
                            let weapon_item = get_item_by_weapon(weapon.kind);
                            fighter.inventory.push(BattleItem {
                                item: weapon_item,
                                quantity: 1,
                                values: ItemValues::empty(),
                            });
                        }

                        fighter.weapon = Some(FighterWeapon { kind: weapon });
                    }

                    let weapon_item = get_item_by_weapon(weapon);
                    self.battle
                        .get_fighter_mut(fighter.index)
                        .remove_item(weapon_item, 1);

                    self.emit_turn_message(format!(
                        "**{}** equipou a arma **{}**",
                        fighter.name, weapon_item.display_name
                    ));
                    return Ok(());
                }

                // Special items
                match resolve_crystal_battle_effect(item.identifier) {
                    Some(CrystalBattleEffect::Invigorating) => {
                        let hp = (fighter.health().max as f32 * 0.25) as i32;
                        let ether = (fighter.ether.max as f32 * 0.65) as i32;

                        {
                            let fighter = self.battle.get_fighter_mut(fighter.index);
                            fighter.heal(fighter.index, hp);
                            fighter.ether.add(ether);
                            fighter.remove_item(item, 1);
                        }

                        self.emit_turn_message(format!(
                            "**{}** usou um cristal revigorante e se revigorou!",
                            fighter.name
                        ));

                        self.update_turn_history_message().await?;
                        tokio::time::sleep(Duration::from_secs(1)).await;

                        self.should_reinput = true;
                        return Ok(());
                    }
                    Some(CrystalBattleEffect::Intelligence) => {
                        {
                            let fighter = self.battle.get_fighter_mut(fighter.index);
                            fighter.intelligence_level += 10;
                            fighter.remove_item(item, 1);
                        }

                        self.emit_turn_message(format!(
                            "**{}** usou um cristal da inteligência e sentiu seu cérebro mais rápido e inteligente!",
                            fighter.name
                        ));

                        self.update_turn_history_message().await?;
                        tokio::time::sleep(Duration::from_secs(1)).await;

                        self.should_reinput = true;
                        return Ok(());
                    }
                    None => {}
                };

                // Consumable items
                let Some(consumption_properties) = item.consumption_properties else {
                    self.emit_turn_message(format!(
                        "**{}** tentou usar um item que não pode ser usado em batalha!",
                        fighter.name
                    ));
                    return Ok(());
                };

                let health_regeneration = math::calculate_health_regeneration(
                    consumption_properties,
                    1,
                    fighter.health().max,
                );
                let ether_regeneration = math::calculate_ether_regeneration(
                    consumption_properties,
                    1,
                    fighter.ether.max,
                );

                let mut messages = vec![];
                if health_regeneration > 0 {
                    messages.push(format!("**{health_regeneration} vida**"));
                }

                if ether_regeneration > 0 {
                    messages.push(format!("**{ether_regeneration} ether**"));
                }

                {
                    let fighter = self.battle.get_fighter_mut(fighter.index);
                    fighter.heal(fighter.index, health_regeneration);
                    fighter.ether.add(ether_regeneration);
                    fighter.remove_item(item, 1);
                }

                self.emit_turn_message(format!(
                    "**{}** usou o item **{}** e regenerou {}!",
                    fighter.name,
                    item.display_name,
                    messages.join(" e ")
                ));

                self.update_turn_history_message().await?;
                tokio::time::sleep(Duration::from_secs(1)).await;

                self.should_reinput = true;
            }
            BattleInput::UseAction(action) => {
                let mut api = BattleApi::new(self);
                api.fighter_index = fighter.index;
                api.target_index = fighter.target;
                action_handler::execute_action(action, &mut api).await?;
            }
        }

        Ok(())
    }

    pub async fn get_input(&mut self) -> anyhow::Result<BattleInput> {
        get_input(self).await
    }

    pub fn emit_turn_message(&mut self, message: impl Into<String>) {
        self.current_turn_history.messages.push(message.into());
    }

    pub fn defer_message(&mut self, message: impl Into<String>) {
        self.battle.deferred_turn_messages.push(message.into());
    }

    pub fn emit_random_turn_message(&mut self, messages: &[impl ToString]) {
        let messages = messages.iter().map(|m| m.to_string()).collect::<Vec<_>>();
        let message = messages
            .choose(&mut self.battle.rng)
            .cloned()
            .unwrap_or_default();
        self.current_turn_history.messages.push(message);
    }

    pub fn create_turn_embed(&self) -> EmbedBuilder {
        let current_fighter = self.battle.get_current_fighter();
        let target_fighter = self.battle.get_target_fighter();
        let turn_num = self.current_turn_history.round;

        EmbedBuilder::new_common()
            .set_color(if turn_num % 2 == 0 {
                Color::ORANGE
            } else {
                Color::DARK_ORANGE
            })
            .set_author(EmbedAuthor {
                name: format!("Rodada N° {turn_num} - {}", current_fighter.name),
                icon_url: current_fighter.user.as_ref().map(|u| u.avatar_url()),
            })
            .set_title(format!(
                "{} x {}",
                current_fighter.name, target_fighter.name
            ))
            .set_description(self.current_turn_history.messages.join("\n"))
    }

    pub fn create_battle_embed(&mut self) -> EmbedBuilder {
        let current_fighter = self.battle.get_current_fighter().clone();
        let mut embed = EmbedBuilder::new_common().set_author(EmbedAuthor {
            name: format!("Rodada de {}", current_fighter.name),
            icon_url: current_fighter.user.as_ref().map(|u| u.avatar_url()),
        });
        if !self.battle.anomalies.is_empty() {
            let anom_text = self
                .battle
                .anomalies
                .iter()
                .map(|a| a.to_string())
                .collect::<Vec<_>>()
                .join(" · ");
            embed = embed.set_description(format!("**Anomalias da Arena:** {anom_text}"));
        }

        let mut alive_fighters = self
            .battle
            .alive_fighters
            .clone()
            .into_iter()
            .map(|f| self.battle.get_fighter(f).clone())
            .collect::<Vec<_>>();
        alive_fighters.sort_unstable_by_key(|f| {
            if f.index == current_fighter.index {
                0
            } else if f.index == current_fighter.target {
                1
            } else {
                2 + f.index.0
            }
        });

        for fighter in alive_fighters {
            embed = embed.add_field(create_fighter_embed_fields(
                &fighter,
                Some(current_fighter.target),
            ));
        }

        embed
    }
}

fn should_replace_author_ctx(current_author: Id<UserMarker>, click_author: Id<UserMarker>) -> bool {
    current_author == click_author
}

fn build_turn_history_response(embed: EmbedBuilder) -> Response {
    Response::from(embed)
        .clear_content()
        .remove_all_components()
}

fn build_finish_battle_response(embed: EmbedBuilder, history_button: ButtonBuilder) -> Response {
    Response::from(embed)
        .clear_content()
        .set_components(vec![ActionRowBuilder::new().add_button(history_button)])
}

fn build_battle_confirmation_response(
    user: &User,
    title: impl Into<String>,
    description: impl Into<String>,
    color: Color,
) -> (Response, Vec<ButtonBuilder>) {
    let embed = EmbedBuilder::new_common()
        .set_color(color)
        .set_author_to_user(user)
        .set_title(title.into())
        .set_description(description.into());

    let buttons = vec![
        ButtonBuilder::new()
            .set_custom_id("yes")
            .set_style(ButtonStyle::Success)
            .set_emoji(ReactionType::Unicode {
                name: "✔️".into()
            }),
        ButtonBuilder::new()
            .set_custom_id("no")
            .set_style(ButtonStyle::Danger)
            .set_emoji(ReactionType::Unicode {
                name: "✖️".into()
            }),
    ];

    let response = Response::from(embed)
        .add_string_content(user.mention())
        .set_components(vec![ActionRowBuilder::new().add_buttons(buttons.clone())]);

    (response, buttons)
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum CrystalBattleEffect {
    Invigorating,
    Intelligence,
}

pub(crate) fn resolve_crystal_battle_effect(identifier: &str) -> Option<CrystalBattleEffect> {
    match identifier {
        "invigorating_crystal" => Some(CrystalBattleEffect::Invigorating),
        "intelligence_crystal" => Some(CrystalBattleEffect::Intelligence),
        _ => None,
    }
}

fn rewards_is_zero(orbs: i64, xp: u32, items: &[crate::data::RewardItem]) -> bool {
    orbs == 0 && xp == 0 && items.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use etheris_discord::twilight_model::channel::message::Component;

    fn dummy_user(id: u64) -> etheris_discord::twilight_model::user::User {
        etheris_discord::twilight_model::user::User {
            accent_color: None,
            avatar: None,
            avatar_decoration: None,
            banner: None,
            bot: false,
            discriminator: 0,
            email: None,
            flags: None,
            global_name: Some("Tester".to_string()),
            id: Id::new(id),
            locale: None,
            mfa_enabled: None,
            name: "tester".to_string(),
            premium_type: None,
            public_flags: None,
            system: None,
            verified: None,
        }
    }

    #[test]
    fn test_crystal_identifier_matching() {
        assert_eq!(
            resolve_crystal_battle_effect("invigorating_crystal"),
            Some(CrystalBattleEffect::Invigorating)
        );
        assert_eq!(
            resolve_crystal_battle_effect("intelligence_crystal"),
            Some(CrystalBattleEffect::Intelligence)
        );
        assert_eq!(resolve_crystal_battle_effect("Cristal Revigorante"), None);
    }

    #[test]
    fn test_battle_card_response_builders_and_author_guard() {
        let turn_resp =
            build_turn_history_response(EmbedBuilder::new_common().set_description("turno"));
        assert_eq!(turn_resp.content.as_deref(), Some(""));
        assert_eq!(turn_resp.components, Some(vec![]));
        assert_eq!(turn_resp.embeds.as_ref().map(|e| e.len()), Some(1));

        let history_btn = ButtonBuilder::new()
            .set_label("Ver Histórico")
            .set_custom_id("show_history");
        let finish_resp =
            build_finish_battle_response(EmbedBuilder::new_common().set_title("Fim"), history_btn);
        assert_eq!(finish_resp.content.as_deref(), Some(""));
        assert_eq!(finish_resp.embeds.as_ref().map(|e| e.len()), Some(1));
        let components = finish_resp
            .components
            .as_ref()
            .expect("components expected");
        assert_eq!(components.len(), 1);
        match &components[0] {
            Component::ActionRow(row) => {
                assert_eq!(row.components.len(), 1);
                match &row.components[0] {
                    Component::Button(btn) => {
                        assert_eq!(btn.custom_id.as_deref(), Some("show_history"));
                    }
                    other => panic!("Expected button component, got {other:?}"),
                }
            }
            other => panic!("Expected action row component, got {other:?}"),
        }

        let user = dummy_user(12345);
        let (confirm_resp, confirm_buttons) =
            build_battle_confirmation_response(&user, "Confirmar", "Tem certeza?", Color::RED);
        assert_eq!(confirm_resp.content.as_deref(), Some("<@12345>"));
        assert_eq!(confirm_resp.embeds.as_ref().map(|e| e.len()), Some(1));
        assert_eq!(confirm_buttons.len(), 2);
        assert_eq!(confirm_buttons[0].data.custom_id.as_deref(), Some("yes"));
        assert_eq!(confirm_buttons[1].data.custom_id.as_deref(), Some("no"));

        assert!(should_replace_author_ctx(Id::new(10), Id::new(10)));
        assert!(!should_replace_author_ctx(Id::new(10), Id::new(20)));
    }
}
