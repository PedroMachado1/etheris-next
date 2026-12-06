use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    equipment::{CombatStyle, EquipmentSlot, GearStats, RelicPassive},
    event_log::EventLog,
    factions::{AccountFactions, EndingId},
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
    #[serde(default)]
    pub style: CombatStyle,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub appearance_summary: Option<String>,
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
    #[serde(default)]
    pub factions: AccountFactions,
    #[serde(default)]
    pub unlocked_endings: Vec<EndingId>,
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
            factions: AccountFactions::default(),
            unlocked_endings: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }
}

#[cfg(test)]
pub(crate) mod test_serde {
    use std::fmt;

    use serde::de::{
        self, DeserializeSeed, EnumAccess, IntoDeserializer, MapAccess, SeqAccess, VariantAccess,
        Visitor,
    };

    #[derive(Clone)]
    pub enum Val {
        Str(String),
        U64(u64),
        I64(i64),
        F64(f64),
        Seq(Vec<Val>),
        Map(Vec<(String, Val)>),
    }

    #[derive(Debug)]
    pub struct DeErr(String);

    impl fmt::Display for DeErr {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(&self.0)
        }
    }

    impl std::error::Error for DeErr {}

    impl de::Error for DeErr {
        fn custom<T: fmt::Display>(msg: T) -> Self {
            Self(msg.to_string())
        }
    }

    struct ValSeq(std::vec::IntoIter<Val>);
    impl<'de> SeqAccess<'de> for ValSeq {
        type Error = DeErr;
        fn next_element_seed<T: DeserializeSeed<'de>>(
            &mut self,
            seed: T,
        ) -> Result<Option<T::Value>, Self::Error> {
            match self.0.next() {
                Some(v) => seed.deserialize(v).map(Some),
                None => Ok(None),
            }
        }
    }

    struct ValMap {
        iter: std::vec::IntoIter<(String, Val)>,
        val: Option<Val>,
    }
    impl<'de> MapAccess<'de> for ValMap {
        type Error = DeErr;
        fn next_key_seed<K: DeserializeSeed<'de>>(
            &mut self,
            seed: K,
        ) -> Result<Option<K::Value>, Self::Error> {
            match self.iter.next() {
                Some((k, v)) => {
                    self.val = Some(v);
                    seed.deserialize(k.into_deserializer()).map(Some)
                }
                None => Ok(None),
            }
        }
        fn next_value_seed<V: DeserializeSeed<'de>>(
            &mut self,
            seed: V,
        ) -> Result<V::Value, Self::Error> {
            seed.deserialize(self.val.take().unwrap())
        }
    }

    struct ValEnum(String);
    impl<'de> EnumAccess<'de> for ValEnum {
        type Error = DeErr;
        type Variant = Self;
        fn variant_seed<V: DeserializeSeed<'de>>(
            self,
            seed: V,
        ) -> Result<(V::Value, Self::Variant), Self::Error> {
            let v = seed.deserialize(self.0.clone().into_deserializer())?;
            Ok((v, self))
        }
    }
    impl<'de> VariantAccess<'de> for ValEnum {
        type Error = DeErr;
        fn unit_variant(self) -> Result<(), Self::Error> {
            Ok(())
        }
        fn newtype_variant_seed<T: DeserializeSeed<'de>>(
            self,
            _seed: T,
        ) -> Result<T::Value, Self::Error> {
            Err(de::Error::custom("unsupported newtype variant"))
        }
        fn tuple_variant<V: Visitor<'de>>(
            self,
            _len: usize,
            visitor: V,
        ) -> Result<V::Value, Self::Error> {
            let _ = visitor;
            Err(de::Error::custom("unsupported tuple variant"))
        }
        fn struct_variant<V: Visitor<'de>>(
            self,
            _fields: &'static [&'static str],
            _visitor: V,
        ) -> Result<V::Value, Self::Error> {
            Err(de::Error::custom("unsupported struct variant"))
        }
    }

    impl<'de> de::Deserializer<'de> for Val {
        type Error = DeErr;

        fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
            match self {
                Self::Str(s) => visitor.visit_string(s),
                Self::U64(n) => visitor.visit_u64(n),
                Self::I64(n) => visitor.visit_i64(n),
                Self::F64(n) => visitor.visit_f64(n),
                Self::Seq(arr) => visitor.visit_seq(ValSeq(arr.into_iter())),
                Self::Map(entries) => visitor.visit_map(ValMap {
                    iter: entries.into_iter(),
                    val: None,
                }),
            }
        }

        fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
            visitor.visit_some(self)
        }

        fn deserialize_enum<V: Visitor<'de>>(
            self,
            _name: &'static str,
            _variants: &'static [&'static str],
            visitor: V,
        ) -> Result<V::Value, Self::Error> {
            match self {
                Self::Str(s) => visitor.visit_enum(ValEnum(s)),
                _ => Err(de::Error::custom("expected string enum variant")),
            }
        }

        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
            bytes byte_buf unit unit_struct newtype_struct seq tuple tuple_struct
            map struct identifier ignored_any
        }
    }
}
