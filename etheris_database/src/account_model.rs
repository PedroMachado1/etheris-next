use bson::oid::ObjectId;
use etheris_core::AccountState;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountModel {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    pub user_id: String,
    pub state: AccountState,
}

impl AccountModel {
    pub fn new(user_id: String) -> Self {
        Self {
            id: ObjectId::new(),
            user_id: user_id.clone(),
            state: AccountState::new(user_id),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_account_model_bson_roundtrip() {
        let mut model = AccountModel::new("user_42".into());
        model
            .state
            .unlocked_recipes
            .push("bread".to_string());
        let doc = bson::to_document(&model).unwrap();
        assert_eq!(doc.get_str("user_id").unwrap(), "user_42");
        let decoded: AccountModel = bson::from_document(doc).unwrap();
        assert_eq!(decoded, model);
    }
}
