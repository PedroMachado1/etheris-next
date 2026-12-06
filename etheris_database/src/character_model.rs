use std::{
    collections::{BTreeMap, HashSet},
    fmt::Display,
    hash::Hash,
    mem::discriminant,
    ops::{Add, Sub},
};

use chrono::Duration;
use etheris_common::{clear_string, config, Attribute};
use etheris_data::{
    appearance::CharacterAppearance,
    items::{self, Item},
    personality::Personality,
    weapon::WeaponKind,
    world::regions::WorldRegion,
    BossKind, ItemValue, ItemValues, SkillKind,
};
use etheris_discord::twilight_model::id::{marker::UserMarker, Id};
use mongodb::bson::oid::ObjectId;
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::common::*;

fn _default_born_at() -> DatabaseDateTime {
    let now = chrono::Utc::now() - Duration::from_std(config::YEAR_LENGTH * 18).unwrap();
    DatabaseDateTime(now)
}

fn _default_appearance() -> CharacterAppearance {
    CharacterAppearance::default()
}

// I hate so much the serde::default method. IT'S UGLY.
const fn _one() -> u32 {
    1
}
const fn _default_pl() -> i64 {
    1
}

const fn _default_attribute() -> StatAttribute {
    StatAttribute { max: 25, value: 25 }
}
const fn _default_resistance() -> StatAttribute {
    StatAttribute {
        max: 100,
        value: 100,
    }
}
const fn _default_vitality() -> StatAttribute {
    StatAttribute { max: 30, value: 30 }
}
const fn _default_ether() -> StatAttribute {
    StatAttribute { max: 20, value: 20 }
}
const fn _default_battle_stats() -> BattleStats {
    BattleStats {
        kills: 0,
        knockouts: 0,
        losses: 0,
        wins: 0,
        life_risks: 0,
        withdrawals: 0,
    }
}

fn _default_stats() -> CharacterStats {
    CharacterStats {
        strength_level: _one(),
        health_level: _one(),
        intelligence_level: _one(),
        resistance: _default_resistance(),
        vitality: _default_vitality(),
        ether: _default_ether(),
        pve: _default_battle_stats(),
        pvp: _default_battle_stats(),
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Deserialize, Serialize)]
pub enum DeathCause {
    Vitality,
    Age,
    KilledBy(String),
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Deserialize, Serialize)]
pub struct DeathInfo {
    pub cause: DeathCause,
    pub date: DatabaseDateTime,
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Deserialize, Serialize)]
pub struct StatAttribute {
    pub value: i32,
    pub max: i32,
}

impl From<StatAttribute> for Attribute {
    fn from(value: StatAttribute) -> Self {
        Self {
            value: value.value,
            max: value.max,
        }
    }
}

impl From<Attribute> for StatAttribute {
    fn from(value: Attribute) -> Self {
        Self {
            max: value.max,
            value: value.value,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, Default)]
pub struct BattleStats {
    pub wins: u32,
    pub losses: u32,
    pub kills: u32,
    pub knockouts: u32,

    pub life_risks: u32,
    pub withdrawals: u32,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Deserialize, Serialize)]
pub struct CharacterStats {
    #[serde(default = "_one")]
    pub strength_level: u32,
    #[serde(default = "_one")]
    pub health_level: u32,
    #[serde(default = "_one")]
    pub intelligence_level: u32,

    #[serde(default = "_default_resistance")]
    pub resistance: StatAttribute,
    #[serde(default = "_default_vitality")]
    pub vitality: StatAttribute,
    #[serde(default = "_default_ether")]
    pub ether: StatAttribute,

