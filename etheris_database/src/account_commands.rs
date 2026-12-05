use bson::doc;
use etheris_common::Cache;
use etheris_core::{record_character_death, DeathInheritanceReport, FallenCharacterSummary};
use mongodb::Collection;
use once_cell::sync::Lazy;

use crate::{
    account_model::AccountModel, character_model::CharacterModel, common::query_by_id,
    EtherisDatabase,
};

static CACHE_USER_ID: Lazy<Cache<String, AccountModel>> = Lazy::new(|| Cache::new(1000));

#[allow(unused)]
pub struct AccountCommands {
    pub collection: Collection<AccountModel>,
    db: EtherisDatabase,
}

impl AccountCommands {
    pub const fn new(collection: Collection<AccountModel>, db: EtherisDatabase) -> Self {
        Self { collection, db }
    }

    pub async fn get_by_user(&self, user_id: &str) -> anyhow::Result<Option<AccountModel>> {
        if let Some(cached) = CACHE_USER_ID.get_cloned(&user_id.to_string()) {
            return Ok(Some(cached));
        }

        let Some(model) = self
            .collection
            .find_one(doc! { "user_id": user_id }, None)
            .await?
        else {
            return Ok(None);
        };

        CACHE_USER_ID.insert(user_id.to_string(), model.clone());
        Ok(Some(model))
    }

    pub async fn get_or_create_by_user(&self, user_id: &str) -> anyhow::Result<AccountModel> {
        if let Some(existing) = self.get_by_user(user_id).await? {
            return Ok(existing);
        }

        let created = AccountModel::new(user_id.to_string());
        match self.collection.insert_one(created.clone(), None).await {
            Ok(_) => {
                CACHE_USER_ID.insert(user_id.to_string(), created.clone());
                Ok(created)
            }
            Err(err) => {
                if let Some(existing) = self.get_by_user(user_id).await? {
                    Ok(existing)
                } else {
                    Err(err.into())
                }
            }
        }
    }

    pub async fn save(&self, mut account: AccountModel) -> anyhow::Result<()> {
        account.user_id = account.state.user_id.clone();
        CACHE_USER_ID.remove(&account.user_id);
        self.collection
            .replace_one(query_by_id(account.id), &account, None)
            .await?;
        CACHE_USER_ID.insert(account.user_id.clone(), account);
        Ok(())
    }

    pub async fn record_death_for_character(
        &self,
        character: &CharacterModel,
        cause: String,
    ) -> anyhow::Result<DeathInheritanceReport> {
        let mut account = self.get_or_create_by_user(&character.user_id).await?;
        let unlocked_recipes: Vec<String> = character
            .inventory
            .iter()
            .filter(|i| i.identifier == "recipe_book")
            .flat_map(|i| i.values.recipes())
            .collect();

        let summary = FallenCharacterSummary {
            character_id: character.id.to_hex(),
            name: character.name.clone(),
            generation: character.generation,
            power_level: character.pl,
            age: character.age(),
            cause,
            defeated_bosses: character
                .defeated_bosses
                .iter()
                .map(|b| format!("{b:?}"))
                .collect(),
            died_at: character
                .death_info
                .as_ref()
                .map(|d| d.date.0)
                .unwrap_or_else(chrono::Utc::now),
            points_awarded: 0,
        };

        let report = record_character_death(&mut account.state, summary, &unlocked_recipes);
        if !report.already_recorded {
            self.save(account).await?;
        }

        Ok(report)
    }
}
