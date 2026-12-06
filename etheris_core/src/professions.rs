use std::{collections::BTreeMap, fmt::Display};

use etheris_common::clear_string;
use serde::{Deserialize, Serialize};

use crate::world::{BiomeKind, RegionId};

pub const MAX_PROFESSION_LEVEL: u32 = 99;

pub fn xp_for_level(level: u32) -> u64 {
    if level <= 1 {
        return 0;
    }

    let clamped = level.min(MAX_PROFESSION_LEVEL);
    let mut points: u64 = 0;
    for l in 1..clamped {
        points =
            points.saturating_add((l as f64 + 300.0 * 2.0_f64.powf(l as f64 / 7.0)).floor() as u64);
    }

    points / 4
}

pub fn level_for_xp(xp: u64) -> u32 {
    let mut current = 1;
    for level in 2..=MAX_PROFESSION_LEVEL {
        if xp >= xp_for_level(level) {
            current = level;
        } else {
            break;
        }
    }
    current
}

pub fn xp_to_next_level(xp: u64) -> Option<u64> {
    let level = level_for_xp(xp);
    if level >= MAX_PROFESSION_LEVEL {
        None
    } else {
        Some(xp_for_level(level + 1).saturating_sub(xp))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProfessionCategory {
    Gathering,
    Production,
    Support,
}

impl ProfessionCategory {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Gathering => "Coleta",
            Self::Production => "Produção",
            Self::Support => "Suporte",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ProfessionKind {
    Mining,
    Woodcutting,
    Fishing,
    Herbalism,
    Hunting,
    Smithing,
    Cooking,
    AlchemyCrafting,
    Astrology,
}

impl ProfessionKind {
    pub const ALL: [ProfessionKind; 9] = [
        Self::Mining,
        Self::Woodcutting,
        Self::Fishing,
        Self::Herbalism,
        Self::Hunting,
        Self::Smithing,
        Self::Cooking,
        Self::AlchemyCrafting,
        Self::Astrology,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Mining => "mining",
            Self::Woodcutting => "woodcutting",
            Self::Fishing => "fishing",
            Self::Herbalism => "herbalism",
            Self::Hunting => "hunting",
            Self::Smithing => "smithing",
            Self::Cooking => "cooking",
            Self::AlchemyCrafting => "alchemy_crafting",
            Self::Astrology => "astrology",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Mining => "Mineração",
            Self::Woodcutting => "Corte de Madeira",
            Self::Fishing => "Pesca",
            Self::Herbalism => "Herborismo",
            Self::Hunting => "Rastreio & Caça",
            Self::Smithing => "Ferraria",
            Self::Cooking => "Culinária",
            Self::AlchemyCrafting => "Alquimia & Artesanato",
            Self::Astrology => "Astrologia Etérea",
        }
    }

    pub const fn emoji(self) -> &'static str {
        match self {
            Self::Mining => "⛏️",
            Self::Woodcutting => "🪓",
            Self::Fishing => "🎣",
            Self::Herbalism => "🌿",
            Self::Hunting => "🏹",
            Self::Smithing => "⚒️",
            Self::Cooking => "🍳",
            Self::AlchemyCrafting => "⚗️",
            Self::Astrology => "🔮",
        }
    }

    pub const fn category(self) -> ProfessionCategory {
        match self {
            Self::Mining | Self::Woodcutting | Self::Fishing | Self::Herbalism | Self::Hunting => {
                ProfessionCategory::Gathering
            }
            Self::Smithing | Self::Cooking | Self::AlchemyCrafting => {
                ProfessionCategory::Production
            }
            Self::Astrology => ProfessionCategory::Support,
        }
    }

    pub fn from_str_flexible(input: &str) -> Option<Self> {
        let normalized = clear_string(input.trim());
        match normalized.as_str() {
            "mining" | "mineracao" | "minerar" | "minerio" => Some(Self::Mining),
            "woodcutting" | "corte de madeira" | "madeira" | "lenhador" | "corte" => {
                Some(Self::Woodcutting)
            }
            "fishing" | "pesca" | "pescar" | "peixe" => Some(Self::Fishing),
            "herbalism" | "herborismo" | "ervas" | "erva" | "colheita" => Some(Self::Herbalism),
            "hunting" | "rastreio" | "caca" | "cacar" | "rastreio & caca" | "rastreio e caca" => {
                Some(Self::Hunting)
            }
            "smithing" | "ferraria" | "forja" | "forjar" | "ferreiro" => Some(Self::Smithing),
            "cooking" | "culinaria" | "cozinha" | "cozinhar" => Some(Self::Cooking),
            "alchemy_crafting"
            | "alchemy"
            | "crafting"
            | "alquimia"
            | "artesanato"
            | "alquimia & artesanato"
            | "alquimia e artesanato" => Some(Self::AlchemyCrafting),
            "astrology" | "astrologia" | "astrologia eterea" | "estrelas" => Some(Self::Astrology),
            _ => None,
        }
    }
}

impl Display for ProfessionKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemStackSpec {
    pub item_id: &'static str,
    pub quantity: usize,
}

impl ItemStackSpec {
    pub const fn new(item_id: &'static str, quantity: usize) -> Self {
        Self { item_id, quantity }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SecondaryDropSpec {
    pub item_id: &'static str,
    pub chance: f64,
}

impl SecondaryDropSpec {
    pub const fn new(item_id: &'static str, chance: f64) -> Self {
        Self { item_id, chance }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProfessionAction {
    pub id: &'static str,
    pub profession: ProfessionKind,
    pub display_name: &'static str,
    pub required_level: u32,
    pub base_interval_ms: u64,
    pub base_xp: u64,
    pub base_mastery_xp: u64,
    pub allowed_biomes: &'static [BiomeKind],
    pub inputs: &'static [ItemStackSpec],
    pub output_item_id: &'static str,
    pub output_quantity: usize,
    pub secondary_drop: Option<SecondaryDropSpec>,
}

impl ProfessionAction {
    pub fn is_available_in_biome(self, biome: BiomeKind) -> bool {
        self.allowed_biomes.is_empty() || self.allowed_biomes.contains(&biome)
    }

    pub fn is_available_in_region(self, region: RegionId) -> bool {
        self.is_available_in_biome(region.biome())
    }
}

pub const ALL_PROFESSION_ACTIONS: &[ProfessionAction] = &[
    // --- Mining (7) ---
    ProfessionAction {
        id: "mine_copper",
        profession: ProfessionKind::Mining,
        display_name: "Minério de Cobre",
        required_level: 1,
        base_interval_ms: 4000,
        base_xp: 18,
        base_mastery_xp: 20,
        allowed_biomes: &[BiomeKind::Plains, BiomeKind::Savannah, BiomeKind::Mountains],
        inputs: &[],
        output_item_id: "copper_ore",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("stone", 0.35)),
    },
    ProfessionAction {
        id: "mine_tin",
        profession: ProfessionKind::Mining,
        display_name: "Minério de Estanho",
        required_level: 10,
        base_interval_ms: 4500,
        base_xp: 28,
        base_mastery_xp: 26,
        allowed_biomes: &[BiomeKind::Plains, BiomeKind::Forest, BiomeKind::Mountains],
        inputs: &[],
        output_item_id: "tin_ore",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("stone", 0.25)),
    },
    ProfessionAction {
        id: "mine_coal",
        profession: ProfessionKind::Mining,
        display_name: "Minério de Carvão",
        required_level: 20,
        base_interval_ms: 5000,
        base_xp: 42,
        base_mastery_xp: 34,
        allowed_biomes: &[BiomeKind::Forest, BiomeKind::Swamp, BiomeKind::Mountains],
        inputs: &[],
        output_item_id: "coal_ore",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "mine_iron",
        profession: ProfessionKind::Mining,
        display_name: "Minério de Ferro",
        required_level: 30,
        base_interval_ms: 5500,
        base_xp: 62,
        base_mastery_xp: 44,
        allowed_biomes: &[BiomeKind::Mountains, BiomeKind::Savannah, BiomeKind::Tundra],
        inputs: &[],
        output_item_id: "iron_ore",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("coal_ore", 0.15)),
    },
    ProfessionAction {
        id: "mine_lead",
        profession: ProfessionKind::Mining,
        display_name: "Minério de Chumbo",
        required_level: 40,
        base_interval_ms: 6000,
        base_xp: 85,
        base_mastery_xp: 56,
        allowed_biomes: &[BiomeKind::Swamp, BiomeKind::Desert, BiomeKind::Mountains],
        inputs: &[],
        output_item_id: "lead_ore",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "mine_gold",
        profession: ProfessionKind::Mining,
        display_name: "Minério de Ouro",
        required_level: 55,
        base_interval_ms: 7000,
        base_xp: 125,
        base_mastery_xp: 75,
        allowed_biomes: &[BiomeKind::Desert, BiomeKind::Mountains, BiomeKind::Citadel],
        inputs: &[],
        output_item_id: "gold_ore",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("lead_ore", 0.15)),
    },
    ProfessionAction {
        id: "mine_diamond",
        profession: ProfessionKind::Mining,
        display_name: "Minério de Diamante",
        required_level: 75,
        base_interval_ms: 8500,
        base_xp: 210,
        base_mastery_xp: 110,
        allowed_biomes: &[
            BiomeKind::Mountains,
            BiomeKind::Tundra,
            BiomeKind::Citadel,
            BiomeKind::Rift,
        ],
        inputs: &[],
        output_item_id: "diamond_ore",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("gold_ore", 0.10)),
    },
    ProfessionAction {
        id: "mine_citadel_relics",
        profession: ProfessionKind::Mining,
        display_name: "Fragmentos da Cidadela",
        required_level: 82,
        base_interval_ms: 8800,
        base_xp: 245,
        base_mastery_xp: 125,
        allowed_biomes: &[BiomeKind::Citadel],
        inputs: &[],
        output_item_id: "amelia_crown_shard",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("gold_ore", 0.20)),
    },
    ProfessionAction {
        id: "mine_rift_essence",
        profession: ProfessionKind::Mining,
        display_name: "Veio da Fenda Etérea",
        required_level: 88,
        base_interval_ms: 9200,
        base_xp: 280,
        base_mastery_xp: 140,
        allowed_biomes: &[BiomeKind::Rift],
        inputs: &[],
        output_item_id: "rift_essence",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("ether_dust", 0.25)),
    },
    // --- Woodcutting (4) ---
    ProfessionAction {
        id: "chop_common",
        profession: ProfessionKind::Woodcutting,
        display_name: "Tronco Comum",
        required_level: 1,
        base_interval_ms: 4000,
        base_xp: 18,
        base_mastery_xp: 20,
        allowed_biomes: &[BiomeKind::Plains, BiomeKind::Forest, BiomeKind::Savannah],
        inputs: &[],
        output_item_id: "raw_trunk",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("stick", 0.30)),
    },
    ProfessionAction {
        id: "chop_oak",
        profession: ProfessionKind::Woodcutting,
        display_name: "Carvalho Antigo",
        required_level: 20,
        base_interval_ms: 5000,
        base_xp: 45,
        base_mastery_xp: 36,
        allowed_biomes: &[BiomeKind::Forest, BiomeKind::Savannah],
        inputs: &[],
        output_item_id: "oak_log",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("raw_trunk", 0.20)),
    },
    ProfessionAction {
        id: "chop_willow",
        profession: ProfessionKind::Woodcutting,
        display_name: "Salgueiro do Pântano",
        required_level: 40,
        base_interval_ms: 6000,
        base_xp: 88,
        base_mastery_xp: 58,
        allowed_biomes: &[BiomeKind::Swamp, BiomeKind::Forest],
        inputs: &[],
        output_item_id: "swamp_willow_log",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "chop_etherwood",
        profession: ProfessionKind::Woodcutting,
        display_name: "Árvore Etérea",
        required_level: 65,
        base_interval_ms: 7500,
        base_xp: 165,
        base_mastery_xp: 92,
        allowed_biomes: &[
            BiomeKind::EtherealForest,
            BiomeKind::Tundra,
            BiomeKind::Citadel,
            BiomeKind::Rift,
        ],
        inputs: &[],
        output_item_id: "ether_wood_log",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("ether_dust", 0.10)),
    },
    ProfessionAction {
        id: "chop_citadel_timber",
        profession: ProfessionKind::Woodcutting,
        display_name: "Vigas Ancestrais da Cidadela",
        required_level: 82,
        base_interval_ms: 8400,
        base_xp: 235,
        base_mastery_xp: 120,
        allowed_biomes: &[BiomeKind::Citadel, BiomeKind::Rift],
        inputs: &[],
        output_item_id: "ether_wood_log",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("rift_essence", 0.15)),
    },
    // --- Fishing (5) ---
    ProfessionAction {
        id: "fish_common",
        profession: ProfessionKind::Fishing,
        display_name: "Pesca de Riacho",
        required_level: 1,
        base_interval_ms: 4200,
        base_xp: 18,
        base_mastery_xp: 20,
        allowed_biomes: &[BiomeKind::Plains, BiomeKind::Forest, BiomeKind::Swamp],
        inputs: &[],
        output_item_id: "common_fish",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "fish_green",
        profession: ProfessionKind::Fishing,
        display_name: "Peixe-Verde do Lodo",
        required_level: 20,
        base_interval_ms: 5200,
        base_xp: 46,
        base_mastery_xp: 38,
        allowed_biomes: &[BiomeKind::Swamp, BiomeKind::Forest],
        inputs: &[],
        output_item_id: "green_fish",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "fish_tropical",
        profession: ProfessionKind::Fishing,
        display_name: "Peixe-Tropical de Oásis",
        required_level: 35,
        base_interval_ms: 5800,
        base_xp: 76,
        base_mastery_xp: 52,
        allowed_biomes: &[BiomeKind::Savannah, BiomeKind::Desert],
        inputs: &[],
        output_item_id: "tropical_fish",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "fish_frost_salmon",
        profession: ProfessionKind::Fishing,
        display_name: "Salmão Glacial",
        required_level: 55,
        base_interval_ms: 7000,
        base_xp: 130,
        base_mastery_xp: 78,
        allowed_biomes: &[BiomeKind::Tundra, BiomeKind::Mountains],
        inputs: &[],
        output_item_id: "frost_salmon",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "fish_ether_eel",
        profession: ProfessionKind::Fishing,
        display_name: "Enguia Etérea",
        required_level: 75,
        base_interval_ms: 8200,
        base_xp: 215,
        base_mastery_xp: 115,
        allowed_biomes: &[
            BiomeKind::EtherealForest,
            BiomeKind::Citadel,
            BiomeKind::Rift,
        ],
        inputs: &[],
        output_item_id: "ether_eel",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("stardust", 0.12)),
    },
    ProfessionAction {
        id: "fish_rift_leviathan",
        profession: ProfessionKind::Fishing,
        display_name: "Enguia Abissal da Fenda",
        required_level: 85,
        base_interval_ms: 8800,
        base_xp: 255,
        base_mastery_xp: 130,
        allowed_biomes: &[BiomeKind::Rift, BiomeKind::Citadel],
        inputs: &[],
        output_item_id: "ether_eel",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("rift_essence", 0.18)),
    },
    // --- Herbalism (5) ---
    ProfessionAction {
        id: "herb_wheat",
        profession: ProfessionKind::Herbalism,
        display_name: "Colheita de Trigo",
        required_level: 1,
        base_interval_ms: 3800,
        base_xp: 16,
        base_mastery_xp: 20,
        allowed_biomes: &[BiomeKind::Plains],
        inputs: &[],
        output_item_id: "wheat",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "herb_sunleaf",
        profession: ProfessionKind::Herbalism,
        display_name: "Folha Solar",
        required_level: 15,
        base_interval_ms: 4800,
        base_xp: 36,
        base_mastery_xp: 32,
        allowed_biomes: &[BiomeKind::Plains, BiomeKind::Savannah, BiomeKind::Desert],
        inputs: &[],
        output_item_id: "sunleaf_herb",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "herb_marsh_moss",
        profession: ProfessionKind::Herbalism,
        display_name: "Musgo do Pântano",
        required_level: 35,
        base_interval_ms: 5800,
        base_xp: 74,
        base_mastery_xp: 50,
        allowed_biomes: &[BiomeKind::Swamp, BiomeKind::Forest],
        inputs: &[],
        output_item_id: "marsh_moss",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "herb_frost_lotus",
        profession: ProfessionKind::Herbalism,
        display_name: "Lótus Glacial",
        required_level: 55,
        base_interval_ms: 7000,
        base_xp: 128,
        base_mastery_xp: 76,
        allowed_biomes: &[BiomeKind::Tundra, BiomeKind::Mountains],
        inputs: &[],
        output_item_id: "frost_lotus",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "herb_ether_blossom",
        profession: ProfessionKind::Herbalism,
        display_name: "Flor de Éter",
        required_level: 75,
        base_interval_ms: 8200,
        base_xp: 210,
        base_mastery_xp: 112,
        allowed_biomes: &[
            BiomeKind::EtherealForest,
            BiomeKind::Citadel,
            BiomeKind::Rift,
        ],
        inputs: &[],
        output_item_id: "ether_blossom",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("stardust", 0.10)),
    },
    ProfessionAction {
        id: "herb_veil_bloom",
        profession: ProfessionKind::Herbalism,
        display_name: "Flor do Véu Primordial",
        required_level: 85,
        base_interval_ms: 8600,
        base_xp: 250,
        base_mastery_xp: 128,
        allowed_biomes: &[BiomeKind::Rift, BiomeKind::Citadel],
        inputs: &[],
        output_item_id: "ether_blossom",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("stardust", 0.22)),
    },
    // --- Hunting (5) ---
    ProfessionAction {
        id: "hunt_small_game",
        profession: ProfessionKind::Hunting,
        display_name: "Caça Miúda",
        required_level: 1,
        base_interval_ms: 4500,
        base_xp: 20,
        base_mastery_xp: 22,
        allowed_biomes: &[BiomeKind::Plains, BiomeKind::Forest],
        inputs: &[],
        output_item_id: "chicken_meat",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("raw_hide", 0.45)),
    },
    ProfessionAction {
        id: "hunt_plains_boar",
        profession: ProfessionKind::Hunting,
        display_name: "Javali da Campina",
        required_level: 20,
        base_interval_ms: 5500,
        base_xp: 48,
        base_mastery_xp: 38,
        allowed_biomes: &[BiomeKind::Plains, BiomeKind::Savannah, BiomeKind::Forest],
        inputs: &[],
        output_item_id: "beef",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("bone", 0.35)),
    },
    ProfessionAction {
        id: "hunt_desert_scorpion",
        profession: ProfessionKind::Hunting,
        display_name: "Escorpião das Dunas",
        required_level: 40,
        base_interval_ms: 6400,
        base_xp: 92,
        base_mastery_xp: 60,
        allowed_biomes: &[BiomeKind::Desert, BiomeKind::Savannah],
        inputs: &[],
        output_item_id: "scorpion_fang",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("raw_hide", 0.30)),
    },
    ProfessionAction {
        id: "hunt_tundra_beast",
        profession: ProfessionKind::Hunting,
        display_name: "Fera da Tundra",
        required_level: 60,
        base_interval_ms: 7400,
        base_xp: 155,
        base_mastery_xp: 88,
        allowed_biomes: &[BiomeKind::Tundra, BiomeKind::Mountains],
        inputs: &[],
        output_item_id: "thick_pelt",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("bacon", 0.35)),
    },
    ProfessionAction {
        id: "hunt_ether_stalker",
        profession: ProfessionKind::Hunting,
        display_name: "Espreitador Etéreo",
        required_level: 80,
        base_interval_ms: 8600,
        base_xp: 240,
        base_mastery_xp: 125,
        allowed_biomes: &[
            BiomeKind::EtherealForest,
            BiomeKind::Citadel,
            BiomeKind::Rift,
        ],
        inputs: &[],
        output_item_id: "ether_sinew",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("bone", 0.25)),
    },
    ProfessionAction {
        id: "hunt_veil_prowler",
        profession: ProfessionKind::Hunting,
        display_name: "Predador do Véu",
        required_level: 88,
        base_interval_ms: 9200,
        base_xp: 290,
        base_mastery_xp: 145,
        allowed_biomes: &[BiomeKind::Rift, BiomeKind::Citadel],
        inputs: &[],
        output_item_id: "abnegation_veil_cloth",
        output_quantity: 1,
        secondary_drop: Some(SecondaryDropSpec::new("ether_sinew", 0.30)),
    },
    // --- Smithing (8) ---
    ProfessionAction {
        id: "smith_coal",
        profession: ProfessionKind::Smithing,
        display_name: "Refinar Carvão",
        required_level: 1,
        base_interval_ms: 3500,
        base_xp: 16,
        base_mastery_xp: 20,
        allowed_biomes: &[],
        inputs: &[ItemStackSpec::new("coal_ore", 2)],
        output_item_id: "coal",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "smith_copper_bar",
        profession: ProfessionKind::Smithing,
        display_name: "Barra de Cobre",
        required_level: 1,
        base_interval_ms: 4000,
        base_xp: 22,
        base_mastery_xp: 24,
        allowed_biomes: &[],
        inputs: &[ItemStackSpec::new("copper_ore", 2)],
        output_item_id: "copper_bar",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "smith_bronze_bar",
        profession: ProfessionKind::Smithing,
        display_name: "Barra de Bronze",
        required_level: 15,
        base_interval_ms: 4500,
        base_xp: 42,
        base_mastery_xp: 36,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("copper_ore", 1),
            ItemStackSpec::new("tin_ore", 1),
            ItemStackSpec::new("coal", 1),
        ],
        output_item_id: "bronze_bar",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "smith_iron_bar",
        profession: ProfessionKind::Smithing,
        display_name: "Barra de Ferro",
        required_level: 30,
        base_interval_ms: 5000,
        base_xp: 70,
        base_mastery_xp: 50,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("iron_ore", 2),
            ItemStackSpec::new("coal", 1),
        ],
        output_item_id: "iron_bar",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "smith_silver_bar",
        profession: ProfessionKind::Smithing,
        display_name: "Barra de Prata",
        required_level: 40,
        base_interval_ms: 5500,
        base_xp: 96,
        base_mastery_xp: 62,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("tin_ore", 1),
            ItemStackSpec::new("lead_ore", 1),
            ItemStackSpec::new("coal", 1),
        ],
        output_item_id: "silver_bar",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "smith_steel_bar",
        profession: ProfessionKind::Smithing,
        display_name: "Barra de Aço",
        required_level: 50,
        base_interval_ms: 6200,
        base_xp: 130,
        base_mastery_xp: 78,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("iron_bar", 2),
            ItemStackSpec::new("coal", 2),
        ],
        output_item_id: "steel_bar",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "smith_gold_bar",
        profession: ProfessionKind::Smithing,
        display_name: "Barra de Ouro",
        required_level: 65,
        base_interval_ms: 7000,
        base_xp: 180,
        base_mastery_xp: 98,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("gold_ore", 2),
            ItemStackSpec::new("coal", 2),
        ],
        output_item_id: "gold_bar",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "smith_ethereal_ingot",
        profession: ProfessionKind::Smithing,
        display_name: "Lingote Etéreo",
        required_level: 80,
        base_interval_ms: 8500,
        base_xp: 280,
        base_mastery_xp: 140,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("diamond_ore", 1),
            ItemStackSpec::new("gold_bar", 1),
            ItemStackSpec::new("ether_dust", 2),
        ],
        output_item_id: "ethereal_ingot",
        output_quantity: 1,
        secondary_drop: None,
    },
    // --- Cooking (6) ---
    ProfessionAction {
        id: "cook_bread",
        profession: ProfessionKind::Cooking,
        display_name: "Assar Pão",
        required_level: 1,
        base_interval_ms: 3500,
        base_xp: 20,
        base_mastery_xp: 22,
        allowed_biomes: &[],
        inputs: &[ItemStackSpec::new("wheat", 3)],
        output_item_id: "bread",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "cook_grilled_fish",
        profession: ProfessionKind::Cooking,
        display_name: "Peixe Grelhado",
        required_level: 10,
        base_interval_ms: 4000,
        base_xp: 34,
        base_mastery_xp: 30,
        allowed_biomes: &[],
        inputs: &[ItemStackSpec::new("common_fish", 1)],
        output_item_id: "grilled_fish",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "cook_roast_steak",
        profession: ProfessionKind::Cooking,
        display_name: "Bife Assado",
        required_level: 25,
        base_interval_ms: 4800,
        base_xp: 64,
        base_mastery_xp: 46,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("beef", 1),
            ItemStackSpec::new("sunleaf_herb", 1),
        ],
        output_item_id: "roast_steak",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "cook_seafood_stew",
        profession: ProfessionKind::Cooking,
        display_name: "Ensopado do Mar",
        required_level: 45,
        base_interval_ms: 5800,
        base_xp: 115,
        base_mastery_xp: 70,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("green_fish", 1),
            ItemStackSpec::new("tropical_fish", 1),
            ItemStackSpec::new("marsh_moss", 1),
        ],
        output_item_id: "seafood_stew",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "cook_hunter_ration",
        profession: ProfessionKind::Cooking,
        display_name: "Ração do Caçador",
        required_level: 60,
        base_interval_ms: 6800,
        base_xp: 175,
        base_mastery_xp: 96,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("bacon", 1),
            ItemStackSpec::new("bread", 1),
            ItemStackSpec::new("frost_lotus", 1),
        ],
        output_item_id: "hunter_ration",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "cook_ether_feast",
        profession: ProfessionKind::Cooking,
        display_name: "Banquete Etéreo",
        required_level: 80,
        base_interval_ms: 8000,
        base_xp: 275,
        base_mastery_xp: 135,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("ether_eel", 1),
            ItemStackSpec::new("frost_salmon", 1),
            ItemStackSpec::new("ether_blossom", 1),
        ],
        output_item_id: "ether_feast",
        output_quantity: 2,
        secondary_drop: None,
    },
    // --- Alchemy & Crafting (8) ---
    ProfessionAction {
        id: "craft_plank",
        profession: ProfessionKind::AlchemyCrafting,
        display_name: "Serrar Tábuas",
        required_level: 1,
        base_interval_ms: 3500,
        base_xp: 18,
        base_mastery_xp: 20,
        allowed_biomes: &[],
        inputs: &[ItemStackSpec::new("raw_trunk", 1)],
        output_item_id: "plank",
        output_quantity: 3,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "craft_tool_handle",
        profession: ProfessionKind::AlchemyCrafting,
        display_name: "Cabo de Ferramenta",
        required_level: 10,
        base_interval_ms: 4000,
        base_xp: 32,
        base_mastery_xp: 28,
        allowed_biomes: &[],
        inputs: &[ItemStackSpec::new("plank", 2)],
        output_item_id: "tool_handle",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "craft_treated_leather",
        profession: ProfessionKind::AlchemyCrafting,
        display_name: "Couro Tratado",
        required_level: 20,
        base_interval_ms: 4800,
        base_xp: 56,
        base_mastery_xp: 42,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("raw_hide", 2),
            ItemStackSpec::new("oak_log", 1),
        ],
        output_item_id: "treated_leather",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "alchemy_healing_potion",
        profession: ProfessionKind::AlchemyCrafting,
        display_name: "Poção de Resistência",
        required_level: 25,
        base_interval_ms: 5000,
        base_xp: 68,
        base_mastery_xp: 48,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("sunleaf_herb", 2),
            ItemStackSpec::new("marsh_moss", 1),
        ],
        output_item_id: "healing_potion",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "craft_hardwood_plank",
        profession: ProfessionKind::AlchemyCrafting,
        display_name: "Tábua Reforçada",
        required_level: 35,
        base_interval_ms: 5500,
        base_xp: 88,
        base_mastery_xp: 58,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("oak_log", 1),
            ItemStackSpec::new("swamp_willow_log", 1),
        ],
        output_item_id: "hardwood_plank",
        output_quantity: 2,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "alchemy_ether_dust",
        profession: ProfessionKind::AlchemyCrafting,
        display_name: "Sintetizar Pó Etéreo",
        required_level: 45,
        base_interval_ms: 6000,
        base_xp: 120,
        base_mastery_xp: 74,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("ether_blossom", 2),
            ItemStackSpec::new("stardust", 1),
        ],
        output_item_id: "ether_dust",
        output_quantity: 2,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "alchemy_ether_elixir",
        profession: ProfessionKind::AlchemyCrafting,
        display_name: "Elixir de Éter",
        required_level: 55,
        base_interval_ms: 6800,
        base_xp: 165,
        base_mastery_xp: 94,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("frost_lotus", 2),
            ItemStackSpec::new("ether_dust", 2),
        ],
        output_item_id: "ether_elixir",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "alchemy_vital_tonic",
        profession: ProfessionKind::AlchemyCrafting,
        display_name: "Tônico Vital",
        required_level: 75,
        base_interval_ms: 8000,
        base_xp: 260,
        base_mastery_xp: 130,
        allowed_biomes: &[],
        inputs: &[
            ItemStackSpec::new("healing_potion", 1),
            ItemStackSpec::new("ether_elixir", 1),
            ItemStackSpec::new("ether_sinew", 1),
            ItemStackSpec::new("stardust", 2),
        ],
        output_item_id: "vital_tonic",
        output_quantity: 2,
        secondary_drop: None,
    },
    // --- Astrology (5) ---
    ProfessionAction {
        id: "constellation_vela",
        profession: ProfessionKind::Astrology,
        display_name: "Constelação da Vela do Viajante",
        required_level: 1,
        base_interval_ms: 4500,
        base_xp: 22,
        base_mastery_xp: 26,
        allowed_biomes: &[],
        inputs: &[],
        output_item_id: "stardust",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "constellation_forja",
        profession: ProfessionKind::Astrology,
        display_name: "Constelação da Forja Celeste",
        required_level: 15,
        base_interval_ms: 5200,
        base_xp: 44,
        base_mastery_xp: 38,
        allowed_biomes: &[],
        inputs: &[],
        output_item_id: "stardust",
        output_quantity: 1,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "constellation_mare",
        profession: ProfessionKind::Astrology,
        display_name: "Constelação da Maré Esmeralda",
        required_level: 30,
        base_interval_ms: 6000,
        base_xp: 76,
        base_mastery_xp: 54,
        allowed_biomes: &[],
        inputs: &[],
        output_item_id: "stardust",
        output_quantity: 2,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "constellation_fenix",
        profession: ProfessionKind::Astrology,
        display_name: "Constelação da Fênix Etérea",
        required_level: 50,
        base_interval_ms: 7000,
        base_xp: 135,
        base_mastery_xp: 82,
        allowed_biomes: &[],
        inputs: &[],
        output_item_id: "stardust",
        output_quantity: 2,
        secondary_drop: None,
    },
    ProfessionAction {
        id: "constellation_eclipse",
        profession: ProfessionKind::Astrology,
        display_name: "Constelação do Eclipse Primordial",
        required_level: 75,
        base_interval_ms: 8200,
        base_xp: 225,
        base_mastery_xp: 120,
        allowed_biomes: &[],
        inputs: &[],
        output_item_id: "stardust",
        output_quantity: 3,
        secondary_drop: Some(SecondaryDropSpec::new("ether_dust", 0.15)),
    },
];

