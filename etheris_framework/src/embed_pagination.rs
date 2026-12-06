use std::time::Duration;

use etheris_common::Pagination;
use etheris_discord::{
    twilight_model::{
        channel::message::{Component, ReactionType},
        id::{marker::UserMarker, Id},
    },
    ActionRowBuilder, ButtonBuilder, EmbedBuilder, InteractionData,
};
use tokio_stream::StreamExt;

use crate::{watcher::WatcherOptions, CommandContext, Response};

#[derive(Clone)]
pub struct EmbedPagination {
    ctx: CommandContext,
    pagination: Pagination<EmbedBuilder>,
    timeout: Duration,
    ephemeral: bool,
    allowed_users: Vec<Id<UserMarker>>,
}

impl EmbedPagination {
    pub fn new(ctx: CommandContext, pages: Vec<EmbedBuilder>) -> Self {
        Self {
            allowed_users: vec![ctx.author_id()],
            ctx,
            pagination: Pagination::new(pages),
            ephemeral: false,
            timeout: Duration::from_secs(300),
        }
    }

    pub fn _stop(&mut self) {
        self.pagination.active = false;
    }

    pub fn set_allowed_users(mut self, allowed_users: Vec<Id<UserMarker>>) -> Self {
        self.allowed_users = allowed_users;
        self
    }

    pub fn set_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn set_ephemeral(mut self) -> Self {
        self.ephemeral = true;
        self
    }

    fn generate_embed(&self) -> EmbedBuilder {
        if self.pagination.pages.is_empty() {
            return self.pagination.get_current_page().clone();
        }

        let embed = self.pagination.get_current_page().clone();

        embed.add_footer_text(format!(
            "Página {} de {}",
            self.pagination.page + 1,
            self.pagination.pages.len()
        ))
    }

    fn generate_components(&self) -> Vec<Component> {
        if self.pagination.pages.len() < 2 {
            return vec![];
        }

        vec![ActionRowBuilder::new()
            .add_button(ButtonBuilder::new().set_custom_id("previous").set_emoji(
                ReactionType::Unicode {
                    name: "◀️".into()
                },
            ))
            .add_button(ButtonBuilder::new().set_custom_id("next").set_emoji(
                ReactionType::Unicode {
                    name: "▶️".into()
                },
            ))
            .build()]
    }

    fn generate_response(&self) -> Response {
        let mut response = Response {
            embeds: Some(vec![self.generate_embed()]),
            components: Some(self.generate_components()),
            ..Default::default()
        };

        if self.ephemeral {
            response = response.set_ephemeral();
        }

        response
    }

    pub fn should_spawn_listener(&self) -> bool {
        self.pagination.pages.len() >= 2
    }

    pub async fn send(&mut self) -> anyhow::Result<()> {
        let message = self.ctx.send(self.generate_response()).await?;
        if !self.should_spawn_listener() {
            return Ok(());
        }

        let mut paginator = self.clone();
        let allowed_users = self.allowed_users.clone();
        let message_id = message.id;

        tokio::spawn(async move {
            let stream = paginator.ctx.watcher.create_component_stream(
                message_id,
                move |interaction| {
                    interaction
                        .author_id()
                        .is_some_and(|id| allowed_users.contains(&id))
                },
                WatcherOptions {
                    timeout: paginator.timeout,
                },
            );
            tokio::pin!(stream);

            while let Some(Ok(collected)) = stream.next().await {
                let Some(InteractionData::MessageComponent(data)) = &collected.data else {
                    break;
                };

                if data.custom_id == "next" {
                    paginator.pagination.goto_next_page();
                } else if data.custom_id == "previous" {
                    paginator.pagination.goto_previous_page();
                }

                if !paginator.pagination.active {
                    break;
                }

                let mut ctx =
                    CommandContext::from_with_interaction(&paginator.ctx, Box::new(collected));
                if let Err(err) = ctx.update_message(paginator.generate_response()).await {
                    tracing::debug!(error = %err, "Failed to update paginated embed message");
                    break;
                }
            }
        });

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use etheris_database::EtherisDatabase;
    use etheris_discord::Interaction;

    use super::*;
    use crate::{watcher::Watcher, EtherisClient};

    async fn make_test_context() -> CommandContext {
        let interaction: Interaction = serde_json::from_str(
            r#"{
                "id": "1",
                "application_id": "2",
                "type": 2,
                "token": "test-token",
                "data": {
                    "id": "4",
                    "name": "tutorial",
                    "type": 1
                },
                "user": {
                    "id": "3",
                    "username": "player",
                    "discriminator": "0001",
                    "bot": false,
                    "avatar": null
                }
            }"#,
        )
        .expect("valid interaction JSON");

        let client = Arc::new(EtherisClient::new("dummy-token".to_string()));
        let watcher = Arc::new(Watcher::new());
        let db = Arc::new(
            EtherisDatabase::connect("mongodb://127.0.0.1:27017", "etheris_test")
                .await
                .expect("lazy mongodb client"),
        );

        CommandContext::new(client, Box::new(interaction), watcher, db, vec![])
    }

    #[tokio::test]
    async fn test_single_or_empty_page_skips_listener_and_components() {
        let ctx = make_test_context().await;

        let empty = EmbedPagination::new(ctx.clone(), vec![]);
        assert!(!empty.should_spawn_listener());
        assert!(empty.generate_components().is_empty());

        let single = EmbedPagination::new(ctx, vec![EmbedBuilder::new_common()]);
        assert!(!single.should_spawn_listener());
        assert!(single.generate_components().is_empty());
    }

    #[tokio::test]
    async fn test_multi_page_spawns_listener_and_renders_navigation_buttons() {
        let ctx = make_test_context().await;
        let multi = EmbedPagination::new(
            ctx,
            vec![EmbedBuilder::new_common(), EmbedBuilder::new_common()],
        );

        assert!(multi.should_spawn_listener());
        let components = multi.generate_components();
        assert_eq!(components.len(), 1);
    }
}
