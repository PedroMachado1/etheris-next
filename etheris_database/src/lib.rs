pub mod account_commands;
pub mod account_model;
pub mod character_commands;
pub mod character_model;
pub mod combat_v2_service;
pub mod common;
pub mod cooldown;
pub mod equipment_service;
pub mod idle_service;
pub mod pvp_model;
pub mod quest_service;
pub mod session_service;

use std::sync::Arc;

use account_commands::AccountCommands;
use account_model::AccountModel;
use anyhow::Context;
use bson::doc;
use character_commands::CharacterCommands;

use character_model::CharacterModel;
use cooldown::{CooldownCommands, CooldownModel};
use etheris_common::config;
use mongodb::{options::IndexOptions, Client, Collection, Database, IndexModel};
use pvp_model::{PvpChallengeModel, PvpCommands};

pub use mongodb::bson;
pub use mongodb::error::Error as MongoDBError;

#[derive(Debug, Clone)]
pub enum DatabaseState {
    Debug,
    Release,
}

impl DatabaseState {
    pub fn default_database_name(&self) -> &'static str {
        match self {
            DatabaseState::Debug => config::DEFAULT_DATABASE_DEBUG,
            DatabaseState::Release => config::DEFAULT_DATABASE_RELEASE,
        }
    }
}

#[derive(Debug, Clone)]
pub struct EtherisDatabase {
    /* MongoDB's Client uses Arc internally */
    client: Client,
    database_name: Arc<String>,
}

impl EtherisDatabase {
    pub async fn connect(
        uri: &str,
        database_name: impl Into<String>,
    ) -> anyhow::Result<EtherisDatabase> {
        let database_name = database_name.into();
        let client = Client::with_uri_str(uri)
            .await
            .context("failed to initialize MongoDB client")?;
        tracing::info!(database = %database_name, "MongoDB client initialized");

        Ok(EtherisDatabase {
            client,
            database_name: Arc::new(database_name),
        })
    }

    pub async fn new(state: DatabaseState) -> anyhow::Result<EtherisDatabase> {
        let uri =
            std::env::var("DATABASE_URI").context("missing DATABASE_URI environment variable")?;
        let override_name = std::env::var("DATABASE_NAME").ok();
        let db_name = config::resolve_database_name(
            matches!(state, DatabaseState::Debug),
            override_name.as_deref(),
        );
        Self::connect(&uri, db_name).await
    }

    pub async fn setup(&self) -> anyhow::Result<()> {
        // COOLDOWN INDEXES
        let cooldowns: Collection<CooldownModel> = self.db().collection("cooldowns");
        cooldowns
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "user_id": 1, "identifier": 1 })
                    .options(IndexOptions::builder().unique(true).build())
                    .build(),
                None,
            )
            .await
            .context("failed to create cooldowns unique index")?;
        cooldowns
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "ends_at": 1 })
                    .options(
                        IndexOptions::builder()
                            .expire_after(std::time::Duration::from_secs(0))
                            .build(),
                    )
                    .build(),
                None,
            )
            .await
            .context("failed to create cooldowns TTL index")?;

        // ACCOUNTS INDEXES
        let accounts: Collection<AccountModel> = self.db().collection("accounts");
        accounts
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "user_id": 1 })
                    .options(IndexOptions::builder().unique(true).build())
                    .build(),
                None,
            )
            .await
            .context("failed to create accounts index")?;

        // CHARACTERS INDEXES
        let characters: Collection<CharacterModel> = self.db().collection("characters");
        characters
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "user_id": 1, "alive": 1 })
                    .build(),
                None,
            )
            .await
            .context("failed to create characters index")?;

        // PVP CHALLENGES INDEXES
        let pvp: Collection<PvpChallengeModel> = self.db().collection("pvp_challenges");
        pvp.create_index(
            IndexModel::builder()
                .keys(doc! { "challenge_id": 1 })
                .options(IndexOptions::builder().unique(true).build())
                .build(),
            None,
        )
        .await
        .context("failed to create pvp_challenges unique index")?;
        pvp.create_index(
            IndexModel::builder()
                .keys(doc! { "challenger_user_id": 1, "status": 1 })
                .build(),
            None,
        )
        .await
        .context("failed to create pvp_challenges challenger index")?;
        pvp.create_index(
            IndexModel::builder()
                .keys(doc! { "challenged_user_id": 1, "status": 1 })
                .build(),
            None,
        )
        .await
        .context("failed to create pvp_challenges challenged index")?;
        pvp.create_index(
            IndexModel::builder()
                .keys(doc! { "expires_at": 1 })
                .options(
                    IndexOptions::builder()
                        .expire_after(std::time::Duration::from_secs(0))
                        .build(),
                )
                .build(),
            None,
        )
        .await
        .context("failed to create pvp_challenges TTL index")?;

        tracing::info!(database = %self.database_name, "Database indexes ensured");
        Ok(())
    }

    pub fn db(&self) -> Database {
        self.client.database(&self.database_name)
    }

    pub fn database_name(&self) -> &str {
        &self.database_name
    }

    pub fn accounts(&self) -> AccountCommands {
        let collection = self.db().collection("accounts");
        AccountCommands::new(collection, self.clone())
    }

    pub fn characters(&self) -> CharacterCommands {
        let collection = self.db().collection("characters");
        CharacterCommands::new(collection, self.clone())
    }

    pub fn cooldowns(&self) -> CooldownCommands {
        let collection = self.db().collection("cooldowns");
        CooldownCommands::new(collection, self.clone())
    }

    pub fn pvp_challenges(&self) -> PvpCommands {
        let collection = self.db().collection("pvp_challenges");
        PvpCommands::new(collection, self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::DatabaseState;

    #[test]
    fn database_state_defaults_to_etheris_next_names() {
        assert_eq!(
            DatabaseState::Debug.default_database_name(),
            "etheris_next_debug"
        );
        assert_eq!(
            DatabaseState::Release.default_database_name(),
            "etheris_next_release"
        );
    }
}
