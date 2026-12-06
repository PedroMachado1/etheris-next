use etheris_rpg::events::{ControllerFlag, EventController};

use crate::prelude::*;

#[command("Explore sua região em busca de itens, inimigos ou outras coisas!")]
#[name("explorar")]
#[character_required(true)]
pub async fn explore(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let author_id = author.id;
    let character = parse_user_character!(ctx, author);

    let Some(session_guard) = crate::util::try_acquire_session("explorar", author_id) else {
        ctx.send(
            Response::new_user_reply(&author, "você já está explorando! Finalize sua exploração antes de usar esse comando novamente.")
                .add_emoji_prefix(emojis::ERROR)
                .set_ephemeral(),
        )
        .await?;
        return Ok(());
    };

    if character.action_points < 1 {
        ctx.send(
            Response::new_user_reply(
                &author,
                "você precisa de **1 ponto de ação** para explorar! Veja quando seus pontos de ações recarregam em **/perfil**.\n❓ **Dica**: estudar (`/estudar`) faz seus pontos de ação aumentarem e recarregarem mais rápido!"
            )
                .add_emoji_prefix(emojis::ERROR)
                .set_ephemeral(),
        )
        .await?;
        return Ok(());
    }

    verify_user_cooldown!(ctx, author, "EXPLORE");
    ctx.db()
        .cooldowns()
        .create_cooldown(
            author.id,
            "EXPLORE",
            chrono::Duration::try_seconds(4).unwrap(),
        )
        .await?;

    let mut event_controller = EventController::new(author.clone(), ctx.clone(), Vec::new());
    event_controller.flags.insert(ControllerFlag::EXPLORING);

    let Some(handle) = event_controller.start_exploration_session().await? else {
        ctx.send(Response::new_user_reply(
            &author,
            "você não conseguiu encontrar nenhum evento! Tente viajar para outro lugar para encontrar mais coisas interessantes.",
        ))
        .await?;
        return Ok(());
    };

    tokio::spawn(async move {
        let _session = session_guard;
        if let Err(err) = event_controller.run_exploration_session(handle).await {
            tracing::warn!(
                user_id = %author_id,
                error = %err,
                "Failed to handle exploration session"
            );
        }
    });

    Ok(())
}
