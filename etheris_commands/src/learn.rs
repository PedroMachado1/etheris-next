use etheris_discord::twilight_model::{
    channel::{message::component::ButtonStyle, Message},
    user::User,
};
use etheris_framework::{util::make_multiple_rows, watcher::WatcherOptions};
use etheris_rpg::{list::get_boxed_skill_from_kind, Fighter, FighterData};

use crate::{
    prelude::*,
    util::{
        acquire_component_action_lock, has_enabled_button, truncate_chars, try_acquire_session,
        SESSION_INACTIVITY_TIMEOUT,
    },
};

const END_LEARN_ID: &str = "__end_learn";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LearnEndReason {
    UserEnded,
    OutOfActionPoints,
    NoMoreSkills,
    NotEnoughKnowledge,
    CharacterDied,
    InactivityTimeout,
}

impl LearnEndReason {
    fn label(self) -> &'static str {
        match self {
            Self::UserEnded => "Encerrado pelo jogador",
            Self::OutOfActionPoints => "Pontos de Ação esgotados",
            Self::NoMoreSkills => "Nenhuma outra habilidade disponível para aprender",
            Self::NotEnoughKnowledge => "Pontos de conhecimento insuficientes para as restantes",
            Self::CharacterDied => "Personagem morreu",
            Self::InactivityTimeout => "Tempo esgotado por inatividade",
        }
    }

    fn color(self) -> Color {
        match self {
            Self::UserEnded => Color::CYAN_GREEN,
            Self::OutOfActionPoints | Self::NotEnoughKnowledge => Color::YELLOW,
            Self::NoMoreSkills => Color::GREEN,
            Self::CharacterDied => Color::RED,
            Self::InactivityTimeout => Color::ORANGE,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LearnSessionSummary {
    pub learned: Vec<(String, u32, bool)>,
    pub ap_spent: u32,
    pub knowledge_spent: u32,
}

impl LearnSessionSummary {
    pub fn record_learned(&mut self, skill_name: String, cost: u32, auto_equipped: bool) {
        self.learned.push((skill_name, cost, auto_equipped));
        self.ap_spent += 1;
        self.knowledge_spent += cost;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_summary_embed(
        &self,
        user: &User,
        character_name: &str,
        reason: LearnEndReason,
        remaining_ap: u32,
        max_ap: u32,
        remaining_knowledge: u32,
        final_note: Option<&str>,
    ) -> EmbedBuilder {
        let mut lines = Vec::new();
        if let Some(note) = final_note.filter(|s| !s.trim().is_empty()) {
            lines.push(note.trim().to_string());
            lines.push(String::new());
        }
        lines.push(format!("**Motivo:** {}", reason.label()));
        lines.push(format!(
            "**Habilidades aprendidas:** `{}` · **Conhecimento gasto:** `{}` (restante: `{}`)",
            self.learned.len(),
            self.knowledge_spent,
            remaining_knowledge
        ));
        lines.push(format!(
            "**AP:** `-{}` gasto(s) · `{}/{}` restante(s)",
            self.ap_spent, remaining_ap, max_ap
        ));

        let mut embed = EmbedBuilder::new_common()
            .set_color(reason.color())
            .set_author(EmbedAuthor {
                name: format!("📚 Resumo de Aprendizado — {character_name}"),
                icon_url: Some(user.avatar_url()),
            })
            .set_description(truncate_chars(&lines.join("\n"), 3800));

        if !self.learned.is_empty() {
            let list = self
                .learned
                .iter()
                .map(|(name, cost, equipped)| {
                    if *equipped {
                        format!("• **{name}** (`{cost}` conhecimento · equipada)")
                    } else {
                        format!("• **{name}** (`{cost}` conhecimento)")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            embed = embed
                .add_not_inlined_field("✨ Habilidades Aprendidas", truncate_chars(&list, 1000));
        }

        embed.add_footer_text("Use /aprender ou /habilidades para gerenciar suas habilidades")
    }
}

type SkillChoiceList = Vec<(String, SkillKind, String)>;

fn build_learn_panel(
    author: &User,
    character: &CharacterModel,
    last_outcome: Option<&str>,
    summary: &LearnSessionSummary,
) -> (Response, SkillChoiceList, bool) {
    let fighter = Fighter::new(
        0,
        Default::default(),
        Default::default(),
        FighterData::new_from_character(0, character, author.clone(), Default::default()),
    );

    let learnable = character
        .learnable_skills
        .iter()
        .rev()
        .take(10)
        .map(|s| get_boxed_skill_from_kind(s.clone()))
        .collect::<Vec<_>>();

    let mut skill_buttons = Vec::new();
    for skill in learnable.iter() {
        let knowledge_cost = skill.kind().knowledge_cost();
        let data = skill.data(&fighter);
        skill_buttons.push(
            ButtonBuilder::new()
                .set_custom_id(data.identifier)
                .set_label(data.name.to_string())
                .set_disabled(knowledge_cost > character.knowledge_points),
        );
    }

    let has_affordable = has_enabled_button(&skill_buttons);

    let mut buttons = skill_buttons;
    if has_affordable {
        buttons.push(
            ButtonBuilder::new()
                .set_custom_id(END_LEARN_ID)
                .set_label("Encerrar")
                .set_emoji(Emoji::from_unicode("🚪"))
                .set_style(ButtonStyle::Danger),
        );
    }

    let mut header_parts = Vec::new();
    if let Some(note) = last_outcome.filter(|s| !s.trim().is_empty()) {
        header_parts.push(note.trim().to_string());
        header_parts.push(String::new());
    }
    header_parts.push(format!(
        "## 🧠 Você tem `{}` ponto(s) de conhecimento!",
        character.knowledge_points
    ));
    if !summary.learned.is_empty() {
        header_parts.push(format!(
            "_Aprendidas nesta sessão: `{}` (`-{}` AP)_",
            summary.learned.len(),
            summary.ap_spent
        ));
    }

    let skills_desc = learnable
        .iter()
        .map(|skill| {
            let data = skill.data(&fighter);
            format!(
                "## {}\n**`{} conhecimento`**\n{} **{}**\n{}",
                data.name,
                skill.kind().knowledge_cost(),
                emojis::ETHER,
                data.use_cost.ether,
                data.description
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let full_desc = format!("{}\n{}", header_parts.join("\n"), skills_desc);

    let embed = EmbedBuilder::new_common()
        .set_color(Color::CYAN_GREEN)
        .set_author(EmbedAuthor {
            name: format!("{} está aprendendo habilidades!", character.name),
            icon_url: Some(author.avatar_url()),
        })
        .set_description(truncate_chars(&full_desc, 3800))
        .add_footer_text(format!(
            "Qual habilidade você quer aprender? · AP: {}/{} · Expira em 3 min",
            character.action_points, character.max_action_points
        ));

    let skill_choices = learnable
        .iter()
        .map(|skill| {
            let data = skill.data(&fighter);
            (
                data.identifier.to_string(),
                skill.kind(),
                data.name.to_string(),
            )
        })
        .collect::<Vec<_>>();

    let response = Response::new_user_reply(author, "selecione uma habilidade para aprender:")
        .add_emoji_prefix("📚")
        .add_embed(embed)
        .set_components(make_multiple_rows(buttons));

    (response, skill_choices, has_affordable)
}

#[allow(clippy::too_many_arguments)]
fn build_learn_summary_response(
    user: &User,
    character_name: &str,
    reason: LearnEndReason,
    remaining_ap: u32,
    max_ap: u32,
    remaining_knowledge: u32,
    summary: &LearnSessionSummary,
    final_note: Option<&str>,
) -> Response {
    let embed = summary.build_summary_embed(
        user,
        character_name,
        reason,
        remaining_ap,
        max_ap,
        remaining_knowledge,
        final_note,
    );
    Response::new_user_reply(user, "sessão de aprendizado encerrada!")
        .add_emoji_prefix("📚")
        .add_embed(embed)
        .remove_all_components()
}

#[command("Gaste o conhecimento que você adquiriu para aprender habilidades novas!")]
#[name("aprender")]
#[character_required(true)]
pub async fn learn(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let Some(session_guard) = try_acquire_session("aprender", author.id) else {
        ctx.reply(
            Response::new_user_reply(
                &author,
                "você já está escolhendo habilidades para aprender! Encerre a sessão atual antes de usar o comando novamente.",
            )
            .add_emoji_prefix(emojis::ERROR)
            .set_ephemeral(),
        )
        .await?;
        return Ok(());
    };

    let character = parse_user_character!(ctx, author);
    if character.action_points < 1 {
        ctx.reply(
            Response::new_user_reply(
                &author,
                "você precisa de 1 ponto de ação para aprender habilidades! Use **/perfil** para ver quando seus pontos de ações recarregam.",
            )
            .set_ephemeral(),
        )
        .await?;
        return Ok(());
    }

    if character.learnable_skills.is_empty() {
        ctx.reply(
            Response::new_user_reply(
                &author,
                "você não tem nenhuma habilidade conhecida para aprender! Continue estudando (**/estudar**) e enfrentando oponentes para descobrir habilidades novas.",
            )
            .set_ephemeral()
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    }

    let summary = LearnSessionSummary::default();
    let (panel, skill_choices, has_affordable) =
        build_learn_panel(&author, &character, None, &summary);
    let panel_msg = ctx.send(panel).await?;

    if !has_affordable {
        return Ok(());
    }

    tokio::spawn(async move {
        let _session = session_guard;
        if let Err(err) = run_learn_session(ctx, author, panel_msg, skill_choices, summary).await {
            tracing::warn!(error = %err, "Failed to handle learn session");
        }
    });

    Ok(())
}

async fn run_learn_session(
    mut ctx: CommandContext,
    author: User,
    panel_msg: Message,
    mut skill_choices: SkillChoiceList,
    mut summary: LearnSessionSummary,
) -> anyhow::Result<()> {
    let author_id = author.id;
    let mut panel_owner_ctx = ctx.clone();
    let mut is_initial_reply = true;

    loop {
        let Ok(Some(component)) = ctx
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
            let (name, rem_ap, max_ap, rem_kp) = if let Ok(Some(ch)) = ctx
                .db()
                .characters()
                .get_by_user(&author_id.to_string())
                .await
            {
                (
                    ch.name,
                    ch.action_points,
                    ch.max_action_points,
                    ch.knowledge_points,
                )
            } else {
                (author.name.clone(), 0, 10, 0)
            };
            let resp = build_learn_summary_response(
                &author,
                &name,
                LearnEndReason::InactivityTimeout,
                rem_ap,
                max_ap,
                rem_kp,
                &summary,
                None,
            );
            panel_owner_ctx
                .update_panel_message(&panel_msg, is_initial_reply, resp)
                .await
                .ok();
            break;
        };

        let data = component.parse_message_component_data()?;
        let mut int_ctx = CommandContext::from_with_interaction(&ctx, Box::new(component));

        let Some(click_lock) =
            acquire_component_action_lock(&mut int_ctx, &author, "aprender").await?
        else {
            continue;
        };

        let Some(mut character) = int_ctx
            .db()
            .characters()
            .get_by_user(&author_id.to_string())
            .await?
        else {
            drop(click_lock);
            break;
        };

        if !character.alive || character.check_for_death().is_some() {
            let resp = build_learn_summary_response(
                &author,
                &character.name,
                LearnEndReason::CharacterDied,
                character.action_points,
                character.max_action_points,
                character.knowledge_points,
                &summary,
                Some("💀 Seu personagem morreu e a sessão foi encerrada."),
            );
            int_ctx.update_message(resp).await.ok();
            drop(click_lock);
            break;
        }

        if data.custom_id == END_LEARN_ID {
            let resp = build_learn_summary_response(
                &author,
                &character.name,
                LearnEndReason::UserEnded,
                character.action_points,
                character.max_action_points,
                character.knowledge_points,
                &summary,
                None,
            );
            int_ctx.update_message(resp).await.ok();
            drop(click_lock);
            break;
        }

        let Some((_, skill_kind, skill_name)) = skill_choices
            .iter()
            .find(|(identifier, _, _)| *identifier == data.custom_id)
            .cloned()
        else {
            drop(click_lock);
            continue;
        };

        if !character.learnable_skills.contains(&skill_kind)
            || character.learned_skills.contains(&skill_kind)
        {
            int_ctx
                .reply(
                    Response::new_user_reply(
                        &author,
                        "você já aprendeu essa habilidade ou ela não está mais disponível!",
                    )
                    .add_emoji_prefix(emojis::ERROR)
                    .set_ephemeral(),
                )
                .await?;
            drop(click_lock);
            continue;
        }

        if character.action_points < 1 {
            let resp = build_learn_summary_response(
                &author,
                &character.name,
                LearnEndReason::OutOfActionPoints,
                0,
                character.max_action_points,
                character.knowledge_points,
                &summary,
                Some("⚠️ Você precisa de 1 ponto de ação para aprender habilidades!"),
            );
            int_ctx.update_message(resp).await.ok();
            drop(click_lock);
            break;
        }

        let cost = skill_kind.knowledge_cost();
        if character.knowledge_points < cost {
            int_ctx
                .reply(
                    Response::new_user_reply(
                        &author,
                        "você não tem pontos de conhecimento suficientes para aprender essa habilidade!",
                    )
                    .add_emoji_prefix(emojis::ERROR)
                    .set_ephemeral(),
                )
                .await?;
            drop(click_lock);
            continue;
        }

        character.action_points -= 1;
        character.knowledge_points -= cost;
        character.learn_skill(skill_kind.clone());

        let auto_equipped = character.learned_skills.len() <= 7;
        if auto_equipped {
            character.equip_skill(skill_kind);
        }

        int_ctx.db().characters().save(character.clone()).await?;
        summary.record_learned(skill_name.clone(), cost, auto_equipped);

        let last_note = if auto_equipped {
            format!(
                "{} Você aprendeu e equipou **{skill_name}** (`-{cost}` conhecimento, `-1 AP`)!",
                emojis::SUCCESS
            )
        } else {
            format!(
                "{} Você aprendeu **{skill_name}** (`-{cost}` conhecimento, `-1 AP`)! Use **/habilidade equipar** para equipá-la.",
                emojis::SUCCESS
            )
        };

        if character.learnable_skills.is_empty() {
            let resp = build_learn_summary_response(
                &author,
                &character.name,
                LearnEndReason::NoMoreSkills,
                character.action_points,
                character.max_action_points,
                character.knowledge_points,
                &summary,
                Some(&last_note),
            );
            int_ctx.update_message(resp).await?;
            drop(click_lock);
            break;
        }

        if character.action_points < 1 {
            let resp = build_learn_summary_response(
                &author,
                &character.name,
                LearnEndReason::OutOfActionPoints,
                0,
                character.max_action_points,
                character.knowledge_points,
                &summary,
                Some(&last_note),
            );
            int_ctx.update_message(resp).await?;
            drop(click_lock);
            break;
        }

        let (next_panel, next_choices, has_affordable) =
            build_learn_panel(&author, &character, Some(&last_note), &summary);
        if !has_affordable {
            let resp = build_learn_summary_response(
                &author,
                &character.name,
                LearnEndReason::NotEnoughKnowledge,
                character.action_points,
                character.max_action_points,
                character.knowledge_points,
                &summary,
                Some(&last_note),
            );
            int_ctx.update_message(resp).await?;
            drop(click_lock);
            break;
        }

        int_ctx.update_message(next_panel).await?;
        skill_choices = next_choices;
        ctx = int_ctx.clone();
        panel_owner_ctx = int_ctx;
        is_initial_reply = true;
        drop(click_lock);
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
            global_name: Some("Scholar".to_string()),
            id: Id::new(88),
            locale: None,
            mfa_enabled: None,
            name: "scholar".to_string(),
            premium_type: None,
            public_flags: None,
            system: None,
            verified: None,
        }
    }

    #[test]
    fn test_learn_session_summary_tracks_skills_and_builds_embed() {
        let mut summary = LearnSessionSummary::default();
        summary.record_learned("Corte Etéreo".to_string(), 2, true);
        summary.record_learned("Chama Arcana".to_string(), 3, false);

        assert_eq!(summary.ap_spent, 2);
        assert_eq!(summary.knowledge_spent, 5);
        assert_eq!(summary.learned.len(), 2);

        let embed = summary
            .build_summary_embed(
                &dummy_user(),
                "Kael",
                LearnEndReason::UserEnded,
                8,
                10,
                1,
                Some("Última habilidade aprendida"),
            )
            .build();
        let field = embed
            .fields
            .iter()
            .find(|f| f.name == "✨ Habilidades Aprendidas")
            .expect("learned skills field should be present");
        assert!(field.value.contains("Corte Etéreo"));
        assert!(field.value.contains("equipada"));
        assert!(field.value.contains("Chama Arcana"));
    }
}
