mod command_handler;
mod event_handler;

use std::{sync::Arc, time::Duration};

pub use event_handler::EventHandler;

use etheris_common::config::RuntimeConfig;
use etheris_database::{common::DatabaseDateTime, EtherisDatabase};
use etheris_discord::{
    twilight_gateway::{
        stream::{self, ShardEventStream},
        CloseFrame, Config, Intents,
    },
    twilight_model::id::{marker::UserMarker, Id},
};

use etheris_framework::{watcher::Watcher, EtherisClient};
use tokio::sync::watch;
use tokio_stream::StreamExt;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenv::dotenv();

    let runtime_config = Arc::new(RuntimeConfig::from_env()?);

    let env_filter = tracing_subscriber::EnvFilter::try_new(&runtime_config.rust_log)
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(env_filter).init();

    tracing::info!(
        debug = runtime_config.debug,
        database = %runtime_config.database_name,
        "Starting Etheris Next"
    );

    let intents = Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT;
    let config = Config::new(runtime_config.discord_token.clone(), intents);

    let database = Arc::new(
        EtherisDatabase::connect(&runtime_config.database_uri, &runtime_config.database_name)
            .await?,
    );

    database.setup().await?;

    let client = Arc::new(EtherisClient::new(runtime_config.discord_token.clone()));
    let watcher = Arc::new(Watcher::new());

    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);

    let signal_tx = shutdown_tx.clone();
    tokio::spawn(async move {
        shutdown_signal().await;
        let _ = signal_tx.send(true);
    });

    let db = database.clone();
    let client_clone = client.clone();
    let mut refill_shutdown = shutdown_tx.subscribe();
    let refill_handle = tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = refill_shutdown.changed() => {
                    tracing::info!("Refill loop stopped");
                    break;
                }
                _ = tokio::time::sleep(Duration::from_secs(15)) => {}
            }

            let characters = match db.characters().get_all_refilled_characters().await {
                Ok(characters) => characters,
                Err(err) => {
                    tracing::error!(error = %err, "Failed to fetch refilled characters");
                    continue;
                }
            };

            for mut character in characters {
                let user_id = Id::new(character.user_id.parse::<u64>().unwrap_or(12345678));

                character.last_refill = DatabaseDateTime::now();
                if character.stats.vitality.value < 1 {
                    if let Err(err) = db.characters().save(character.clone()).await {
                        tracing::warn!(character_id = %character.id, error = %err, "Failed to save refill timestamp for dead character");
                    }
                    continue;
                }

                character.stats.resistance.value = character.stats.resistance.max;
                character.stats.vitality.value = character.stats.vitality.max;
                character.stats.ether.value = character.stats.ether.max;
                if character.action_points < character.max_action_points {
                    character.action_points = character.max_action_points;
                    if character.settings.is_notifications_enabled {
                        if let Err(err) = send_notification(&client_clone, user_id).await {
                            tracing::warn!(user_id = %user_id, error = %err, "Failed to send AP refill DM notification");
                        }
                    }
                }
                if let Err(err) = db.characters().save(character.clone()).await {
                    tracing::warn!(character_id = %character.id, error = %err, "Failed to save refilled character");
                }
            }
        }
    });

    // Load a single shard
    let mut shards =
        stream::create_range(0..1, 1, config, |_, builder| builder.build()).collect::<Vec<_>>();
    let shard_senders: Vec<_> = shards.iter().map(|s| s.sender()).collect();

    let mut stream = ShardEventStream::new(shards.iter_mut());

    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                tracing::info!("Shutdown signal received; closing Discord shards");
                for sender in &shard_senders {
                    if let Err(err) = sender.close(CloseFrame::NORMAL) {
                        tracing::warn!(error = %err, "Failed to close Discord shard gracefully");
                    }
                }
                break;
            }
            maybe_event = stream.next() => {
                let Some((_shard, event)) = maybe_event else {
                    tracing::warn!("Discord shard stream ended unexpectedly");
                    break;
                };

                let event = match event {
                    Ok(event) => event,
                    Err(source) => {
                        let is_fatal = source.is_fatal();
                        tracing::error!(error = ?source, fatal = is_fatal, "Shard event stream error");
                        if is_fatal {
                            let _ = shutdown_tx.send(true);
                            break;
                        }

                        continue;
                    }
                };

                let event_handler = EventHandler::new(
                    client.clone(),
                    watcher.clone(),
                    database.clone(),
                    runtime_config.clone(),
                );
                tokio::spawn(event_handler.handle(event));
            }
        }
    }

    drop(stream);
    if tokio::time::timeout(Duration::from_secs(5), refill_handle)
        .await
        .is_err()
    {
        tracing::warn!("Timed out waiting for refill loop to finish");
    }

    tracing::info!("Etheris Next shut down cleanly");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(err) = tokio::signal::ctrl_c().await {
            tracing::error!(error = %err, "Failed to install Ctrl+C signal handler");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(err) => {
                tracing::error!(error = %err, "Failed to install SIGTERM handler");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            tracing::info!("Received Ctrl+C signal");
        }
        _ = terminate => {
            tracing::info!("Received SIGTERM signal");
        }
    }
}

async fn send_notification(
    client: &Arc<EtherisClient>,
    user_id: Id<UserMarker>,
) -> anyhow::Result<()> {
    let dm_channel = client
        .http
        .create_private_channel(user_id)
        .await?
        .model()
        .await?;
    client
        .http
        .create_message(dm_channel.id)
        .content("Seus pontos de ação recarregaram e seu personagem descansou! Agora você pode **explorar**, **estudar**, **treinar** e muito mais novamente.")?
        .await?;

    Ok(())
}
