use bson::{doc, oid::ObjectId};
use chrono::Duration;
use etheris_core::ActiveBattleSession;
use etheris_data::world::regions::WorldRegion;
use mongodb::{options::FindOptions, Collection};
use serde::{Deserialize, Serialize};
use tokio_stream::StreamExt;

use crate::{
    common::{ConcurrencyConflictError, DatabaseDateTime},
    EtherisDatabase,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PvpChallengeStatus {
    Pending,
    Active,
    Completed,
    Declined,
    Cancelled,
    Expired,
}

impl PvpChallengeStatus {
    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Declined | Self::Cancelled | Self::Expired
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PvpChallengeModel {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    pub challenge_id: String,
    pub challenger_user_id: String,
    pub challenger_name: String,
    pub challenged_user_id: String,
    pub challenged_name: String,
    pub region: WorldRegion,
    #[serde(default)]
    pub wager_orbs: i64,
    #[serde(default)]
    pub has_consequences: bool,
    pub status: PvpChallengeStatus,
    #[serde(default)]
    pub battle: Option<ActiveBattleSession>,
    #[serde(default)]
    pub current_turn_user_id: Option<String>,
    #[serde(default)]
    pub winner_user_id: Option<String>,
    pub created_at: DatabaseDateTime,
    pub updated_at: DatabaseDateTime,
    pub expires_at: DatabaseDateTime,
    #[serde(default)]
    pub version: u64,
}

impl PvpChallengeModel {
    pub fn new(
        challenger_user_id: String,
        challenger_name: String,
        challenged_user_id: String,
        challenged_name: String,
        region: WorldRegion,
        wager_orbs: i64,
        has_consequences: bool,
    ) -> Self {
        let id = ObjectId::new();
        let now = DatabaseDateTime::now();
        Self {
            id,
            challenge_id: id.to_hex(),
            challenger_user_id,
            challenger_name,
            challenged_user_id,
            challenged_name,
            region,
            wager_orbs: wager_orbs.max(0),
            has_consequences,
            status: PvpChallengeStatus::Pending,
            battle: None,
            current_turn_user_id: None,
            winner_user_id: None,
            created_at: now,
            updated_at: now,
            expires_at: DatabaseDateTime(now.0 + Duration::hours(24)),
            version: 0,
        }
    }

    pub fn involves_user(&self, user_id: &str) -> bool {
        self.challenger_user_id == user_id || self.challenged_user_id == user_id
    }

    pub fn opponent_of(&self, user_id: &str) -> Option<(&str, &str)> {
        if self.challenger_user_id == user_id {
            Some((&self.challenged_user_id, &self.challenged_name))
        } else if self.challenged_user_id == user_id {
            Some((&self.challenger_user_id, &self.challenger_name))
        } else {
            None
        }
    }
}

#[allow(unused)]
pub struct PvpCommands {
    pub collection: Collection<PvpChallengeModel>,
    db: EtherisDatabase,
}

impl PvpCommands {
    pub const fn new(collection: Collection<PvpChallengeModel>, db: EtherisDatabase) -> Self {
        Self { collection, db }
    }

    pub async fn insert(&self, challenge: &PvpChallengeModel) -> anyhow::Result<()> {
        self.collection.insert_one(challenge, None).await?;
        Ok(())
    }

    pub async fn get_by_challenge_id(
        &self,
        challenge_id: &str,
    ) -> anyhow::Result<Option<PvpChallengeModel>> {
        Ok(self
            .collection
            .find_one(doc! { "challenge_id": challenge_id }, None)
            .await?)
    }

    pub async fn list_for_user(
        &self,
        user_id: &str,
        limit: i64,
    ) -> anyhow::Result<Vec<PvpChallengeModel>> {
        let filter = doc! {
            "$or": [
                { "challenger_user_id": user_id },
                { "challenged_user_id": user_id }
            ]
        };
        let options = FindOptions::builder()
            .sort(doc! { "updated_at": -1 })
            .limit(limit.clamp(1, 50))
            .build();
        let mut cursor = self.collection.find(filter, options).await?;
        let mut results = Vec::new();
        while let Some(doc_res) = cursor.next().await {
            results.push(doc_res?);
        }
        Ok(results)
    }

    pub async fn find_open_between(
        &self,
        user_a: &str,
        user_b: &str,
    ) -> anyhow::Result<Option<PvpChallengeModel>> {
        let filter = doc! {
            "status": { "$in": ["Pending", "Active"] },
            "$or": [
                { "challenger_user_id": user_a, "challenged_user_id": user_b },
                { "challenger_user_id": user_b, "challenged_user_id": user_a }
            ]
        };
        Ok(self.collection.find_one(filter, None).await?)
    }

    pub async fn save_checked(&self, challenge: &mut PvpChallengeModel) -> anyhow::Result<()> {
        let expected = challenge.version;
        let mut next = challenge.clone();
        next.updated_at = DatabaseDateTime::now();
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
                entity: "pvp_challenge",
                id: next.id.to_hex(),
                expected_version: expected,
            }
            .into());
        }

        *challenge = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pvp_challenge_model_bson_roundtrip() {
        let challenge = PvpChallengeModel::new(
            "u1".into(),
            "Alice".into(),
            "u2".into(),
            "Bob".into(),
            WorldRegion::Metrolis,
            250,
            false,
        );
        assert_eq!(challenge.status, PvpChallengeStatus::Pending);
        assert_eq!(challenge.opponent_of("u1"), Some(("u2", "Bob")));
        assert_eq!(challenge.opponent_of("u2"), Some(("u1", "Alice")));
        assert!(challenge.involves_user("u1"));
        assert!(!challenge.involves_user("u3"));

        let doc = bson::to_document(&challenge).unwrap();
        let decoded: PvpChallengeModel = bson::from_document(doc).unwrap();
        assert_eq!(decoded.id, challenge.id);
        assert_eq!(decoded.challenge_id, challenge.challenge_id);
        assert_eq!(decoded.challenger_user_id, challenge.challenger_user_id);
        assert_eq!(decoded.challenged_user_id, challenge.challenged_user_id);
        assert_eq!(decoded.region, challenge.region);
        assert_eq!(decoded.wager_orbs, challenge.wager_orbs);
        assert_eq!(decoded.status, challenge.status);
        assert_eq!(
            decoded.created_at.0.timestamp_millis(),
            challenge.created_at.0.timestamp_millis()
        );
        assert_eq!(
            decoded.expires_at.0.timestamp_millis(),
            challenge.expires_at.0.timestamp_millis()
        );
    }
}
