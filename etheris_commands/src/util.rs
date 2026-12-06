use std::time::Duration;

use etheris_data::emojis;
use etheris_discord::{twilight_model::user::User, ButtonBuilder};
use etheris_framework::{format_busy_command_message, CommandContext, Response, UserCommandGuard};

pub fn format_duration(date: chrono::Duration) -> String {
    let mut string = String::with_capacity(64);

    if date.num_days() > 0 {
        string.push_str(&format!("{} dias, ", date.num_days()));
    }

    if date.num_hours() > 0 {
        string.push_str(&format!("{} horas, ", date.num_hours()));
    }

    string.push_str(&format!(
        "{} minutos e {} segundos",
        date.num_minutes() % 60,
        date.num_seconds() % 60
    ));

    string
}

pub fn has_enabled_button(buttons: &[ButtonBuilder]) -> bool {
    buttons.iter().any(|b| !b.data.disabled)
}

pub async fn acquire_component_action_lock(
    ctx: &mut CommandContext,
    author: &User,
    command_label: &str,
) -> anyhow::Result<Option<UserCommandGuard>> {
    if ctx.client.is_user_fighting(author.id).await {
        ctx.reply(
            Response::new_user_reply(author, "termine sua batalha antes de usar um comando!")
                .add_emoji_prefix(emojis::ERROR)
                .set_ephemeral(),
        )
        .await?;
        return Ok(None);
    }

    let guard = match ctx
        .client
        .try_lock_user_for_timeout(author.id, command_label, Duration::from_millis(1500))
        .await
    {
        Ok(guard) => guard,
        Err(active) => {
            tracing::warn!(
                user_id = %author.id,
                command = command_label,
                active_command = ?active,
                "Rejected component action because user already has an active command lock"
            );
            ctx.reply(
                Response::new_user_reply(author, format_busy_command_message(active.as_deref()))
                    .add_emoji_prefix(emojis::ERROR)
                    .set_ephemeral(),
            )
            .await?;
            return Ok(None);
        }
    };

    if ctx.client.is_user_fighting(author.id).await {
        ctx.reply(
            Response::new_user_reply(author, "termine sua batalha antes de usar um comando!")
                .add_emoji_prefix(emojis::ERROR)
                .set_ephemeral(),
        )
        .await?;
        return Ok(None);
    }

    Ok(Some(guard))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_enabled_button() {
        assert!(!has_enabled_button(&[]));
        assert!(!has_enabled_button(&[
            ButtonBuilder::new().set_custom_id("a").set_disabled(true),
            ButtonBuilder::new().set_custom_id("b").set_disabled(true),
        ]));
        assert!(has_enabled_button(&[
            ButtonBuilder::new().set_custom_id("a").set_disabled(true),
            ButtonBuilder::new().set_custom_id("b").set_disabled(false),
        ]));
    }
}
