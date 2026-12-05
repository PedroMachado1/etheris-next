use std::{collections::HashSet, sync::Mutex};

use etheris_rpg::events::{ControllerAction, ControllerFlag, EventController};
use once_cell::sync::Lazy;

use crate::prelude::*;

static USERS_EXPLORING: Lazy<Mutex<HashSet<Id<UserMarker>>>> =
    Lazy::new(|| Mutex::new(HashSet::new()));

#[command("Explore sua região em busca de itens, inimigos ou outras coisas!")]
#[name("explorar")]
#[character_required(true)]
pub async fn explore(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let author_id = author.id;
    let character = parse_user_character!(ctx, author);
    let already_exploring = USERS_EXPLORING
        .lock()
        .map(|set| set.contains(&author_id))
        .unwrap_or(false);
    if already_exploring {
        ctx.send(
            Response::new_user_reply(&author, "você já está explorando! Finalize sua exploração antes de usar esse comando novamente.")
                .add_emoji_prefix(emojis::ERROR)
                .set_ephemeral(),
        )
        .await?;
        return Ok(());
    }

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
    event_controller
        .execute_action(ControllerAction::PickAEvent)
        .await?;

    if let Ok(mut set) = USERS_EXPLORING.lock() {
        set.insert(author_id);
    }

    match event_controller.execute().await {
        Ok(_) => {
            if let Ok(mut set) = USERS_EXPLORING.lock() {
                set.remove(&author_id);
            }

            let mut character = parse_user_character!(ctx, author);
            character.action_points = character.action_points.saturating_sub(1);
            ctx.db().characters().save(character).await?;
        }
        Err(e) => {
            if let Ok(mut set) = USERS_EXPLORING.lock() {
                set.remove(&author_id);
            }
            return Err(e);
        }
    };

    if event_controller.ticks == 0 {
        ctx.send(Response::new_user_reply(
            &author,
            "você não conseguiu encontrar nenhum evento! Tente viajar para outro lugar para encontrar mais coisas interessantes.",
        ))
        .await?;
    }

    Ok(())
}
