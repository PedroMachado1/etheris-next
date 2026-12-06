use etheris_database::{
    pvp_model::PvpChallengeStatus,
    session_service::{
        pvp_accept_challenge, pvp_create_challenge, pvp_decline_challenge, SessionError,
    },
};
use etheris_discord::twilight_model::channel::message::component::ButtonStyle;
use etheris_framework::watcher::WatcherOptions;

use crate::{
    battle_session_ui::{run_pve_battle_panel, run_pvp_battle_panel},
    prelude::*,
    util::SESSION_INACTIVITY_TIMEOUT,
};

fn build_pvp_invite_rows(challenge_id: &str) -> Vec<ActionRowBuilder> {
    vec![ActionRowBuilder::new().add_buttons(vec![
        ButtonBuilder::new()
            .set_custom_id(format!("pvp_accept:{challenge_id}"))
            .set_label("Aceitar Duelo")
            .set_emoji(Emoji::from_unicode("⚔️"))
            .set_style(ButtonStyle::Success),
        ButtonBuilder::new()
            .set_custom_id(format!("pvp_decline:{challenge_id}"))
            .set_label("Recusar")
            .set_emoji(Emoji::from_unicode("✖️"))
            .set_style(ButtonStyle::Danger),
    ])]
}

async fn resolve_pvp_users(
    ctx: &CommandContext,
    p1_id_str: &str,
    p2_id_str: &str,
    fallback_author: &User,
) -> (User, User) {
    let parse_uid = |s: &str| s.parse::<u64>().ok().filter(|&v| v > 0).map(Id::new);
    let u1 = match parse_uid(p1_id_str) {
        Some(id) if id == fallback_author.id => fallback_author.clone(),
        Some(id) => ctx
            .client
            .get_user(id)
            .await
            .unwrap_or_else(|_| fallback_author.clone()),
        None => fallback_author.clone(),
    };
    let u2 = match parse_uid(p2_id_str) {
        Some(id) if id == fallback_author.id => fallback_author.clone(),
        Some(id) => ctx
            .client
            .get_user(id)
            .await
            .unwrap_or_else(|_| fallback_author.clone()),
        None => fallback_author.clone(),
    };
    (u1, u2)
}

