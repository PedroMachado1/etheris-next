use bson::{doc, oid::ObjectId, Document};
use etheris_common::calculate_power_level;
use etheris_data::{
    items, personality::Personality, world::regions::WorldRegion, ItemValue, ItemValues, SkillKind,
};
use etheris_discord::twilight_model::id::{marker::UserMarker, Id};
use etheris_util::generate_random_character_appearance;
use mongodb::Collection;
use tokio_stream::StreamExt;

use crate::{character_model::CharacterModel, common::*, EtherisDatabase};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefillOutcome {
    pub applied: bool,
    pub action_points_refilled: bool,
}

fn recalculate_pl(character: &mut CharacterModel) {
    let weighted_skills = {
        let mut weight = 0.0;
        for skill in character.skills.iter() {
            if skill == &SkillKind::Debug {
                continue;
            }

            let cost = skill.knowledge_cost();
            weight += (cost as f64) / 0.2;
        }

        weight / 5.0
    };

    character.pl = calculate_power_level(
        character.stats.vitality.into(),
        character.stats.resistance.into(),
        character.stats.ether.into(),
        character.stats.strength_level,
        character.stats.intelligence_level,
        character.potential,
        weighted_skills,
    );
}

#[allow(unused)]
pub struct CharacterCommands {
    pub collection: Collection<CharacterModel>,
    db: EtherisDatabase,
}

impl CharacterCommands {
    pub const fn new(collection: Collection<CharacterModel>, db: EtherisDatabase) -> Self {
        Self { collection, db }
    }

    pub async fn save(&self, mut character: CharacterModel) -> anyhow::Result<()> {
        recalculate_pl(&mut character);
        character.version = character.version.saturating_add(1);
        self.collection
            .replace_one(query_by_id(character.id), &character, None)
            .await?;
        Ok(())
    }

