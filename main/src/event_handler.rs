use std::sync::{atomic::Ordering, Arc};

use etheris_common::config::RuntimeConfig;
use etheris_database::EtherisDatabase;
use etheris_discord::{
    twilight_gateway::Event,
    twilight_model::gateway::payload::incoming::{InteractionCreate, Ready},
    InteractionType,
};
use etheris_framework::{watcher::Watcher, EtherisClient};

use crate::command_handler;

pub struct EventHandler {
    client: Arc<EtherisClient>,
    watcher: Arc<Watcher>,
    database: Arc<EtherisDatabase>,
    config: Arc<RuntimeConfig>,
}

impl EventHandler {
    pub fn new(
        client: Arc<EtherisClient>,
        watcher: Arc<Watcher>,
        database: Arc<EtherisDatabase>,
        config: Arc<RuntimeConfig>,
    ) -> Self {
        Self {
            client,
            watcher,
            database,
            config,
        }
    }

    pub async fn handle(self, event: Event) {
        self.watcher.process(&event);

        match event {
            Event::Ready(ready) => {
                if self.client.is_ready.load(Ordering::Relaxed) {
                    return;
                }

                let client = self.client.clone();
                let database = self.database.clone();

                if let Err(err) = self.ready(ready).await {
                    tracing::error!(error = %err, "Failed while handling Ready event");
                }
                if let Err(err) = client.init(database).await {
                    tracing::error!(error = %err, "Failed to initialize EtherisClient");
                }
            }
            Event::InteractionCreate(interaction_create) => {
                if let Err(e) = self.interaction_create(interaction_create).await {
                    tracing::error!(error = %e, "Error handling interaction create");
                }
            }
            _ => {}
        };
    }

    pub async fn ready(self, ready: Box<Ready>) -> anyhow::Result<()> {
        let current_user = self.client.current_user().await?;
        tracing::info!(username = %current_user.name, "Bot is ready");

        command_handler::register_commands(
            ready.application.id,
            self.client,
            self.config.debug,
            self.config.debug_guild_id,
        )
        .await?;

        Ok(())
    }

    pub async fn interaction_create(
        self,
        interaction: Box<InteractionCreate>,
    ) -> anyhow::Result<()> {
        if interaction.kind == InteractionType::ApplicationCommand {
            command_handler::execute_command(interaction, self.client, self.watcher, self.database)
                .await?;
        }

        Ok(())
    }
}