#[command("Retome sua batalha ativa (Web/Discord) ou desafie alguém em duelo PvP!")]
#[name("batalhar")]
#[character_required(true)]
pub async fn battle(
    mut ctx: CommandContext,
    #[rename("oponente")]
    #[description("O usuário que você quer desafiar (vazio para retomar batalha/PvP ativo)")]
    opponent: Option<User>,
    #[rename("serio")]
    #[description("Se a batalha PvP é séria (Permadeath ativo)")]
    serious_battle: Option<bool>,
    #[rename("aposta")]
    #[description("Orbs apostados no duelo PvP (opcional)")]
    wager_orbs: Option<i64>,
    #[rename("intrusos")]
    #[description("Número máximo de intrusos (reservado)")]
    intruders: Option<i64>,
) -> anyhow::Result<()> {
    let _ = intruders;
    let author = ctx.author().await?;
    let character = parse_user_character!(ctx, author);

    if opponent.is_none() {
        if character.active_battle.is_some() {
            let mut panel_msg = ctx
                .send(
                    Response::new_user_reply(&author, "retomando sua batalha ativa...")
                        .add_emoji_prefix("⚔️"),
                )
                .await?;
            tokio::spawn(async move {
                let mut is_initial = true;
                if let Err(err) = run_pve_battle_panel(
                    &mut ctx,
                    &author,
                    &mut panel_msg,
                    &mut is_initial,
                    Some("⚔️ Combate retomado da sessão MongoDB (Discord ↔ Web)!"),
                )
                .await
                {
                    tracing::warn!(error = %err, "Failed to run resumed battle panel");
                }
            });
            return Ok(());
        }

        let challenges = ctx
            .db()
            .pvp_challenges()
            .list_for_user(&author.id.to_string(), 10)
            .await?;

        if let Some(active) = challenges
            .iter()
            .find(|c| c.status == PvpChallengeStatus::Active && c.battle.is_some())
            .cloned()
        {
            let (p1_user, p2_user) = resolve_pvp_users(
                &ctx,
                &active.challenger_user_id,
                &active.challenged_user_id,
                &author,
            )
            .await;
            let mut panel_msg = ctx
                .send(
                    Response::new_user_reply(&author, "retomando duelo PvP ativo...")
                        .add_emoji_prefix("⚔️"),
                )
                .await?;
            tokio::spawn(async move {
                let mut is_initial = true;
                if let Err(err) = run_pvp_battle_panel(
                    &mut ctx,
                    &p1_user,
                    &p2_user,
                    &active.challenge_id,
                    &mut panel_msg,
                    &mut is_initial,
                )
                .await
                {
                    tracing::warn!(error = %err, "Failed to run resumed PvP panel");
                }
            });
            return Ok(());
        }

        if let Some(pending) = challenges
            .iter()
            .find(|c| {
                c.status == PvpChallengeStatus::Pending
                    && c.challenged_user_id == author.id.to_string()
            })
            .cloned()
        {
            let (p1_user, p2_user) = resolve_pvp_users(
                &ctx,
                &pending.challenger_user_id,
                &pending.challenged_user_id,
                &author,
            )
            .await;
            let cid = pending.challenge_id.clone();
            let mut msg = ctx
                .send(
                    Response::new_user_reply(
                        &author,
                        format!(
                            "você possui um desafio PvP pendente de **{}** (Aposta: `{} ◎`, {}). Deseja aceitar?",
                            pending.challenger_name,
                            pending.wager_orbs,
                            if pending.has_consequences {
                                "💀 Sério"
                            } else {
                                "🛡️ Casual"
                            }
                        ),
                    )
                    .add_emoji_prefix("⚔️")
                    .set_components(build_pvp_invite_rows(&cid)),
                )
                .await?;

            tokio::spawn(async move {
                let target_id = author.id;
                let Ok(Some(collected)) = ctx
                    .watcher
                    .await_single_component(
                        msg.id,
                        move |int| int.author_id() == Some(target_id),
                        WatcherOptions {
                            timeout: SESSION_INACTIVITY_TIMEOUT,
                        },
                    )
                    .await
                else {
                    return;
                };
                let Ok(data) = collected.parse_message_component_data() else {
                    return;
                };
                let mut int_ctx = CommandContext::from_with_interaction(&ctx, Box::new(collected));
                if data.custom_id.starts_with("pvp_accept:") {
                    match pvp_accept_challenge(&int_ctx.db(), &target_id.to_string(), &cid).await {
                        Ok(_) => {
                            let mut is_initial = true;
                            let _ = run_pvp_battle_panel(
                                &mut int_ctx,
                                &p1_user,
                                &p2_user,
                                &cid,
                                &mut msg,
                                &mut is_initial,
                            )
                            .await;
                        }
                        Err(err) => {
                            let _ = int_ctx
                                .update_message(
                                    Response::new_user_reply(&author, format!("{err}"))
                                        .add_emoji_prefix(emojis::ERROR)
                                        .remove_all_components(),
                                )
                                .await;
                        }
                    }
                } else {
                    let _ =
                        pvp_decline_challenge(&int_ctx.db(), &target_id.to_string(), &cid).await;
                    let _ = int_ctx
                        .update_message(
                            Response::new_user_reply(&author, "desafio PvP recusado.")
                                .remove_all_components(),
                        )
                        .await;
                }
            });
            return Ok(());
        }

        ctx.reply(
            Response::new_user_reply(
                &author,
                "você não possui nenhuma batalha ou duelo PvP ativo no momento.\nUse `/caçar`, `/explorar`, `/dungeon`, ou `/batalhar oponente:@usuario` para iniciar!",
            )
            .set_ephemeral(),
        )
        .await?;
        return Ok(());
    }

    let opponent = opponent.unwrap();
    if opponent.id == author.id {
        ctx.send(
            Response::new_user_reply(&author, "você não pode lutar consigo mesmo!")
                .add_emoji_prefix(emojis::ERROR)
                .set_ephemeral(),
        )
        .await?;
        return Ok(());
    }

    if character.active_battle.is_some() {
        ctx.send(
            Response::new_user_reply(
                &author,
                "você já está no meio de um combate PvE! Use `/batalhar` sem oponente para retomá-lo.",
            )
            .add_emoji_prefix(emojis::ERROR)
            .set_ephemeral(),
        )
        .await?;
        return Ok(());
    }

    let _opponent_character = parse_user_character!(ctx, opponent);
    let serious = serious_battle.unwrap_or(false);
    let wager = wager_orbs.unwrap_or(0).max(0);

    let challenge = match pvp_create_challenge(
        &ctx.db(),
        &author.id.to_string(),
        &opponent.id.to_string(),
        wager,
        serious,
    )
    .await
    {
        Ok(c) => c,
        Err(SessionError::Conflict(_)) => {
            pvp_create_challenge(
                &ctx.db(),
                &author.id.to_string(),
                &opponent.id.to_string(),
                wager,
                serious,
            )
            .await?
        }
        Err(err) => {
            ctx.reply(
                Response::new_user_reply(&author, format!("{err}"))
                    .add_emoji_prefix(emojis::ERROR)
                    .set_ephemeral(),
            )
            .await?;
            return Ok(());
        }
    };

    let cid = challenge.challenge_id.clone();
    let wager_txt = if wager > 0 {
        format!("\n💰 **Aposta:** `{wager} ◎`")
    } else {
        String::new()
    };

    let mut invite_msg = ctx
        .send(
            Response::new_user_reply(
                &opponent,
                format!(
                    "**{}** desafiou você para um duelo {}!{wager_txt}\n*(Você pode aceitar aqui ou no Cockpit Web!)*",
                    author.display_name(),
                    if serious {
                        "**sério (Permadeath ativo)**"
                    } else {
                        "casual"
                    }
                ),
            )
            .add_emoji_prefix("⚔️")
            .set_components(build_pvp_invite_rows(&cid)),
        )
        .await?;

    let p1_user = author;
    let p2_user = opponent;
    tokio::spawn(async move {
        let opp_id = p2_user.id;
        let chal_id = p1_user.id;
        let Ok(Some(collected)) = ctx
            .watcher
            .await_single_component(
                invite_msg.id,
                move |int| {
                    int.author_id()
                        .is_some_and(|id| id == opp_id || id == chal_id)
                },
                WatcherOptions {
                    timeout: SESSION_INACTIVITY_TIMEOUT,
                },
            )
            .await
        else {
            return;
        };

        let clicker_id = collected.author_id().unwrap_or(opp_id);
        let Ok(data) = collected.parse_message_component_data() else {
            return;
        };
        let mut int_ctx = CommandContext::from_with_interaction(&ctx, Box::new(collected));

        if data.custom_id.starts_with("pvp_accept:") {
            if clicker_id != opp_id {
                let _ = int_ctx
                    .reply(
                        Response::from_string("Apenas o jogador desafiado pode aceitar o duelo!")
                            .add_emoji_prefix(emojis::ERROR)
                            .set_ephemeral(),
                    )
                    .await;
                return;
            }
            match pvp_accept_challenge(&int_ctx.db(), &opp_id.to_string(), &cid).await {
                Ok(_) => {
                    let mut is_initial = true;
                    if let Err(err) = run_pvp_battle_panel(
                        &mut int_ctx,
                        &p1_user,
                        &p2_user,
                        &cid,
                        &mut invite_msg,
                        &mut is_initial,
                    )
                    .await
                    {
                        tracing::warn!(error = %err, "Failed to run PvP panel");
                    }
                }
                Err(err) => {
                    let _ = int_ctx
                        .update_message(
                            Response::new_user_reply(&p2_user, format!("{err}"))
                                .add_emoji_prefix(emojis::ERROR)
                                .remove_all_components(),
                        )
                        .await;
                }
            }
        } else {
            let _ = pvp_decline_challenge(&int_ctx.db(), &clicker_id.to_string(), &cid).await;
            let note = if clicker_id == chal_id {
                "desafio PvP cancelado pelo desafiante."
            } else {
                "desafio PvP recusado."
            };
            let _ = int_ctx
                .update_message(Response::new_user_reply(&p2_user, note).remove_all_components())
                .await;
        }
    });

    Ok(())
}