pub fn actions_for_profession(profession: ProfessionKind) -> Vec<&'static ProfessionAction> {
    ALL_PROFESSION_ACTIONS
        .iter()
        .filter(|a| a.profession == profession)
        .collect()
}

pub fn get_action(action_id: &str) -> Option<&'static ProfessionAction> {
    ALL_PROFESSION_ACTIONS.iter().find(|a| a.id == action_id)
}

pub fn find_action_in_profession(
    profession: ProfessionKind,
    query: &str,
) -> Option<&'static ProfessionAction> {
    let trimmed = query.trim();
    if let Some(exact) = ALL_PROFESSION_ACTIONS
        .iter()
        .find(|a| a.profession == profession && a.id == trimmed)
    {
        return Some(exact);
    }

    let normalized = clear_string(trimmed);
    if normalized.is_empty() {
        return None;
    }

    ALL_PROFESSION_ACTIONS
        .iter()
        .find(|a| {
            a.profession == profession
                && (clear_string(a.id) == normalized || clear_string(a.display_name) == normalized)
        })
        .or_else(|| {
            ALL_PROFESSION_ACTIONS.iter().find(|a| {
                a.profession == profession
                    && (clear_string(a.display_name).contains(&normalized)
                        || clear_string(a.id).contains(&normalized))
            })
        })
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CharacterProfessions {
    pub xp: BTreeMap<String, u64>,
}