    pub async fn save_checked(&self, character: &mut CharacterModel) -> anyhow::Result<()> {
        let expected = character.version;
        let mut next = character.clone();
        recalculate_pl(&mut next);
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
                entity: "character",
                id: next.id.to_hex(),
                expected_version: expected,
            }
            .into());
        }

        character.pl = next.pl;
        character.version = next.version;
        Ok(())
    }

    pub async fn apply_refill(
        &self,
        character: &CharacterModel,
        now: DatabaseDateTime,
    ) -> anyhow::Result<RefillOutcome> {
        let filter = doc! {
            "_id": character.id,
            "alive": true,
            "last_refill": bson::to_bson(&character.last_refill)?,
        };

        if character.stats.vitality.value < 1 {
            let result = self
                .collection
                .update_one(
                    filter,
                    doc! {
                        "$set": {
                            "last_refill": bson::to_bson(&now)?,
                        },
                        "$inc": {
                            "version": 1_i64,
                        }
                    },
                    None,
                )
                .await?;

            return Ok(RefillOutcome {
                applied: result.modified_count > 0,
                action_points_refilled: false,
            });
        }

        let needs_ap_refill = character.action_points < character.max_action_points;
        let result = self
            .collection
            .update_one(
                filter,
                doc! {
                    "$set": {
                        "last_refill": bson::to_bson(&now)?,
                        "stats.resistance.value": character.stats.resistance.max,
                        "stats.vitality.value": character.stats.vitality.max,
                        "stats.ether.value": character.stats.ether.max,
                        "action_points": bson::to_bson(&character.max_action_points)?,
                    },
                    "$inc": {
                        "version": 1_i64,
                    }
                },
                None,
            )
            .await?;

        let applied = result.modified_count > 0;
        Ok(RefillOutcome {
            applied,
            action_points_refilled: applied && needs_ap_refill,
        })
    }

    async fn get(&self, query: Document) -> anyhow::Result<Option<CharacterModel>> {
        let model = self.collection.find_one(query, None).await?;
        Ok(model)
    }

    pub async fn get_by_id(&self, id: ObjectId) -> anyhow::Result<Option<CharacterModel>> {
        self.get(query_by_id(id)).await
    }

    pub async fn get_by_user(&self, user_id: &str) -> anyhow::Result<Option<CharacterModel>> {
        let query = doc! {
            "user_id": user_id,
            "alive": true
        };

        self.get(query).await
    }

    pub async fn get_all_refilled_characters(&self) -> anyhow::Result<Vec<CharacterModel>> {
        let now = DatabaseDateTime::now();
        let date = bson::DateTime::from_chrono(now.0);

        let cursor = self
            .collection
            .find(
                doc! {
                    "alive": true,
                    "$expr": {
                        "$lt": [
                            { "$add": ["$last_refill", { "$multiply": ["$refill_minutes", 60 * 1000] }] },
                            date
                        ]
                    }
                },
                None,
            )
            .await?;
        let vec = cursor.collect::<Result<Vec<_>, _>>().await?;

        Ok(vec)
    }

    pub async fn is_user_registered(&self, user_id: Id<UserMarker>) -> anyhow::Result<bool> {
        if let Some(_character) = self.get_by_user(&user_id.to_string()).await? {
            Ok(true)
        } else {
            Ok(false)
        }
    }

    async fn fetch_ranking(
        &self,
        filter: Document,
        sort: Document,
        limit: i64,
    ) -> anyhow::Result<Vec<CharacterModel>> {
        let mut cursor = self
            .collection
            .find(
                filter,
                mongodb::options::FindOptions::builder()
                    .sort(sort)
                    .limit(limit.clamp(1, 50))
                    .build(),
            )
            .await?;

        let mut models = vec![];
        while cursor.advance().await? {
            models.push(cursor.deserialize_current()?);
        }

        Ok(models)
    }

    pub async fn get_orbs_ranking(
        &self,
        region: WorldRegion,
    ) -> anyhow::Result<Vec<CharacterModel>> {
        self.fetch_ranking(
            doc! { "region": bson::to_bson(&region)?, "alive": true },
            doc! { "orbs": -1 },
            10,
        )
        .await
    }

    pub async fn get_pl_ranking(&self, region: WorldRegion) -> anyhow::Result<Vec<CharacterModel>> {
        self.fetch_ranking(
            doc! { "region": bson::to_bson(&region)?, "alive": true },
            doc! { "pl": -1 },
            10,
        )
        .await
    }

    pub async fn get_global_orbs_ranking(&self, limit: i64) -> anyhow::Result<Vec<CharacterModel>> {
        self.fetch_ranking(doc! { "alive": true }, doc! { "orbs": -1 }, limit)
            .await
    }

    pub async fn get_global_pl_ranking(&self, limit: i64) -> anyhow::Result<Vec<CharacterModel>> {
        self.fetch_ranking(doc! { "alive": true }, doc! { "pl": -1 }, limit)
            .await
    }

    pub async fn register_character(
        &self,
        user_id: Id<UserMarker>,
        account_id: Option<ObjectId>,
        generation: u32,
        inherited_recipes: Vec<String>,
        starting_orbs: i64,
        name: String,
        personalities: Vec<Personality>,
        skills: Vec<SkillKind>,
    ) -> anyhow::Result<CharacterModel> {
        let appearance = generate_random_character_appearance();
        let mut character = CharacterModel::new(user_id, name, personalities, vec![], appearance);
        character.account_id = account_id;
        character.generation = generation;
        if starting_orbs > 0 {
            character.add_orbs(starting_orbs);
        }
        for skill in skills {
            character.aknowledge_skill(skill);
        }

        character.add_item(
            items::special::RECIPE_BOOK,
            1,
            Some(ItemValues {
                values: vec![
                    ItemValue::AlternativeName(format!("Livro de Receitas de {}", character.name)),
                    ItemValue::Recipes(inherited_recipes),
                ],
            }),
        );

        character.add_item(items::consumable::SLICE_OF_BREAD, 5, None);

        self.collection.insert_one(character.clone(), None).await?;

        Ok(character)
    }
}