    #[serde(default = "_default_battle_stats")]
    pub pvp: BattleStats,
    #[serde(default = "_default_battle_stats")]
    pub pve: BattleStats,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum SoulControlLevel {
    Rookie,
    Beginner,
    // TODO: /meditate
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub struct CharacterSettings {
    pub is_notifications_enabled: bool,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum CharacterFlag {
    CanAknowledgeSkill,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum BattleAction {
    GiveUp,
    ControlPower,
}

impl BattleAction {
    pub fn identifier(&self) -> String {
        match self {
            Self::GiveUp => "give_up".to_string(),
            Self::ControlPower => "control_power".to_string(),
        }
    }

    pub fn name(&self) -> String {
        match self {
            Self::GiveUp => "Desistir".to_string(),
            Self::ControlPower => "Controlar Poder".to_string(),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum MentalLevel {
    Laymen,
    Beginner,
    Novice,
    Accustomed,
    Spirited,
    Strong,
    Master,
    Champion,
    Legend,
}

impl MentalLevel {
    pub fn reward_multiplier(&self) -> f64 {
        match self {
            Self::Laymen => 0.3,
            Self::Beginner => 0.6,
            Self::Novice => 0.8,
            Self::Accustomed => 1.0,
            Self::Spirited => 1.1,
            Self::Strong => 1.2,
            Self::Master => 1.4,
            Self::Champion => 1.6,
            Self::Legend => 2.0,
        }
    }
}

impl Display for MentalLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Laymen => f.write_str("Leigo"),
            Self::Beginner => f.write_str("Iniciante"),
            Self::Novice => f.write_str("Novato"),
            Self::Accustomed => f.write_str("Acostumado"),
            Self::Spirited => f.write_str("Espirituoso"),
            Self::Strong => f.write_str("Forte"),
            Self::Master => f.write_str("Mestre"),
            Self::Champion => f.write_str("Campeão"),
            Self::Legend => f.write_str("Lenda"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct CharacterModel {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(default)]
    pub account_id: Option<ObjectId>,
    #[serde(default = "_default_generation")]
    pub generation: u32,
    pub user_id: String,
    pub name: String,
    pub settings: CharacterSettings,
    pub flags: HashSet<CharacterFlag>,
    pub orbs: i64,

    pub tags: HashSet<String>,
    pub inventory: Vec<InventoryItem>,
    pub battle_inventory: Vec<InventoryItem>,
    pub personalities: Vec<Personality>,
    pub actions: HashSet<BattleAction>,

    pub mental_level: MentalLevel,
    pub potential: f64,

    pub study_skills_cache: Vec<SkillKind>,
    pub skills: Vec<SkillKind>,
    pub learned_skills: Vec<SkillKind>,
    pub learnable_skills: Vec<SkillKind>,

    pub defeated_bosses: HashSet<BossKind>,
    pub visited_regions: HashSet<WorldRegion>,

    pub region: WorldRegion,
    pub weapon: Option<WeaponKind>,

    pub action_points: u32,
    pub max_action_points: u32,

    pub warnings: Vec<String>,

    pub last_refill: DatabaseDateTime,
    pub refill_minutes: u32,

    #[serde(default = "_default_pl")]
    pub pl: i64,
    pub strength_xp: u32,
    pub health_xp: u32,
    pub intelligence_xp: u32,
    pub knowledge_xp: u32,
    pub knowledge_points: u32,

    pub karma: i32,
    pub life_expectancy: i32,
    pub alive: bool,
    pub death_info: Option<DeathInfo>,

    // Dates
    #[serde(default = "_default_now")]
    pub created_at: DatabaseDateTime,
    #[serde(default = "_default_born_at")]
    pub born_at: DatabaseDateTime,

    #[serde(default = "_default_stats")]
    pub stats: CharacterStats,
    #[serde(default = "_default_appearance")]
    pub appearance: CharacterAppearance,

    #[serde(default)]
    pub professions: etheris_core::CharacterProfessions,
    #[serde(default)]
    pub active_idle: Option<etheris_core::ActiveIdleSession>,
    #[serde(default)]
    pub equipment: etheris_core::EquipmentLoadout,
    #[serde(default)]
    pub upgraded_gear: Vec<etheris_core::EquippedGear>,
    #[serde(default)]
    pub relic_bag: Vec<etheris_core::RelicInstance>,

    #[serde(default)]
    pub combat_styles: etheris_core::CharacterCombatStyles,
    #[serde(default)]
    pub active_blessings: etheris_core::ActiveBlessings,
    #[serde(default)]
    pub slayer: etheris_core::CharacterSlayerState,
    #[serde(default)]
    pub active_dungeon: Option<etheris_core::ActiveDungeonRun>,
    #[serde(default)]
    pub active_autofarm: Option<etheris_core::ActiveAutoFarmSession>,
    #[serde(default)]
    pub quests: etheris_core::CharacterQuests,
    #[serde(default)]
    pub party: etheris_core::PartyState,
    #[serde(default)]
    pub active_grid: Option<etheris_core::ActiveGridSession>,
    #[serde(default)]
    pub active_battle: Option<etheris_core::ActiveBattleSession>,
    #[serde(default = "_default_provisions")]
    pub provisions: u32,
    #[serde(default)]
    pub version: u64,
}

const fn _default_generation() -> u32 {
    1
}

const fn _default_provisions() -> u32 {
    10
}

impl CharacterModel {
    pub fn new(
        user_id: Id<UserMarker>,
        name: String,
        personalities: Vec<Personality>,
        skills: Vec<SkillKind>,
        appearance: CharacterAppearance,
    ) -> Self {
        let rng = &mut rand::rngs::StdRng::from_entropy();
        let life_expectancy = if rng.gen_bool(0.7) {
            rng.gen_range(70..100)
        } else {
            rng.gen_range(80..120)
        };

        let mut model = Self {
            id: ObjectId::new(),
            account_id: None,
            generation: 1,
            name,
            user_id: user_id.get().to_string(),
            settings: CharacterSettings {
                is_notifications_enabled: true,
            },
            orbs: 0,
            life_expectancy,
            flags: HashSet::new(),
            alive: true,
            death_info: None,
            actions: [BattleAction::GiveUp].into_iter().collect(),

            tags: HashSet::new(),
            inventory: vec![],
            battle_inventory: vec![],

            mental_level: MentalLevel::Laymen,
            potential: 0.5,

            study_skills_cache: vec![],
            learned_skills: skills.clone(),
            learnable_skills: vec![SkillKind::ImbuedPunch],
            skills,
            personalities,

            visited_regions: HashSet::new(),
            region: WorldRegion::Greenagis,
            weapon: None,
            defeated_bosses: HashSet::new(),

            karma: 0,
            action_points: 30, // Start with a lot of action points to keep engagement at the start
            max_action_points: 10,

            warnings: Vec::default(),

            last_refill: _default_now(),
            refill_minutes: 60 * 5, // five hours

            pl: _default_pl(),
            strength_xp: 0,
            health_xp: 0,
            intelligence_xp: 0,
            knowledge_xp: 150,
            knowledge_points: 3,

            born_at: _default_born_at(),
            created_at: _default_now(),

            stats: _default_stats(),
            appearance,

            professions: etheris_core::CharacterProfessions::default(),
            active_idle: None,
            equipment: etheris_core::EquipmentLoadout::default(),
            upgraded_gear: vec![],
            relic_bag: vec![],

            combat_styles: etheris_core::CharacterCombatStyles::default(),
            active_blessings: etheris_core::ActiveBlessings::default(),
            slayer: etheris_core::CharacterSlayerState::default(),
            active_dungeon: None,
            active_autofarm: None,
            quests: etheris_core::CharacterQuests::default(),
            party: etheris_core::PartyState::default(),
            active_grid: None,
            active_battle: None,
            provisions: _default_provisions(),
            version: 0,
        };
        model.sync_hero_party_member();
        model
    }

    pub fn active_combat_style(&self) -> etheris_core::CombatStyle {
        crate::equipment_service::effective_character_loadout(self).active_combat_style()
    }

    pub fn appearance_summary(&self) -> String {
        let scars = if self.appearance.scars.is_empty() {
            "sem cicatrizes".to_string()
        } else {
            self.appearance.scars.join(", ")
        };
        let hair_rgb = self.appearance.hair_color.to_rgb_u8();
        format!(
            "Cabelo {}, olhos {}, {} (#{:02x}{:02x}{:02x})",
            self.appearance.hair,
            self.appearance.eyes,
            scars,
            hair_rgb.0[0],
            hair_rgb.0[1],
            hair_rgb.0[2]
        )
    }

    pub fn to_hero_party_member(&self) -> etheris_core::PartyMemberState {
        let snap = crate::combat_v2_service::build_player_combat_snapshot(self);
        let res_val = crate::combat_v2_service::scale_stat_to_target_max(
            self.stats.resistance,
            snap.max_resistance,
        );
        let vit_val = crate::combat_v2_service::scale_stat_to_target_max(
            self.stats.vitality,
            snap.max_vitality,
        );
        let eth_val =
            crate::combat_v2_service::scale_stat_to_target_max(self.stats.ether, snap.max_ether);

        let existing_row = self
            .party
            .members
            .iter()
            .find(|m| matches!(m.origin, etheris_core::PartyMemberOrigin::Hero))
            .map(|m| m.row)
            .unwrap_or(etheris_core::PartyRow::Frontline);

        let status = if !self.alive || self.stats.vitality.value <= 0 {
            etheris_core::PartyMemberStatus::Dead
        } else {
            etheris_core::PartyMemberStatus::Ready
        };

        let skills: Vec<String> = self
            .skills
            .iter()
            .map(skill_kind_to_key)
            .map(str::to_string)
            .collect();

        let level =
            ((self.stats.strength_level + self.stats.health_level + self.stats.intelligence_level)
                / 3)
            .max(1);

        etheris_core::PartyMemberState {
            slot: 0,
            id: "hero".to_string(),
            name: self.name.clone(),
            origin: etheris_core::PartyMemberOrigin::Hero,
            row: existing_row,
            status,
            style: snap.combat_style,
            level,
            resistance: etheris_common::Attribute::new(res_val, snap.max_resistance),
            vitality: etheris_common::Attribute::new(vit_val, snap.max_vitality),
            ether: etheris_common::Attribute::new(eth_val, snap.max_ether),
            attack_power: snap.attack_power,
            defense: snap.defense,
            skills,
            portrait_key: None,
        }
    }

    pub fn sync_hero_party_member(&mut self) {
        let hero = self.to_hero_party_member();
        if let Some(pos) = self
            .party
            .members
            .iter()
            .position(|m| matches!(m.origin, etheris_core::PartyMemberOrigin::Hero))
        {
            let prev_slot = self.party.members[pos].slot;
            let mut updated = hero;
            updated.slot = prev_slot;
            self.party.hero_slot = prev_slot;
            self.party.members[pos] = updated;
        } else {
            self.party.hero_slot = 0;
            self.party.members.retain(|m| m.slot != 0);
            self.party.members.insert(0, hero);
        }
    }

    pub fn to_party_echo_summary(&self, cause: String) -> etheris_core::FallenCharacterSummary {
        let skills: Vec<String> = self
            .skills
            .iter()
            .map(skill_kind_to_key)
            .map(str::to_string)
            .collect();

        etheris_core::FallenCharacterSummary {
            character_id: self.id.to_hex(),
            name: self.name.clone(),
            generation: self.generation,
            power_level: self.pl,
            age: self.age(),
            cause,
            defeated_bosses: self
                .defeated_bosses
                .iter()
                .map(|b| format!("{b:?}"))
                .collect(),
            died_at: self
                .death_info
                .as_ref()
                .map(|d| d.date.0)
                .unwrap_or_else(chrono::Utc::now),
            points_awarded: 0,
            style: self.active_combat_style(),
            skills,
            appearance_summary: Some(self.appearance_summary()),
        }
    }

    pub fn inventory_stock_map(&self) -> BTreeMap<String, usize> {
        let mut stock = BTreeMap::new();
        for item in self.inventory.iter() {
            *stock.entry(item.identifier.clone()).or_insert(0) += item.quantity;
        }
        stock
    }

    pub fn age(&self) -> i32 {
        let now = chrono::Utc::now();
        ((now.timestamp_millis() - self.born_at.timestamp_millis())
            / config::YEAR_LENGTH.as_millis() as i64) as i32
    }

    pub fn create_image_bufer(&self) -> Option<Vec<u8>> {
        if self.user_id == config::bot_id() {
            None
        } else {
            Some(etheris_util::character_image::generate_character_image_buffer(&self.appearance))
        }
    }

    pub fn has_flag(&self, flag: CharacterFlag) -> bool {
        self.flags.contains(&flag)
    }

    pub fn insert_flag(&mut self, flag: CharacterFlag) {
        self.flags.insert(flag);
    }

    pub fn remove_flag(&mut self, flag: CharacterFlag) {
        self.flags.remove(&flag);
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.contains(tag)
    }

    pub fn insert_tag(&mut self, tag: String) {
        self.tags.insert(tag);
    }

    pub fn remove_tag(&mut self, tag: &str) {
        self.tags.remove(tag);
    }

    pub fn add_karma(&mut self, amount: i32) {
        self.karma = (self.karma + amount).clamp(-1000, 1000);
    }

    pub fn remove_karma(&mut self, amount: i32) {
        self.karma = (self.karma - amount).clamp(-1000, 1000);
    }

    pub fn heal(&mut self, amount: i32) {
        let resistance_heal = (amount + self.stats.vitality.value) - self.stats.vitality.max;
        if resistance_heal > 0 {
            self.stats.vitality.value = self.stats.vitality.max;
            self.stats.resistance.value = self
                .stats
                .resistance
                .value
                .add(resistance_heal)
                .min(self.stats.resistance.max);
        } else {
            self.stats.vitality.value = self
                .stats
                .vitality
                .value
                .add(amount)
                .min(self.stats.vitality.max);
        }
    }

    pub fn add_ether(&mut self, amount: i32) {
        self.stats.ether.value = self.stats.ether.value.add(amount).min(self.stats.ether.max);
    }

    pub fn check_for_death(&mut self) -> Option<DeathInfo> {
        match &self.death_info {
            Some(info) => Some(info.clone()),
            None => {
                let mut info = None;
                if self.stats.vitality.value <= 0 {
                    self.alive = false;
                    info = Some(DeathInfo {
                        cause: DeathCause::Vitality,
                        date: DatabaseDateTime::now(),
                    });
                }

                if !self.alive {
                    self.death_info = info.clone();
                }

                info
            }
        }
    }

    pub fn travel_to(&mut self, region: WorldRegion) {
        self.region = region;
    }

    pub fn already_knows_skill(&self, skill: SkillKind) -> bool {
        let skill = discriminant(&skill);

        self.learned_skills.iter().any(|s| skill == discriminant(s))
            || self.skills.iter().any(|s| skill == discriminant(s))
            || self
                .learnable_skills
                .iter()
                .any(|s| skill == discriminant(s))
    }

    pub fn learn_skill(&mut self, skill: SkillKind) {
        if self
            .learned_skills
            .iter()
            .any(|s| discriminant(s) == discriminant(&skill))
        {
            return;
        }

        self.learnable_skills
            .retain(|s| discriminant(s) != discriminant(&skill));
        self.learned_skills.push(skill);
    }

    pub fn equip_skill(&mut self, skill: SkillKind) {
        if self
            .skills
            .iter()
            .any(|s| discriminant(s) == discriminant(&skill))
        {
            return;
        }

        self.learnable_skills.retain(|s| *s != skill);
        self.skills.push(skill);
    }

    pub fn unequip_skill(&mut self, skill: SkillKind) {
        self.learnable_skills.retain(|s| *s != skill);
        self.skills.retain(|s| *s != skill);

        if !self.learned_skills.contains(&skill) {
            self.learned_skills.push(skill);
        }
    }

    pub fn aknowledge_skill(&mut self, skill: SkillKind) {
        if self
            .learned_skills
            .iter()
            .any(|s| discriminant(s) == discriminant(&skill))
            || self
                .learnable_skills
                .iter()
                .any(|s| discriminant(s) == discriminant(&skill))
        {
            return;
        }

        self.learnable_skills.push(skill);
    }

    pub fn add_orbs(&mut self, orbs: i64) {
        self.orbs += orbs;
    }

    pub fn remove_orbs(&mut self, orbs: i64) {
        self.orbs -= orbs;
    }

    pub fn take_damage(&mut self, damage: i32) {
        let vital_damage = damage - self.stats.resistance.value;

        if vital_damage > 0 {
            self.stats.resistance.value = 0;
            self.stats.vitality.value = self.stats.vitality.value.sub(vital_damage).max(0);
        } else {
            self.stats.resistance.value = self.stats.resistance.value.sub(damage).max(0);
        }
    }

    pub fn get_inventory_item(&self, item: &Item) -> Option<&InventoryItem> {
        self.inventory
            .iter()
            .find(|it| it.identifier == item.identifier)
    }

    pub fn get_inventory_item_mut(&mut self, item: &Item) -> Option<&mut InventoryItem> {
        self.inventory
            .iter_mut()
            .find(|it| it.identifier == item.identifier)
    }

    pub fn get_battle_inventory_item(&self, item: &Item) -> Option<&InventoryItem> {
        self.battle_inventory
            .iter()
            .find(|it| it.identifier == item.identifier)
    }

    pub fn get_inventory_item_by_name(&self, name: &str) -> Option<&InventoryItem> {
        internal_get_inventory_item_by_name(&self.inventory, name)
    }

    pub fn get_battle_inventory_item_by_name(&self, name: &str) -> Option<&InventoryItem> {
        internal_get_inventory_item_by_name(&self.battle_inventory, name)
    }

    pub fn add_recipe(&mut self, recipe: String) {
        for item in self.inventory.iter_mut() {
            for value in item.values.values.iter_mut() {
                if let ItemValue::Recipes(recipes) = value {
                    if !recipes.iter().any(|r| r == &recipe) {
                        recipes.push(recipe.clone());
                    }
                }
            }
        }
    }

    pub fn has_item_by_name(&self, item_name: &str, quantity: usize) -> bool {
        if let Some(item) = self.get_inventory_item_by_name(item_name) {
            item.quantity >= quantity
        } else {
            false
        }
    }

    pub fn has_item(&self, item: &Item, quantity: usize) -> bool {
        if let Some(item) = self.get_inventory_item(item) {
            item.quantity >= quantity
        } else {
            false
        }
    }

    pub fn add_item(&mut self, item: Item, quantity: usize, values: Option<ItemValues>) {
        internal_add_item(&mut self.inventory, item, quantity, values);
    }

    pub fn remove_item(&mut self, item: Item, quantity: usize) {
        internal_remove_item(&mut self.inventory, item, quantity);
    }

    pub fn add_battle_item(&mut self, item: Item, quantity: usize, values: Option<ItemValues>) {
        internal_add_item(&mut self.battle_inventory, item, quantity, values);
    }

    pub fn remove_battle_item(&mut self, item: Item, quantity: usize) {
        internal_remove_item(&mut self.battle_inventory, item, quantity);
    }
}

pub const fn skill_kind_to_key(skill: &SkillKind) -> &'static str {
    match skill {
        SkillKind::Debug => "debug",
        SkillKind::AgorathForcedDuel => "agorath_forced_duel",
        SkillKind::GarhyanRatSummon => "garhyan_rat_summon",
        SkillKind::EthriaAdaptation => "ethria_adaptation",
        SkillKind::ImbuedPunch => "imbued_punch",
        SkillKind::SimpleCut => "simple_cut",
        SkillKind::DefensiveJump => "defensive_jump",
        SkillKind::TornadoKick => "tornado_kick",
        SkillKind::Bite => "bite",
        SkillKind::MirrorDamage => "mirror_damage",
        SkillKind::ElectricSlap => "electric_slap",
        SkillKind::Intimidation => "intimidation",
        SkillKind::CyclonePush => "cyclone_push",
        SkillKind::Suplex => "suplex",
        SkillKind::BloodTheft => "blood_theft",
        SkillKind::InstinctiveReaction => "instinctive_reaction",
        SkillKind::Overcoming => "overcoming",
        SkillKind::FirePunch => "fire_punch",
        SkillKind::Charge => "charge",
        SkillKind::FlamingBall => "flaming_ball",
        SkillKind::IcyShot => "icy_shot",
        SkillKind::IcyBreath => "icy_breath",
        SkillKind::WaterJet => "water_jet",
        SkillKind::BloodSpear => "blood_spear",
        SkillKind::WaterBlessing => "water_blessing",
        SkillKind::Refresh => "refresh",
        SkillKind::ResplendentPunch => "resplendent_punch",
        SkillKind::Earthquake => "earthquake",
        SkillKind::BloodDonation => "blood_donation",
        SkillKind::WoundHealing => "wound_healing",
        SkillKind::TenkuKikan(_) => "tenku_kikan",
        SkillKind::YinYang => "yinyang",
        SkillKind::AtomicHollow => "atomic_hollow",
        SkillKind::ParalyzingBet => "paralyzing_bet",
        SkillKind::FinalCrucifix => "final_crucifix",
        SkillKind::EtherShadow => "ether_shadow",
        SkillKind::CursedBlood => "cursed_blood",
        SkillKind::Hakikotenchou => "hakikotenchou",
        SkillKind::SkillMirror => "skill_mirror",
        SkillKind::EtherFlow => "ether_flow",
        SkillKind::Pyrotransmutation => "pyrotransmutation",
        SkillKind::PoisonousGas => "poisonous_gas",
        SkillKind::ThermalFists => "thermal_fists",
    }
}

pub fn skill_kind_from_str(input: &str) -> Option<SkillKind> {
    let norm = clear_string(input.trim()).replace(['-', ' '], "_");
    if norm == "tapa_eletrico" || norm == "tapaeletrico" {
        return Some(SkillKind::ElectricSlap);
    }
    if norm == "yin_yang" {
        return Some(SkillKind::YinYang);
    }
    SkillKind::list().into_iter().find(|k| {
        skill_kind_to_key(k) == norm
            || clear_string(&format!("{k:?}"))
                .replace("none", "")
                .trim_matches(['(', ')'])
                == norm.replace('_', "")
    })
}

pub(crate) fn internal_get_inventory_item_by_name<'a>(
    inventory: &'a [InventoryItem],
    item_name: &str,
) -> Option<&'a InventoryItem> {
    let item_name = clear_string(item_name);
    for inventory_item in inventory.iter() {
        let alternative_names = inventory_item.values.alternative_names();
        if !alternative_names.is_empty()
            && alternative_names
                .iter()
                .map(|n| clear_string(n))
                .any(|n| n == item_name)
        {
            return Some(inventory_item);
        }

        if let Some(item) = items::get_item(&inventory_item.identifier) {
            if clear_string(item.display_name) == item_name {
                return Some(inventory_item);
            }
        }
    }

    None
}

pub(crate) fn internal_add_item(
    inventory: &mut Vec<InventoryItem>,
    item: Item,
    quantity: usize,
    values: Option<ItemValues>,
) {
    if !item.stackable {
        for _ in 0..quantity {
            inventory.push(InventoryItem {
                identifier: item.identifier.to_string(),
                quantity: 1,
                values: values.clone().unwrap_or(item.default_values.into()),
            });
        }

        return;
    }

    if let Some(inv_item) = inventory
        .iter_mut()
        .find(|i| i.identifier == item.identifier)
    {
        inv_item.quantity += quantity;
    } else {
        inventory.push(InventoryItem {
            identifier: item.identifier.to_string(),
            quantity,
            values: values.unwrap_or(item.default_values.into()),
        });
    }
}

pub(crate) fn internal_remove_item(
    inventory: &mut Vec<InventoryItem>,
    item: Item,
    quantity: usize,
) {
    let mut remaining = quantity;
    while remaining > 0 {
        let Some((index, inv_item)) = inventory
            .iter_mut()
            .enumerate()
            .find(|(_, i)| i.identifier == item.identifier)
        else {
            break;
        };

        if inv_item.quantity <= remaining {
            remaining -= inv_item.quantity;
            inventory.remove(index);
        } else {
            inv_item.quantity -= remaining;
            remaining = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_internal_remove_non_stackable_items_and_over_remove() {
        let mut inv = vec![
            InventoryItem {
                identifier: "recipe_book".into(),
                quantity: 1,
                values: ItemValues::empty(),
            },
            InventoryItem {
                identifier: "recipe_book".into(),
                quantity: 1,
                values: ItemValues::empty(),
            },
            InventoryItem {
                identifier: "recipe_book".into(),
                quantity: 1,
                values: ItemValues::empty(),
            },
        ];
        internal_remove_item(&mut inv, items::special::RECIPE_BOOK, 2);
        assert_eq!(inv.len(), 1);
        internal_remove_item(&mut inv, items::special::RECIPE_BOOK, 5);
        assert!(inv.is_empty());
    }

    #[test]
    fn test_add_recipe_deduplicates() {
        let mut character = CharacterModel::new(
            Id::new(1),
            "Teste".into(),
            vec![],
            vec![],
            Default::default(),
        );
        character.add_item(
            items::special::RECIPE_BOOK,
            1,
            Some(ItemValues {
                values: vec![ItemValue::Recipes(vec![])],
            }),
        );
        character.add_recipe("bread".into());
        character.add_recipe("bread".into());
        let recipes = character.inventory[0].values.recipes();
        assert_eq!(recipes.len(), 1);
    }

    #[test]
    fn test_character_model_bson_roundtrip_with_professions_and_active_idle() {
        let mut character = CharacterModel::new(
            Id::new(1),
            "Artesão".into(),
            vec![],
            vec![],
            Default::default(),
        );
        character
            .professions
            .add_xp(etheris_core::ProfessionKind::Mining, 500);
        let now = chrono::Utc::now();
        character.active_idle = Some(etheris_core::ActiveIdleSession {
            profession: etheris_core::ProfessionKind::Mining,
            action_id: "mine_copper".into(),
            region: etheris_core::RegionId::Greenagis,
            started_at: now,
            last_settled_at: now,
        });

        let doc = bson::to_document(&character).unwrap();
        let decoded: CharacterModel = bson::from_document(doc).unwrap();
        assert_eq!(decoded.professions, character.professions);
        assert_eq!(
            decoded
                .active_idle
                .as_ref()
                .map(|s| (&s.action_id, s.region)),
            character
                .active_idle
                .as_ref()
                .map(|s| (&s.action_id, s.region))
        );
    }

    #[test]
    fn test_character_model_bson_roundtrip_with_equipment_upgraded_and_relics() {
        let mut character = CharacterModel::new(
            Id::new(2),
            "Ferreiro".into(),
            vec![],
            vec![],
            Default::default(),
        );

        let mut sword = etheris_core::EquippedGear::new_base("bronze_sword");
        sword.refine_level = 3;
        sword.enchantment = Some(etheris_core::EnchantmentKind::Fierce);
        character.equipment.equip(
            etheris_core::EquipmentSlot::MainHand,
            etheris_core::EquippedItem::Standard(sword),
        );

        let relic_equipped = etheris_core::create_boss_relic("ethria", "rel_eq_1".into()).unwrap();
        character.equipment.equip(
            relic_equipped.slot,
            etheris_core::EquippedItem::Relic(relic_equipped),
        );

        let mut stored_helm = etheris_core::EquippedGear::new_base("steel_helmet");
        stored_helm.refine_level = 2;
        stored_helm.enchantment = Some(etheris_core::EnchantmentKind::Fortified);
        character.upgraded_gear.push(stored_helm);

        let bag_relic = etheris_core::create_boss_relic("garhyan", "rel_bag_1".into()).unwrap();
        character.relic_bag.push(bag_relic);

        let doc = bson::to_document(&character).unwrap();
        let decoded: CharacterModel = bson::from_document(doc).unwrap();
        assert_eq!(decoded.equipment, character.equipment);
        assert_eq!(decoded.upgraded_gear, character.upgraded_gear);
        assert_eq!(decoded.relic_bag, character.relic_bag);
    }

    #[test]
    fn test_character_model_bson_roundtrip_with_phase_3_combat_v2_fields() {
        let mut character = CharacterModel::new(
            Id::new(3),
            "Slayer".into(),
            vec![],
            vec![],
            Default::default(),
        );
        let now = chrono::Utc::now();

        character
            .combat_styles
            .add_xp(etheris_core::CombatStyle::Ranged, 1250);
        character
            .active_blessings
            .toggle(etheris_core::EtherBlessingKind::Precision)
            .unwrap();
        character.slayer.coins = 75;
        character.slayer.xp = 420;
        character.slayer.streak = 2;
        etheris_core::assign_slayer_contract(
            &mut character.slayer,
            Some(etheris_core::SlayerTier::Easy),
            20,
            now,
        )
        .unwrap();
        character.active_dungeon = Some(etheris_core::ActiveDungeonRun {
            dungeon_id: "rat_catacombs".into(),
            current_wave: 1,
            total_waves: 3,
            started_at: now,
            rest_used_on_wave: false,
        });

        let mut acc = etheris_core::AccountState::new("3".into());
        etheris_core::record_bestiary_victory(&mut acc, "giant_rat", now, &[], true);
        let player_snap = etheris_core::PlayerCombatSnapshot {
            combat_style: etheris_core::CombatStyle::Ranged,
            style_level: 5,
            attack_power: 28,
            defense: 10,
            damage_reduction_pct: 5,
            crit_chance_pct: 8,
            max_resistance: 100,
            max_vitality: 30,
            max_ether: 30,
            ether_regen_per_turn: 3,
            active_blessings: vec![etheris_core::EtherBlessingKind::Precision],
            anomaly_protections: vec![],
            has_lifesteal_pct: 0,
            turn_resistance_regen: 0,
        };
        let target_snap = etheris_core::AutoFarmTargetSnapshot {
            target_kind: etheris_core::AutoFarmTargetKind::Enemy,
            target_key: "giant_rat".into(),
            enemy_id_for_slayer: Some("giant_rat".into()),
            display_name: "Rato Gigante".into(),
            combat_style: etheris_core::CombatStyle::Melee,
            total_hp: 85,
            barrier: 0,
            attack_power: 12,
            defense: 2,
            anomaly: None,
            waves: 1,
            orbs_range: (10, 15),
            xp_range: (20, 40),
            drops: vec![],
            relic_boss_key: None,
            relic_drop_chance_pct: 0,
        };
        let (sess, _) = etheris_core::start_autofarm_session(
            &acc,
            player_snap,
            target_snap,
            100,
            30,
            Some("bread".into()),
            60,
            2,
            30,
            false,
            now,
        )
        .unwrap();
        character.active_autofarm = Some(sess);

        let doc = bson::to_document(&character).unwrap();
        let decoded: CharacterModel = bson::from_document(doc).unwrap();
        assert_eq!(decoded.combat_styles, character.combat_styles);
        assert_eq!(decoded.active_blessings, character.active_blessings);
        assert_eq!(
            decoded.slayer.active_contract.as_ref().map(|c| &c.enemy_id),
            character
                .slayer
                .active_contract
                .as_ref()
                .map(|c| &c.enemy_id)
        );
        assert_eq!(decoded.slayer.coins, 75);
        assert_eq!(
            decoded
                .active_dungeon
                .as_ref()
                .map(|d| (&d.dungeon_id, d.current_wave)),
            Some((&"rat_catacombs".to_string(), 1))
        );
        assert_eq!(
            decoded
                .active_autofarm
                .as_ref()
                .map(|a| &a.target.target_key),
            Some(&"giant_rat".to_string())
        );
    }

    #[test]
    fn test_character_model_bson_roundtrip_with_quests() {
        let mut character = CharacterModel::new(
            Id::new(7),
            "QuestHero".into(),
            vec![],
            vec![],
            Default::default(),
        );
        let mut acc = etheris_core::AccountState::new("7".into());
        let now = chrono::Utc::now();

        let snap = etheris_core::QuestContextSnapshot {
            player_pl: 300,
            current_region: etheris_core::RegionId::Tenypt,
            visited_regions: [etheris_core::RegionId::Tenypt].into_iter().collect(),
            defeated_bosses: Default::default(),
            bestiary_discoveries: 0,
            world_quests_completed: Default::default(),
        };

        etheris_core::start_quest(
            &mut character.quests,
            &mut acc,
            "boss_ethria_temple",
            &snap,
            now,
            false,
        )
        .unwrap();
        etheris_core::record_quest_enemy_kills(
            &mut character.quests,
            &mut acc,
            "mummified_swordsman",
            2,
            now,
        );
        character
            .quests
            .set_flag("boss_ethria_temple", "temple_entered", now);

        etheris_core::complete_quest_directly(&mut character.quests, &mut acc, "vinizi_mark", now);

        let doc = bson::to_document(&character).unwrap();
        let decoded: CharacterModel = bson::from_document(doc).unwrap();
        assert!(decoded.quests.is_active("boss_ethria_temple"));
        assert_eq!(decoded.quests.stage_index("boss_ethria_temple"), Some(1));
        assert_eq!(
            decoded
                .quests
                .get("boss_ethria_temple")
                .map(|p| p.stage_progress),
            Some(2)
        );
        assert!(decoded
            .quests
            .has_flag("boss_ethria_temple", "temple_entered"));
        assert!(decoded.quests.is_completed("vinizi_mark"));

        let acc_model = crate::account_model::AccountModel {
            id: ObjectId::new(),
            user_id: "7".into(),
            state: acc,
            version: 0,
        };
        let acc_doc = bson::to_document(&acc_model).unwrap();
        let acc_decoded: crate::account_model::AccountModel = bson::from_document(acc_doc).unwrap();
        assert!(acc_decoded
            .state
            .world_quests_completed
            .contains(&"vinizi_mark".to_string()));
        assert!(acc_decoded
            .state
            .discovered_lore
            .contains(&"vinizi_chronicles".to_string()));
    }

    #[test]
    fn test_character_model_legacy_defaults_and_revolution_roundtrip() {
        let mut character = CharacterModel::new(
            Id::new(88),
            "Eleanor".into(),
            vec![Personality::Courage],
            vec![SkillKind::SimpleCut, SkillKind::EtherFlow],
            Default::default(),
        );
        character.provisions = 7;
        character.active_grid = etheris_core::start_grid_session(
            etheris_core::GridSessionMode::Region(etheris_core::RegionId::AmeliaCitadel),
        );

        let doc = bson::to_document(&character).unwrap();
        let decoded: CharacterModel = bson::from_document(doc.clone()).unwrap();
        assert_eq!(decoded.provisions, 7);
        assert_eq!(decoded.party.members.len(), 1);
        assert!(decoded.active_grid.is_some());

        let echo = character.to_party_echo_summary("Derrotada na Cidadela".into());
        assert_eq!(echo.skills, vec!["simple_cut", "ether_flow"]);
        assert!(echo.appearance_summary.is_some());

        // Legacy doc without party, active_grid, active_battle, provisions
        let mut legacy_doc = doc;
        legacy_doc.remove("party");
        legacy_doc.remove("active_grid");
        legacy_doc.remove("active_battle");
        legacy_doc.remove("provisions");
        let legacy_decoded: CharacterModel = bson::from_document(legacy_doc).unwrap();
        assert_eq!(legacy_decoded.provisions, 10);
        assert!(legacy_decoded.party.members.is_empty());
        assert!(legacy_decoded.active_grid.is_none());
        assert!(legacy_decoded.active_battle.is_none());
    }
}
