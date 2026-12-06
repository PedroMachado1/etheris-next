use etheris_discord::twilight_model::{
    channel::{message::component::ButtonStyle, Message},
    user::User,
};
use etheris_framework::{util::make_multiple_rows, watcher::WatcherOptions};
use rand::{rngs::StdRng, Rng, SeedableRng};

use crate::{
    prelude::*,
    util::{
        acquire_component_action_lock, truncate_chars, try_acquire_session,
        SESSION_INACTIVITY_TIMEOUT,
    },
};

const TRAIN_STRENGTH_ID: &str = "strength";
const TRAIN_HEALTH_ID: &str = "health";
const TRAIN_END_ID: &str = "end_train";
const XP_REQUIRED_TO_LEVELUP: u32 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainEndReason {
    UserEnded,
    OutOfActionPoints,
    CharacterDied,
    InactivityTimeout,
}

impl TrainEndReason {
    fn label(self) -> &'static str {
        match self {
            Self::UserEnded => "Encerrado pelo jogador",
            Self::OutOfActionPoints => "Pontos de Ação esgotados",
            Self::CharacterDied => "Personagem morreu",
            Self::InactivityTimeout => "Tempo esgotado por inatividade",
        }
    }

    fn color(self) -> Color {
        match self {
            Self::UserEnded => Color::LIGHT_CYAN,
            Self::OutOfActionPoints => Color::YELLOW,
            Self::CharacterDied => Color::RED,
            Self::InactivityTimeout => Color::ORANGE,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrainSessionSummary {
    pub sessions: usize,
    pub strength_sessions: usize,
    pub health_sessions: usize,
    pub strength_xp: u32,
    pub health_xp: u32,
    pub strength_levels: u32,
    pub health_levels: u32,
    pub ap_spent: u32,
}

impl TrainSessionSummary {
    pub fn record_strength(&mut self, xp: u32, levels: u32) {
        self.sessions += 1;
        self.strength_sessions += 1;
        self.strength_xp += xp;
        self.strength_levels += levels;
        self.ap_spent += 1;
    }

    pub fn record_health(&mut self, xp: u32, levels: u32) {
        self.sessions += 1;
        self.health_sessions += 1;
        self.health_xp += xp;
        self.health_levels += levels;
        self.ap_spent += 1;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_summary_embed(
        &self,
        user: &User,
        character_name: &str,
        reason: TrainEndReason,
        remaining_ap: u32,
        max_ap: u32,
        final_note: Option<&str>,
    ) -> EmbedBuilder {
        let mut lines = Vec::new();
        if let Some(note) = final_note.filter(|s| !s.trim().is_empty()) {
            lines.push(note.trim().to_string());
            lines.push(String::new());
        }
        lines.push(format!("**Motivo:** {}", reason.label()));
        lines.push(format!("**Treinos realizados:** `{}`", self.sessions));
        lines.push(format!(
            "**AP:** `-{}` gasto(s) · `{}/{}` restante(s)",
            self.ap_spent, remaining_ap, max_ap
        ));

        let mut embed = EmbedBuilder::new_common()
            .set_color(reason.color())
            .set_author(EmbedAuthor {
                name: format!("🏋️ Resumo do Treinamento — {character_name}"),
                icon_url: Some(user.avatar_url()),
            })
            .set_description(truncate_chars(&lines.join("\n"), 3800));

        if self.strength_sessions > 0 {
            embed = embed.add_inlined_field(
                "💪 Força",
                format!(
                    "Sessões: `{}`\nXP ganho: `+{}`\nNíveis ganhos: `+{}`",
                    self.strength_sessions, self.strength_xp, self.strength_levels
                ),
            );
        }

        if self.health_sessions > 0 {
            embed = embed.add_inlined_field(
                "❤️ Vida",
                format!(
                    "Sessões: `{}`\nXP ganho: `+{}`\nNíveis ganhos: `+{}`",
                    self.health_sessions, self.health_xp, self.health_levels
                ),
            );
        }

        embed.add_footer_text("Use /treinar para iniciar uma nova sessão")
    }
}

fn random_xp_amount(level: u32) -> u32 {
    match level {
        0..=3 => StdRng::from_entropy().gen_range(50..=70),
        4..=10 => StdRng::from_entropy().gen_range(20..=45),
        _ => StdRng::from_entropy().gen_range(10..=30),
    }
}

pub fn apply_strength_training(character: &mut CharacterModel) -> (String, u32, u32) {
    let xp = random_xp_amount(character.stats.strength_level);
    character.strength_xp += xp;

    let levels_upgraded = character.strength_xp / XP_REQUIRED_TO_LEVELUP;
    let new_xp = character.strength_xp % XP_REQUIRED_TO_LEVELUP;

    character.strength_xp = new_xp;
    character.stats.strength_level += levels_upgraded;

    let mut messages: Vec<String> = Vec::with_capacity(2);
    let first_message = match character.stats.strength_level - levels_upgraded {
        0..=2 => format!("💪 Você fez alguns exercícios leves e recebeu **{xp} XP** em força!"),
        3..=6 => format!("💪 Você fez vários exercícios leves e recebeu **{xp} XP** em força!"),
        7..=10 => format!("💪 Você se dedicou a treinos moderados e ganhou **{xp} XP** em força!"),
        11..=15 => format!("💪 Você intensificou seus treinos e ganhou **{xp} XP** em força!"),
        16..=20 => {
            format!("💪 Você se dedicou a levantamento de peso e ganhou **{xp} XP** em força!")
        }
        21..=30 => format!(
            "💪 Você se tornou uma verdadeira força da natureza e ganhou **{xp} XP** em força!"
        ),
        31..=40 => format!(
            "💪 Seu poder é lendário entre os guerreiros e ganhou **{xp} XP** em força!"
        ),
        41..=50 => format!("💪 Sua força é comparável a de um titã e ganhou **{xp} XP** em força!"),
        51..=60 => {
            format!("💪 Você é uma verdadeira força inabalável e ganhou **{xp} XP** em força!")
        }
        61..=70 => format!(
            "💪 Você transcendeu os limites da força mortal e ganhou **{xp} XP** em força!"
        ),
        71..=80 => {
            format!("💪 Você alcançou um nível divino de força e ganhou **{xp} XP** em força!")
        }
        _ => format!(
            "💪 Você se tornou uma lenda viva, uma verdadeira força da natureza, e ganhou **{xp} XP** em força!"
        ),
    };
    messages.push(first_message);

    if levels_upgraded > 0 {
        let levelup_message = match character.stats.strength_level {
            0..=2 => {
                "Você sentiu que seus músculos estão mais rígidos e fortes. Sua força aumentou!"
            }
            3..=6 => "Você notou que seu corpo está maior e mais resistente. Sua força aumentou!",
            7..=10 => "O que antes era pesado agora está mais leve para você. Sua força aumentou!",
            11..=15 => {
                "Sua capacidade física agora está muito além do que você podia prever no passado. Sua força aumentou!"
            }
            16..=20 => "Seus músculos se tornaram densos como pedra. Sua força aumentou!",
            21..=30 => "Você se tornou uma verdadeira força da natureza. Sua força aumentou!",
            31..=40 => "Seus músculos são como montanhas intransponíveis. Sua força aumentou!",
            41..=50 => "Sua força é comparável à dos lendários heróis da mitologia. Sua força aumentou!",
            51..=60 => "Você alcançou um nível de força que poucos podem igualar. Sua força aumentou!",
            61..=70 => "Você transcendeu os limites da força mortal. Sua força aumentou!",
            71..=80 => "Seu poder rivaliza com os maiores guerreiros da história. Sua força aumentou!",
            _ => {
                "A sua força é tão grande que sua mera presença inspira respeito e temor. Sua força aumentou!"
            }
        };
        messages.push(levelup_message.to_string());
    }

    (messages.join("\n"), xp, levels_upgraded)
}

pub fn apply_health_training(character: &mut CharacterModel) -> (String, u32, u32) {
    let xp = random_xp_amount(character.stats.health_level);
    character.health_xp += xp;

    let levels_upgraded = character.health_xp / XP_REQUIRED_TO_LEVELUP;
    let new_xp = character.health_xp % XP_REQUIRED_TO_LEVELUP;

    character.health_xp = new_xp;
    character.stats.health_level += levels_upgraded;
    character.stats.resistance.max += (levels_upgraded * 12) as i32;
    character.stats.resistance.value += (levels_upgraded * 12) as i32;
    character.stats.vitality.max += (levels_upgraded * 8) as i32;
    character.stats.vitality.value += (levels_upgraded * 8) as i32;

    let mut messages: Vec<String> = Vec::with_capacity(2);
    let first_message = match character.stats.health_level - levels_upgraded {
        0..=2 => format!("❤️ Você fez alguns exercícios leves e recebeu **{xp} XP** em vida!"),
        3..=5 => format!("❤️ Você fez vários exercícios leves e recebeu **{xp} XP** em vida!"),
        6..=8 => format!("❤️ Você praticou yoga e meditação, ganhando **{xp} XP** em saúde!"),
        9..=11 => format!(
            "❤️ Você correu maratonas, melhorando sua resistência e ganhando **{xp} XP** em vida!"
        ),
        12..=15 => {
            format!("❤️ Você fez uma rotina intensa de cardio e ganhou **{xp} XP** em saúde!")
        }
        16..=18 => format!(
            "❤️ Você levantou pesos pesados, fortalecendo seus músculos e ganhando **{xp} XP** em vida!"
        ),
        19..=22 => format!("❤️ Você treinou intensamente, ganhando **{xp} XP** em saúde!"),
        23..=26 => format!(
            "❤️ Você fez um treino de resistência incrível, aumentando sua resistência e ganhando **{xp} XP** em vida!"
        ),
        27..=30 => format!(
            "❤️ Você superou seus limites e fez um treino extremamente intenso, ganhando **{xp} XP** em saúde!"
        ),
        31..=35 => format!(
            "❤️ Você alcançou um novo patamar de condicionamento físico, ganhando **{xp} XP** em vida!"
        ),
        36..=40 => format!(
            "❤️ Seu treinamento excepcional elevou sua saúde para novas alturas, concedendo **{xp} XP**!"
        ),
        41..=45 => {
            format!("❤️ Você se tornou uma máquina de exercícios, ganhando **{xp} XP** em vida!")
        }
        46..=50 => {
            format!("❤️ Sua dedicação aos treinos é incomparável, ganhando **{xp} XP** em saúde!")
        }
        51..=60 => format!(
            "❤️ Você é um verdadeiro atleta, ganhando **{xp} XP** em vida por cada treino!"
        ),
        61..=70 => format!(
            "❤️ Seu comprometimento com a saúde é inspirador, ganhando **{xp} XP** em saúde a cada esforço!"
        ),
        71..=80 => format!(
            "❤️ Você transcendeu os limites do corpo humano, ganhando **{xp} XP** em vida por cada movimento!"
        ),
        81..=90 => format!(
            "❤️ Você é uma força da natureza, ganhando **{xp} XP** em saúde por cada respiração!"
        ),
        91..=100 => format!(
            "❤️ Seu domínio sobre o corpo é lendário, ganhando **{xp} XP** em vida por cada desafio superado!"
        ),
        _ => format!(
            "❤️ Você alcançou um estado de perfeição física, ganhando **{xp} XP** em saúde por cada ação!"
        ),
    };
    messages.push(first_message);

    if levels_upgraded > 0 {
        let levelup_message = match character.stats.health_level {
            0..=2 => {
                "Você sentiu que seu corpo não está tão frágil quanto antes. Sua vida aumentou!"
            }
            3..=6 => "Você notou que seu corpo agora é mais resistente. Sua vida aumentou!",
            7..=10 => {
                "O que antes te feria muito agora causa apenas ferimentos leves. Sua vida aumentou!"
            }
            11..=15 => {
                "Sua resistência ultrapassou suas expectativas anteriores. Sua vida aumentou!"
            }
            16..=20 => "Você se tornou mais robusto e resistente a danos. Sua vida aumentou!",
            21..=30 => "Agora precisa de muita força para te parar. Sua vida aumentou!",
            31..=40 => "Você se tornou uma muralha de resistência. Sua vida aumentou!",
            41..=50 => "Seu corpo se transformou em uma fortaleza inabalável. Sua vida aumentou!",
            51..=60 => "Você é uma verdadeira fortaleza ambulante. Sua vida aumentou!",
            61..=70 => "Sua resistência é lendária entre os guerreiros. Sua vida aumentou!",
            71..=80 => "Os deuses invejam sua durabilidade. Sua vida aumentou!",
            81..=90 => "Você transcendeu os limites da mortalidade. Sua vida aumentou!",
            91..=100 => {
                "Você atingiu um nível quase inatingível de resistência. Sua vida aumentou!"
            }
            _ => "Sua resistência é tão grande que desafia até os deuses. Sua vida aumentou!",
        };
        messages.push(levelup_message.to_string());
    }

    (messages.join("\n"), xp, levels_upgraded)
}

fn build_train_buttons(can_train: bool) -> Vec<ButtonBuilder> {
    vec![
        ButtonBuilder::new()
            .set_custom_id(TRAIN_STRENGTH_ID)
            .set_label("Força (-1 AP)")
            .set_emoji(Emoji::from_unicode("💪"))
            .set_style(ButtonStyle::Primary)
            .set_disabled(!can_train),
        ButtonBuilder::new()
            .set_custom_id(TRAIN_HEALTH_ID)
            .set_label("Vida (-1 AP)")
            .set_emoji(emojis::VITALITY)
            .set_style(ButtonStyle::Primary)
            .set_disabled(!can_train),
        ButtonBuilder::new()
            .set_custom_id(TRAIN_END_ID)
            .set_label("Encerrar Treino")
            .set_emoji(Emoji::from_unicode("🚪"))
            .set_style(ButtonStyle::Danger),
    ]
}

fn build_train_panel_response(
    user: &User,
    character: &CharacterModel,
    summary: &TrainSessionSummary,
    last_narrative: Option<&str>,
) -> Response {
    let mut desc_lines = Vec::new();
    if let Some(narrative) = last_narrative.filter(|s| !s.trim().is_empty()) {
        desc_lines.push(narrative.trim().to_string());
        desc_lines.push(String::new());
    }

    desc_lines.push(format!(
        "💪 **Força:** Nível `{}` (`{}/100 XP`)",
        character.stats.strength_level, character.strength_xp
    ));
    desc_lines.push(format!(
        "{} **Vida:** Nível `{}` (`{}/100 XP`) · Res `{}/{}` · Vit `{}/{}`",
        emojis::VITALITY,
        character.stats.health_level,
        character.health_xp,
        character.stats.resistance.value,
        character.stats.resistance.max,
        character.stats.vitality.value,
        character.stats.vitality.max
    ));

    if summary.sessions > 0 {
        desc_lines.push(format!(
            "\n**Sessão atual:** `{}` treino(s) · `+{} XP` Força · `+{} XP` Vida · `-{} AP`",
            summary.sessions, summary.strength_xp, summary.health_xp, summary.ap_spent
        ));
    }

    let embed = EmbedBuilder::new_common()
        .set_color(Color::LIGHT_BLUE)
        .set_author(EmbedAuthor {
            name: format!("🏋️ Treinamento — {}", character.name),
            icon_url: Some(user.avatar_url()),
        })
        .set_description(truncate_chars(&desc_lines.join("\n"), 3800))
        .add_footer_text(format!(
            "Custo: 1 AP por treino · AP: {}/{} · Expira em 3 min",
            character.action_points, character.max_action_points
        ));

    Response::new_user_reply(
        user,
        "escolha o que você quer treinar ao custo de **1 ponto de ação**:",
    )
    .add_emoji_prefix("🏋️")
    .add_embed(embed)
    .set_components(make_multiple_rows(build_train_buttons(
        character.action_points >= 1,
    )))
}

fn build_train_summary_response(
    user: &User,
    character_name: &str,
    reason: TrainEndReason,
    remaining_ap: u32,
    max_ap: u32,
    summary: &TrainSessionSummary,
    final_note: Option<&str>,
) -> Response {
    let embed = summary.build_summary_embed(
        user,
        character_name,
        reason,
        remaining_ap,
        max_ap,
        final_note,
    );
    Response::new_user_reply(user, "treinamento encerrado!")
        .add_emoji_prefix("🏋️")
        .add_embed(embed)
        .remove_all_components()
}

#[rustfmt::skip]
#[command("Evolua seu personagem através do esforço físico")]
#[name("treinar")]
#[character_required(true)]
pub async fn train(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let Some(session_guard) = try_acquire_session("treinar", author.id) else {
        ctx.reply(
            Response::new_user_reply(
                &author,
                "você já está em uma sessão de treino ativa! Encerre a sessão atual antes de abrir outra.",
            )
            .add_emoji_prefix(emojis::ERROR)
            .set_ephemeral(),
        )
        .await?;
        return Ok(());
    };

    verify_user_cooldown!(ctx, author, "TRAIN");

    let character = parse_user_character!(ctx, author);
    if character.action_points == 0 {
        ctx.reply(
            Response::new_user_reply(
                &author,
                "você não tem nenhum ponto de ação para treinar! Use **/perfil** para ver quando seus pontos de ações recarregam.",
            )
            .set_ephemeral(),
        )
        .await?;
        return Ok(());
    }

    ctx.db()
        .cooldowns()
        .create_cooldown(author.id, "TRAIN", chrono::Duration::try_minutes(1).unwrap())
        .await?;

    let summary = TrainSessionSummary::default();
    let panel = build_train_panel_response(&author, &character, &summary, None);
    let panel_msg = ctx.send(panel).await?;

    tokio::spawn(async move {
        let _session = session_guard;
        if let Err(err) = run_train_session(ctx, author, panel_msg, summary).await {
            tracing::warn!(error = %err, "Failed to handle train session");
        }
    });

    Ok(())
}

async fn run_train_session(
    mut ctx: CommandContext,
    author: User,
    panel_msg: Message,
    mut summary: TrainSessionSummary,
) -> anyhow::Result<()> {
    let author_id = author.id;
    let mut panel_owner_ctx = ctx.clone();
    let mut is_initial_reply = true;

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
            let (name, rem_ap, max_ap) = if let Ok(Some(ch)) = ctx
                .db()
                .characters()
                .get_by_user(&author_id.to_string())
                .await
            {
                (ch.name, ch.action_points, ch.max_action_points)
            } else {
                (author.name.clone(), 0, 10)
            };
            let resp = build_train_summary_response(
                &author,
                &name,
                TrainEndReason::InactivityTimeout,
                rem_ap,
                max_ap,
                &summary,
                None,
            );
            panel_owner_ctx
                .update_panel_message(&panel_msg, is_initial_reply, resp)
                .await
                .ok();
            break;
        };

        let data = collected.parse_message_component_data()?;
        let mut click_ctx = CommandContext::from_with_interaction(&ctx, collected.into());

        let Some(click_lock) =
            acquire_component_action_lock(&mut click_ctx, &author, "treinar").await?
        else {
            continue;
        };

        let Some(mut character) = click_ctx
            .db()
            .characters()
            .get_by_user(&author_id.to_string())
            .await?
        else {
            drop(click_lock);
            break;
        };

        if !character.alive || character.check_for_death().is_some() {
            let resp = build_train_summary_response(
                &author,
                &character.name,
                TrainEndReason::CharacterDied,
                character.action_points,
                character.max_action_points,
                &summary,
                Some("💀 Seu personagem morreu e o treinamento foi encerrado."),
            );
            click_ctx.update_message(resp).await.ok();
            drop(click_lock);
            break;
        }

        if data.custom_id == TRAIN_END_ID {
            let resp = build_train_summary_response(
                &author,
                &character.name,
                TrainEndReason::UserEnded,
                character.action_points,
                character.max_action_points,
                &summary,
                None,
            );
            click_ctx.update_message(resp).await.ok();
            drop(click_lock);
            break;
        }

        if character.action_points == 0 {
            let resp = build_train_summary_response(
                &author,
                &character.name,
                TrainEndReason::OutOfActionPoints,
                0,
                character.max_action_points,
                &summary,
                Some("⚠️ Você não tem mais Pontos de Ação para treinar."),
            );
            click_ctx.update_message(resp).await.ok();
            drop(click_lock);
            break;
        }

        let narrative = match data.custom_id.as_str() {
            TRAIN_STRENGTH_ID => {
                character.action_points -= 1;
                let (msg, xp, levels) = apply_strength_training(&mut character);
                summary.record_strength(xp, levels);
                msg
            }
            TRAIN_HEALTH_ID => {
                character.action_points -= 1;
                let (msg, xp, levels) = apply_health_training(&mut character);
                summary.record_health(xp, levels);
                msg
            }
            _ => {
                drop(click_lock);
                continue;
            }
        };

        click_ctx.db().characters().save(character.clone()).await?;

        if character.action_points == 0 {
            let resp = build_train_summary_response(
                &author,
                &character.name,
                TrainEndReason::OutOfActionPoints,
                0,
                character.max_action_points,
                &summary,
                Some(&narrative),
            );
            click_ctx.update_message(resp).await?;
            drop(click_lock);
            break;
        }

        let panel = build_train_panel_response(&author, &character, &summary, Some(&narrative));
        click_ctx.update_message(panel).await?;
        ctx = click_ctx.clone();
        panel_owner_ctx = click_ctx;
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
            global_name: Some("Trainer".to_string()),
            id: Id::new(77),
            locale: None,
            mfa_enabled: None,
            name: "trainer".to_string(),
            premium_type: None,
            public_flags: None,
            system: None,
            verified: None,
        }
    }

    #[test]
    fn test_apply_strength_and_health_training_updates_stats_and_summary() {
        let mut character = CharacterModel::new(
            Id::new(1),
            "Kael".into(),
            vec![],
            vec![],
            Default::default(),
        );
        character.strength_xp = 95;
        let initial_str_lvl = character.stats.strength_level;

        let (msg_str, xp_str, lvls_str) = apply_strength_training(&mut character);
        assert!(xp_str > 0);
        assert!(lvls_str >= 1);
        assert_eq!(character.stats.strength_level, initial_str_lvl + lvls_str);
        assert!(msg_str.contains("XP"));

        character.health_xp = 95;
        let initial_hp_lvl = character.stats.health_level;
        let initial_res_max = character.stats.resistance.max;
        let initial_vit_max = character.stats.vitality.max;

        let (msg_hp, xp_hp, lvls_hp) = apply_health_training(&mut character);
        assert!(xp_hp > 0);
        assert!(lvls_hp >= 1);
        assert_eq!(character.stats.health_level, initial_hp_lvl + lvls_hp);
        assert_eq!(
            character.stats.resistance.max,
            initial_res_max + (lvls_hp * 12) as i32
        );
        assert_eq!(
            character.stats.vitality.max,
            initial_vit_max + (lvls_hp * 8) as i32
        );
        assert!(msg_hp.contains("XP"));

        let mut summary = TrainSessionSummary::default();
        summary.record_strength(xp_str, lvls_str);
        summary.record_health(xp_hp, lvls_hp);
        assert_eq!(summary.sessions, 2);
        assert_eq!(summary.ap_spent, 2);

        let embed = summary
            .build_summary_embed(
                &dummy_user(),
                "Kael",
                TrainEndReason::UserEnded,
                8,
                10,
                Some(&msg_hp),
            )
            .build();
        assert!(embed.fields.iter().any(|f| f.name == "💪 Força"));
        assert!(embed.fields.iter().any(|f| f.name == "❤️ Vida"));
    }
}
