use bson::doc;
use etheris_core::{record_character_death, DeathInheritanceReport, FallenCharacterSummary};
use mongodb::Collection;

use crate::{
    account_model::AccountModel,
    character_model::CharacterModel,
    common::{query_by_id, ConcurrencyConflictError},
    EtherisDatabase,
};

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
        let model = self
            .collection
            .find_one(doc! { "user_id": user_id }, None)
            .await?;
        Ok(model)
    }

    pub async fn get_or_create_by_user(&self, user_id: &str) -> anyhow::Result<AccountModel> {
        if let Some(existing) = self.get_by_user(user_id).await? {
            return Ok(existing);
        }

        let created = AccountModel::new(user_id.to_string());
        match self.collection.insert_one(created.clone(), None).await {
            Ok(_) => Ok(created),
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
        account.version = account.version.saturating_add(1);
        self.collection
            .replace_one(query_by_id(account.id), &account, None)
            .await?;
        Ok(())
    }

    pub async fn save_checked(&self, account: &mut AccountModel) -> anyhow::Result<()> {
        let expected = account.version;
        let mut next = account.clone();
        next.user_id = next.state.user_id.clone();
        next.version = expected.saturating_add(1);

        let expected_bson = bson::to_bson(&expected)?;
        let filter = if expected == 0 {
            doc! {
                "_id": next.id,
                "$or": [
                    { "version": expected_bson },
                    { "version": { "$exists": false } }
                ]
            }
        } else {
            doc! { "_id": next.id, "version": expected_bson }
        };

        let result = self.collection.replace_one(filter, &next, None).await?;
        if result.matched_count == 0 {
            return Err(ConcurrencyConflictError {
                entity: "account",
                id: next.id.to_hex(),
                expected_version: expected,
            }
            .into());
        }

        *account = next;
        Ok(())
    }

    pub async fn record_death_for_character(
        &self,
        character: &CharacterModel,
        cause: String,
    ) -> anyhow::Result<DeathInheritanceReport> {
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

        for attempt in 0..5 {
            let mut account = self.get_or_create_by_user(&character.user_id).await?;
            let report =
                record_character_death(&mut account.state, summary.clone(), &unlocked_recipes);
            if report.already_recorded {
                return Ok(report);
            }

            match self.save_checked(&mut account).await {
                Ok(()) => return Ok(report),
                Err(err)
                    if attempt < 4 && err.downcast_ref::<ConcurrencyConflictError>().is_some() =>
                {
                    continue;
                }
                Err(err) => return Err(err),
            }
        }

        unreachable!("loop returns on success, idempotent hit, or final attempt")
    }
}
