use std::fmt::Display;

use chrono::{DateTime, Utc};
use etheris_common::clear_string;
use serde::{Deserialize, Serialize};

use crate::{combat_v2::BattleAnomaly, world::RegionId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DungeonWaveDef {
    pub name: &'static str,
    pub enemy_ids: &'static [&'static str],
    pub boss_barrier_override: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DungeonChestDrop {
    pub item_id: &'static str,
    pub min_qty: usize,
    pub max_qty: usize,
    pub chance_pct: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DungeonDefinition {
    pub id: &'static str,
    pub display_name: &'static str,
    pub emoji: &'static str,
    pub tier: u8,
    pub region: RegionId,
    pub recommended_pl: i64,
    pub ap_cost: u32,
    pub anomaly: BattleAnomaly,
    pub waves: &'static [DungeonWaveDef],
    pub chest_orbs: (i64, i64),
    pub chest_xp: (u32, u32),
    pub chest_drops: &'static [DungeonChestDrop],
    pub relic_boss_key: &'static str,
    pub relic_repeat_chance_pct: u8,
}

pub const ALL_DUNGEONS: &[DungeonDefinition] = &[
    DungeonDefinition {
        id: "rat_catacombs",
        display_name: "Catacumbas dos Ratos",
        emoji: "🐀",
        tier: 1,
        region: RegionId::Greenagis,
        recommended_pl: 60,
        ap_cost: 2,
        anomaly: BattleAnomaly::ToxicMiasma,
        waves: &[
            DungeonWaveDef {
                name: "Túneis Superiores",
                enemy_ids: &["giant_rat", "giant_rat"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Câmara de Esgoto",
                enemy_ids: &["greenagis_mutant", "novice_bandit"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Trono de Garhyan (Boss)",
                enemy_ids: &["garhyan"],
                boss_barrier_override: 160,
            },
        ],
        chest_orbs: (250, 450),
        chest_xp: (180, 280),
        chest_drops: &[
            DungeonChestDrop {
                item_id: "iron_bar",
                min_qty: 2,
                max_qty: 4,
                chance_pct: 100,
            },
            DungeonChestDrop {
                item_id: "healing_potion",
                min_qty: 1,
                max_qty: 2,
                chance_pct: 80,
            },
        ],
        relic_boss_key: "garhyan",
        relic_repeat_chance_pct: 35,
    },
    DungeonDefinition {
        id: "sunken_bastion",
        display_name: "Bastião Afundado",
        emoji: "🏚️",
        tier: 2,
        region: RegionId::Murkswamp,
        recommended_pl: 150,
        ap_cost: 2,
        anomaly: BattleAnomaly::ToxicMiasma,
        waves: &[
            DungeonWaveDef {
                name: "Ponte Encharcada",
                enemy_ids: &["mud_golem", "marsh_marauder"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Altar do Pântano",
                enemy_ids: &["swamp_master"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Salão dos Carrascos",
                enemy_ids: &["swamp_executioner", "conscious_beast"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Arena de Agorath (Boss)",
                enemy_ids: &["agorath"],
                boss_barrier_override: 280,
            },
        ],
        chest_orbs: (450, 750),
        chest_xp: (320, 480),
        chest_drops: &[
            DungeonChestDrop {
                item_id: "steel_bar",
                min_qty: 2,
                max_qty: 4,
                chance_pct: 100,
            },
            DungeonChestDrop {
                item_id: "hunter_ration",
                min_qty: 1,
                max_qty: 2,
                chance_pct: 80,
            },
        ],
        relic_boss_key: "agorath",
        relic_repeat_chance_pct: 35,
    },
    DungeonDefinition {
        id: "sunscar_citadel",
        display_name: "Cidadela das Areias",
        emoji: "🏜️",
        tier: 3,
        region: RegionId::Tenypt,
        recommended_pl: 260,
        ap_cost: 3,
        anomaly: BattleAnomaly::ScorchingHeat,
        waves: &[
            DungeonWaveDef {
                name: "Portões Escaldantes",
                enemy_ids: &["small_scorpion", "desert_raider"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Patrulha das Dunas",
                enemy_ids: &["cactoid", "desert_nomad"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Cripta Mumificada",
                enemy_ids: &["serpentoid_weak", "mummified_swordsman"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Forja de Orsinium (Boss)",
                enemy_ids: &["orsinium"],
                boss_barrier_override: 450,
            },
        ],
        chest_orbs: (700, 1100),
        chest_xp: (500, 750),
        chest_drops: &[
            DungeonChestDrop {
                item_id: "gold_bar",
                min_qty: 2,
                max_qty: 4,
                chance_pct: 100,
            },
            DungeonChestDrop {
                item_id: "vital_tonic",
                min_qty: 1,
                max_qty: 2,
                chance_pct: 80,
            },
        ],
        relic_boss_key: "orsinium",
        relic_repeat_chance_pct: 35,
    },
    DungeonDefinition {
        id: "glacial_sanctum",
        display_name: "Santuário Glacial",
        emoji: "🧊",
        tier: 4,
        region: RegionId::Icefields,
        recommended_pl: 400,
        ap_cost: 3,
        anomaly: BattleAnomaly::FrostbiteAura,
        waves: &[
            DungeonWaveDef {
                name: "Trilha Congelada",
                enemy_ids: &["frost_wolf", "mountain_goat"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Muralha de Gelo",
                enemy_ids: &["ice_warrior", "rock_thrower"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Santuário Interior",
                enemy_ids: &["abominable_maquiran", "mountain_hermit"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Guarda Xamânica",
                enemy_ids: &["frost_shaman", "echo_mimic"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Câmara de Diabolius (Boss)",
                enemy_ids: &["microlord_diabolius"],
                boss_barrier_override: 650,
            },
        ],
        chest_orbs: (1100, 1600),
        chest_xp: (750, 1100),
        chest_drops: &[
            DungeonChestDrop {
                item_id: "stardust",
                min_qty: 3,
                max_qty: 6,
                chance_pct: 100,
            },
            DungeonChestDrop {
                item_id: "ether_feast",
                min_qty: 1,
                max_qty: 2,
                chance_pct: 80,
            },
        ],
        relic_boss_key: "microlord_diabolius",
        relic_repeat_chance_pct: 35,
    },
    DungeonDefinition {
        id: "ethereal_abyss",
        display_name: "Abismo Etéreo",
        emoji: "🌌",
        tier: 5,
        region: RegionId::Ethergrove,
        recommended_pl: 550,
        ap_cost: 4,
        anomaly: BattleAnomaly::EtherealInstability,
        waves: &[
            DungeonWaveDef {
                name: "Limiar Distorcido",
                enemy_ids: &["wood_golem", "mad_scientist"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Claustro Corrompido",
                enemy_ids: &["ethereal_hunter", "corrupt_monk"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Bosque de Espinhos",
                enemy_ids: &["midgrass_centaur", "thornbeast"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Guardiao Real Etéreo",
                enemy_ids: &["etherking"],
                boss_barrier_override: 400,
            },
            DungeonWaveDef {
                name: "Coração do Abismo (Boss)",
                enemy_ids: &["macrolord_vastorrant"],
                boss_barrier_override: 1050,
            },
        ],
        chest_orbs: (1800, 2800),
        chest_xp: (1200, 1800),
        chest_drops: &[
            DungeonChestDrop {
                item_id: "ethereal_ingot",
                min_qty: 2,
                max_qty: 4,
                chance_pct: 100,
            },
            DungeonChestDrop {
                item_id: "ether_dust",
                min_qty: 3,
                max_qty: 6,
                chance_pct: 90,
            },
            DungeonChestDrop {
                item_id: "ether_feast",
                min_qty: 2,
                max_qty: 3,
                chance_pct: 80,
            },
        ],
        relic_boss_key: "macrolord_vastorrant",
        relic_repeat_chance_pct: 35,
    },
    DungeonDefinition {
        id: "amelia_shattered_citadel",
        display_name: "Cidadela Quebrada de Amelia",
        emoji: "🏛️",
        tier: 6,
        region: RegionId::AmeliaCitadel,
        recommended_pl: 680,
        ap_cost: 4,
        anomaly: BattleAnomaly::OverloadedArena,
        waves: &[
            DungeonWaveDef {
                name: "Pátio Destruído",
                enemy_ids: &["stone_golem", "echo_mimic"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Galeria dos Ecos",
                enemy_ids: &["corrupt_monk", "ethereal_hunter"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Salão da Guarda Real",
                enemy_ids: &["stone_golem", "mad_scientist"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Vanguarda Espectral",
                enemy_ids: &["etherking"],
                boss_barrier_override: 500,
            },
            DungeonWaveDef {
                name: "Trono Partido de Amelia (Boss)",
                enemy_ids: &["amelia_echo"],
                boss_barrier_override: 1400,
            },
        ],
        chest_orbs: (2600, 3800),
        chest_xp: (1800, 2500),
        chest_drops: &[
            DungeonChestDrop {
                item_id: "ethereal_ingot",
                min_qty: 3,
                max_qty: 5,
                chance_pct: 100,
            },
            DungeonChestDrop {
                item_id: "amelia_crown_shard",
                min_qty: 1,
                max_qty: 2,
                chance_pct: 100,
            },
            DungeonChestDrop {
                item_id: "party_elixir",
                min_qty: 1,
                max_qty: 2,
                chance_pct: 85,
            },
        ],
        relic_boss_key: "amelia_echo",
        relic_repeat_chance_pct: 40,
    },
    DungeonDefinition {
        id: "abnegation_altar",
        display_name: "Altar da Abnegação",
        emoji: "🌑",
        tier: 7,
        region: RegionId::AbnegationVeil,
        recommended_pl: 820,
        ap_cost: 5,
        anomaly: BattleAnomaly::EtherealInstability,
        waves: &[
            DungeonWaveDef {
                name: "Umbral da Abnegação",
                enemy_ids: &["abominable_maquiran", "frost_shaman"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Corredor do Silêncio",
                enemy_ids: &["corrupt_monk", "echo_mimic"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Núcleo da Distorção",
                enemy_ids: &["ethereal_hunter", "mad_scientist"],
                boss_barrier_override: 0,
            },
            DungeonWaveDef {
                name: "Arautos do Véu",
                enemy_ids: &["etherking", "stone_golem"],
                boss_barrier_override: 700,
            },
            DungeonWaveDef {
                name: "Altar de Yiuricat (Boss)",
                enemy_ids: &["yiuricat"],
                boss_barrier_override: 1850,
            },
        ],
        chest_orbs: (3600, 5200),
        chest_xp: (2600, 3600),
        chest_drops: &[
            DungeonChestDrop {
                item_id: "abnegation_veil_cloth",
                min_qty: 2,
                max_qty: 3,
                chance_pct: 100,
            },
            DungeonChestDrop {
                item_id: "rift_essence",
                min_qty: 2,
                max_qty: 4,
                chance_pct: 100,
            },
            DungeonChestDrop {
                item_id: "cure_tonic",
                min_qty: 2,
                max_qty: 3,
                chance_pct: 85,
            },
        ],
        relic_boss_key: "yiuricat",
        relic_repeat_chance_pct: 45,
    },
];

pub fn dungeon_bestiary_key(dungeon_id: &str) -> String {
    format!("dungeon:{dungeon_id}")
}

pub fn get_dungeon(id: &str) -> Option<&'static DungeonDefinition> {
    ALL_DUNGEONS.iter().find(|d| d.id == id)
}

pub fn find_dungeon_flexible(query: &str) -> Option<&'static DungeonDefinition> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(exact) = get_dungeon(trimmed) {
        return Some(exact);
    }
    let norm = clear_string(trimmed);
    let cleaned = norm.strip_prefix("dungeon:").unwrap_or(&norm);
    ALL_DUNGEONS
        .iter()
        .find(|d| clear_string(d.id) == cleaned || clear_string(d.display_name) == cleaned)
        .or_else(|| {
            ALL_DUNGEONS.iter().find(|d| {
                clear_string(d.display_name).contains(cleaned)
                    || clear_string(d.id).contains(cleaned)
            })
        })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveDungeonRun {
    pub dungeon_id: String,
    pub current_wave: usize,
    pub total_waves: usize,
    pub started_at: DateTime<Utc>,
    #[serde(default)]
    pub rest_used_on_wave: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DungeonError {
    UnknownDungeon(String),
    AlreadyInDungeon(String),
    NoActiveRun,
    InsufficientActionPoints { required: u32, available: u32 },
    RestAlreadyUsed,
}

impl Display for DungeonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownDungeon(q) => write!(f, "Dungeon `{q}` não encontrada."),
            Self::AlreadyInDungeon(name) => write!(
                f,
                "Você já possui uma expedição ativa em **{name}**! Use `/dungeon acao:avancar` ou `/dungeon acao:abandonar`."
            ),
            Self::NoActiveRun => write!(f, "Você não possui nenhuma expedição de Dungeon ativa."),
            Self::InsufficientActionPoints { required, available } => write!(
                f,
                "Pontos de Ação insuficientes para entrar na Dungeon (necessário `{required} PA`, atual `{available} PA`)."
            ),
            Self::RestAlreadyUsed => {
                write!(f, "Você já descansou neste checkpoint entre ondas!")
            }
        }
    }
}

impl std::error::Error for DungeonError {}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use crate::equipment::get_boss_relic_template;

    use super::*;

    #[test]
    fn test_all_dungeons_valid_waves_unique_ids_and_relics() {
        assert_eq!(ALL_DUNGEONS.len(), 7);
        let mut ids = HashSet::new();
        for d in ALL_DUNGEONS {
            assert!(ids.insert(d.id), "Duplicate dungeon id: {}", d.id);
            assert!(
                (3..=5).contains(&d.waves.len()),
                "Dungeon '{}' must have 3..=5 waves",
                d.id
            );
            for w in d.waves {
                assert!(!w.enemy_ids.is_empty());
            }
            assert!(
                get_boss_relic_template(d.relic_boss_key).is_some(),
                "Dungeon '{}' references missing boss relic '{}'",
                d.id,
                d.relic_boss_key
            );
            assert!(d.chest_orbs.0 <= d.chest_orbs.1);
            assert!(d.chest_xp.0 <= d.chest_xp.1);
            assert!(!d.chest_drops.is_empty());
        }
    }

    #[test]
    fn test_find_dungeon_flexible_and_bestiary_key() {
        assert_eq!(
            dungeon_bestiary_key("rat_catacombs"),
            "dungeon:rat_catacombs"
        );
        assert_eq!(
            find_dungeon_flexible("Catacumbas").map(|d| d.id),
            Some("rat_catacombs")
        );
        assert_eq!(
            find_dungeon_flexible("dungeon:glacial_sanctum").map(|d| d.id),
            Some("glacial_sanctum")
        );
        assert_eq!(
            find_dungeon_flexible("abismo etereo").map(|d| d.id),
            Some("ethereal_abyss")
        );
        assert_eq!(
            find_dungeon_flexible("Cidadela Quebrada de Amelia").map(|d| d.id),
            Some("amelia_shattered_citadel")
        );
        assert_eq!(
            find_dungeon_flexible("Altar da Abnegacao").map(|d| d.id),
            Some("abnegation_altar")
        );
        assert!(find_dungeon_flexible("inexistente").is_none());
    }
}