impl CharacterProfessions {
    pub fn xp(&self, profession: ProfessionKind) -> u64 {
        self.xp.get(profession.key()).copied().unwrap_or(0)
    }

    pub fn level(&self, profession: ProfessionKind) -> u32 {
        level_for_xp(self.xp(profession))
    }

    pub fn add_xp(&mut self, profession: ProfessionKind, amount: u64) -> (u32, u32) {
        let before_xp = self.xp(profession);
        let before_level = level_for_xp(before_xp);
        let after_xp = before_xp.saturating_add(amount);
        self.xp.insert(profession.key().to_string(), after_xp);
        let after_level = level_for_xp(after_xp);
        (before_level, after_level)
    }

    pub fn total_level(&self) -> u32 {
        ProfessionKind::ALL.iter().map(|p| self.level(*p)).sum()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn test_xp_curve_is_strictly_monotonic_from_1_to_99() {
        assert_eq!(xp_for_level(0), 0);
        assert_eq!(xp_for_level(1), 0);
        assert_eq!(level_for_xp(0), 1);

        let mut prev = 0;
        for lv in 2..=MAX_PROFESSION_LEVEL {
            let req = xp_for_level(lv);
            assert!(req > prev, "Level {lv} XP {req} must exceed {prev}");
            assert_eq!(level_for_xp(req - 1), lv - 1);
            assert_eq!(level_for_xp(req), lv);
            prev = req;
        }

        assert_eq!(level_for_xp(u64::MAX), MAX_PROFESSION_LEVEL);
        assert_eq!(xp_to_next_level(xp_for_level(MAX_PROFESSION_LEVEL)), None);
        assert!(xp_to_next_level(0).is_some());
    }

    #[test]
    fn test_all_profession_actions_unique_ids_and_valid_ranges() {
        assert_eq!(ALL_PROFESSION_ACTIONS.len(), 59);
        let mut ids = HashSet::new();

        for action in ALL_PROFESSION_ACTIONS {
            assert!(ids.insert(action.id), "Duplicate action id: {}", action.id);
            assert!(action.required_level >= 1 && action.required_level <= MAX_PROFESSION_LEVEL);
            assert!(action.base_interval_ms >= 1500);
            assert!(action.base_xp > 0);
            assert!(action.base_mastery_xp > 0);
            assert!(action.output_quantity >= 1);
        }

        for prof in ProfessionKind::ALL {
            assert!(
                !actions_for_profession(prof).is_empty(),
                "Profession {prof:?} has no actions"
            );
        }

        for region in RegionId::ALL {
            if !region.is_city() {
                let gathering_count = ALL_PROFESSION_ACTIONS
                    .iter()
                    .filter(|a| {
                        a.profession.category() == ProfessionCategory::Gathering
                            && a.is_available_in_region(region)
                    })
                    .count();
                let min_expected = match region.biome() {
                    BiomeKind::Citadel | BiomeKind::Rift => 5,
                    _ => 4,
                };
                assert!(
                    gathering_count >= min_expected,
                    "Region {:?} should have at least {} gathering nodes, found {}",
                    region,
                    min_expected,
                    gathering_count
                );
            }
        }
    }

    #[test]
    fn test_all_9_professions_have_lv1_action_accessible_from_greenagis() {
        for prof in ProfessionKind::ALL {
            let lv1_actions = actions_for_profession(prof)
                .into_iter()
                .filter(|a| a.required_level == 1 && a.is_available_in_region(RegionId::Greenagis))
                .collect::<Vec<_>>();
            assert!(
                !lv1_actions.is_empty(),
                "Profession {prof:?} has no level 1 action accessible from Greenagis"
            );
        }
    }

    #[test]
    fn test_profession_from_str_flexible() {
        assert_eq!(
            ProfessionKind::from_str_flexible("Mineração"),
            Some(ProfessionKind::Mining)
        );
        assert_eq!(
            ProfessionKind::from_str_flexible("mineracao"),
            Some(ProfessionKind::Mining)
        );
        assert_eq!(
            ProfessionKind::from_str_flexible("Culinária"),
            Some(ProfessionKind::Cooking)
        );
        assert_eq!(
            ProfessionKind::from_str_flexible("Alquimia & Artesanato"),
            Some(ProfessionKind::AlchemyCrafting)
        );
        assert_eq!(
            ProfessionKind::from_str_flexible("astrology"),
            Some(ProfessionKind::Astrology)
        );
        assert_eq!(ProfessionKind::from_str_flexible("desconhecida"), None);
    }

    #[test]
    fn test_character_professions_add_xp_levels_up() {
        let mut profs = CharacterProfessions::default();
        assert_eq!(profs.total_level(), 9);
        let req_lv2 = xp_for_level(2);
        let (before, after) = profs.add_xp(ProfessionKind::Mining, req_lv2);
        assert_eq!(before, 1);
        assert_eq!(after, 2);
        assert_eq!(profs.total_level(), 10);
    }
}
