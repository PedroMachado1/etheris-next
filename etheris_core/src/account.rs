use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    equipment::{EquipmentSlot, GearStats, RelicPassive},
    event_log::EventLog,
};

pub const MAX_RELIC_VAULT_SLOTS: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RelicRarity {
    Rare,
    Epic,
    Legendary,
    Mythic,
}

impl std::fmt::Display for RelicRarity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rare => write!(f, "Rara"),
            Self::Epic => write!(f, "Épica"),
            Self::Legendary => write!(f, "Lendária"),
            Self::Mythic => write!(f, "Mítica"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelicInstance {
    pub id: String,
    pub item_identifier: String,
    pub display_name: String,
    pub rarity: RelicRarity,
    pub passive_description: String,
    #[serde(default)]
    pub slot: EquipmentSlot,
    #[serde(default)]
    pub stats: GearStats,
    #[serde(default)]
    pub passive: Option<RelicPassive>,
}

impl RelicInstance {
    pub fn mock(id: &str) -> Self {
        Self {
            id: id.to_string(),
            item_identifier: format!("relic_{id}"),
            display_name: format!("Relíquia {id}"),
            rarity: RelicRarity::Rare,
            passive_description: "Passivo de teste".to_string(),
            slot: EquipmentSlot::Amulet,
            stats: GearStats::default(),
            passive: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LineageBonuses {
    pub xp_multiplier_bonus: f64,
    pub extra_offline_hours: u32,
    pub starting_orbs: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FallenCharacterSummary {
    pub character_id: String,
    pub name: String,
    pub generation: u32,
    pub power_level: i64,
    pub age: i32,
    pub cause: String,
    pub defeated_bosses: Vec<String>,
    pub died_at: DateTime<Utc>,
    pub points_awarded: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MasteryProgress {
    pub pool_xp: u64,
    pub node_xp: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BestiaryEntry {
    pub kills: u64,
    pub first_defeated_at: Option<DateTime<Utc>>,
    pub auto_farm_unlocked: bool,
    pub discovered_drops: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountState {
    pub user_id: String,
    pub generation: u32,
    pub lineage_points: u64,
    pub lineage_bonuses: LineageBonuses,
    pub mastery: BTreeMap<String, MasteryProgress>,
    pub unlocked_recipes: Vec<String>,
    pub discovered_lore: Vec<String>,
    pub world_quests_completed: Vec<String>,
    pub bestiary: BTreeMap<String, BestiaryEntry>,
    pub relic_vault: Vec<RelicInstance>,
    pub fallen_characters: Vec<FallenCharacterSummary>,
    pub event_log: EventLog,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl AccountState {
    pub fn new(user_id: String) -> Self {
        let now = Utc::now();
        Self {
            user_id,
            generation: 1,
            lineage_points: 0,
            lineage_bonuses: LineageBonuses::default(),
            mastery: BTreeMap::new(),
            unlocked_recipes: Vec::new(),
            discovered_lore: Vec::new(),
            world_quests_completed: Vec::new(),
            bestiary: BTreeMap::new(),
            relic_vault: Vec::new(),
            fallen_characters: Vec::new(),
            event_log: EventLog::default(),
            created_at: now,
            updated_at: now,
        }
    }
}
