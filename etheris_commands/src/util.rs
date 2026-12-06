use std::{collections::HashSet, sync::Mutex, time::Duration};

use etheris_data::emojis;
use etheris_discord::{
    twilight_model::{
        id::{marker::UserMarker, Id},
        user::User,
    },
    ButtonBuilder,
};
use etheris_framework::{format_busy_command_message, CommandContext, Response, UserCommandGuard};
use once_cell::sync::Lazy;

pub const SESSION_INACTIVITY_TIMEOUT: Duration = Duration::from_secs(180);

type ActiveSessionSet = HashSet<(&'static str, Id<UserMarker>)>;

static ACTIVE_SESSIONS: Lazy<Mutex<ActiveSessionSet>> = Lazy::new(|| Mutex::new(HashSet::new()));

#[derive(Debug)]
pub struct ActiveSessionGuard {
    kind: &'static str,
    user_id: Id<UserMarker>,
}

impl Drop for ActiveSessionGuard {
    fn drop(&mut self) {
        let mut sessions = ACTIVE_SESSIONS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        sessions.remove(&(self.kind, self.user_id));
    }
}

pub fn try_acquire_session(
    kind: &'static str,
    user_id: Id<UserMarker>,
) -> Option<ActiveSessionGuard> {
    let mut sessions = ACTIVE_SESSIONS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if sessions.insert((kind, user_id)) {
        Some(ActiveSessionGuard { kind, user_id })
    } else {
        None
    }
}

pub fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }

    let take_len = max_chars.saturating_sub(3);
    let mut out: String = text.chars().take(take_len).collect();
    out.push_str("...");
    out
}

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

    #[test]
    fn test_try_acquire_session_blocks_duplicates_and_releases_on_drop() {
        let user_a = Id::new(9001);
        let user_b = Id::new(9002);

        let guard_a1 = try_acquire_session("test_explorar", user_a)
            .expect("first session for user_a should succeed");
        assert!(
            try_acquire_session("test_explorar", user_a).is_none(),
            "duplicate session of same kind for same user must be rejected"
        );

        let guard_a_other = try_acquire_session("test_treinar", user_a)
            .expect("different session kind for same user should succeed");
        let guard_b = try_acquire_session("test_explorar", user_b)
            .expect("same session kind for different user should succeed");

        drop(guard_a1);
        let guard_a2 = try_acquire_session("test_explorar", user_a)
            .expect("session should be re-acquirable after drop");

        drop(guard_a2);
        drop(guard_a_other);
        drop(guard_b);
    }
}
