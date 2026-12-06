use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Display,
};

use chrono::{DateTime, Utc};
use etheris_common::clear_string;
use serde::{Deserialize, Serialize};

use crate::{
    account::AccountState,
    bestiary::{get_lore_entry, record_lore_discovery},
    event_log::EventLogKind,
    world::RegionId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum QuestCategory {
    Faction,
    Lore,
    Boss,
    World,
}

impl QuestCategory {
    pub const ALL: [Self; 4] = [Self::World, Self::Faction, Self::Lore, Self::Boss];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Faction => "Facção",
            Self::Lore => "Lore",
            Self::Boss => "Boss",
            Self::World => "Mundo",
        }
    }

    pub const fn emoji(self) -> &'static str {
        match self {
            Self::Faction => "🏴",
            Self::Lore => "📜",
            Self::Boss => "💀",
            Self::World => "🌍",
        }
    }

    pub fn from_str_flexible(input: &str) -> Option<Self> {
        let norm = clear_string(input.trim());
        match norm.as_str() {
            "faccao" | "faction" | "retalhadores" => Some(Self::Faction),
            "lore" | "historia" => Some(Self::Lore),
            "boss" | "bosses" | "chefe" | "chefes" => Some(Self::Boss),
            "mundo" | "world" => Some(Self::World),
            _ => None,
        }
    }
}

impl Display for QuestCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum QuestScope {
    Character,
    World,
}

impl QuestScope {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Character => "Personagem",
            Self::World => "Mundo (Linhagem)",
        }
    }
}

impl Display for QuestScope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum QuestStatus {
    Active,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestPrerequisite {
    MinPl(i64),
    CompletedQuest(&'static str),
    DefeatedBoss(&'static str),
    VisitedRegion(RegionId),
    MinBestiaryDiscoveries(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestObjective {
    EventFlag {
        flag: &'static str,
        required_count: u32,
        description: &'static str,
    },
    DefeatEnemy {
        enemy_id: &'static str,
        required_kills: u32,
        description: &'static str,
    },
    DefeatBoss {
        boss_key: &'static str,
        description: &'static str,
    },
    DeliverItem {
        item_id: &'static str,
        quantity: usize,
        required_region: Option<RegionId>,
        description: &'static str,
    },
    VisitRegion {
        region: RegionId,
        description: &'static str,
    },
    ClearDungeon {
        dungeon_id: &'static str,
        description: &'static str,
    },
}

impl QuestObjective {
    pub const fn description(self) -> &'static str {
        match self {
            Self::EventFlag { description, .. }
            | Self::DefeatEnemy { description, .. }
            | Self::DefeatBoss { description, .. }
            | Self::DeliverItem { description, .. }
            | Self::VisitRegion { description, .. }
            | Self::ClearDungeon { description, .. } => description,
        }
    }

    pub const fn target_count(self) -> u32 {
        match self {
            Self::EventFlag { required_count, .. } => required_count,
            Self::DefeatEnemy { required_kills, .. } => required_kills,
            Self::DeliverItem { quantity, .. } => quantity as u32,
            Self::DefeatBoss { .. } | Self::VisitRegion { .. } | Self::ClearDungeon { .. } => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestStageDef {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub hint_region: Option<RegionId>,
    pub objective: QuestObjective,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestRewardDef {
    pub orbs: i64,
    pub xp: u32,
    pub lineage_points: u64,
    pub items: &'static [(&'static str, usize)],
    pub lore_unlock: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestDefinition {
    pub id: &'static str,
    pub title: &'static str,
    pub emoji: &'static str,
    pub category: QuestCategory,
    pub scope: QuestScope,
    pub summary: &'static str,
    pub recommended_pl: i64,
    pub start_region: Option<RegionId>,
    pub boss_encounter_key: Option<&'static str>,
    pub boss_allowed_regions: &'static [RegionId],
    pub prerequisites: &'static [QuestPrerequisite],
    pub stages: &'static [QuestStageDef],
    pub rewards: QuestRewardDef,
}

pub const ALL_QUESTS: &[QuestDefinition] = &[
    QuestDefinition {
        id: "scholar_bestiary",
        title: "O Códice do Caçador",
        emoji: "📖",
        category: QuestCategory::World,
        scope: QuestScope::World,
        summary: "Aprenda a catalogar criaturas no Bestiário e conquiste a primeira Dungeon de Greenagis.",
        recommended_pl: 30,
        start_region: Some(RegionId::Greenagis),
        boss_encounter_key: None,
        boss_allowed_regions: &[],
        prerequisites: &[],
        stages: &[
            QuestStageDef {
                id: "hunt_giant_rats",
                title: "Primeiros Registros",
                description: "Derrote 3 Ratos Gigantes em Greenagis para registrá-los no Bestiário.",
                hint_region: Some(RegionId::Greenagis),
                objective: QuestObjective::DefeatEnemy {
                    enemy_id: "giant_rat",
                    required_kills: 3,
                    description: "Derrote 3x Rato Gigante (`giant_rat`)",
                },
            },
            QuestStageDef {
                id: "clear_rat_catacombs",
                title: "Selo das Catacumbas",
                description: "Conclua a Dungeon Catacumbas dos Ratos e reivindique seu baú.",
                hint_region: Some(RegionId::Greenagis),
                objective: QuestObjective::ClearDungeon {
                    dungeon_id: "rat_catacombs",
                    description: "Conclua a Dungeon Catacumbas dos Ratos",
                },
            },
        ],
        rewards: QuestRewardDef {
            orbs: 400,
            xp: 250,
            lineage_points: 20,
            items: &[("healing_potion", 3), ("iron_bar", 2)],
            lore_unlock: Some("bestiary_primer"),
        },
    },
    QuestDefinition {
        id: "shredders_pact",
        title: "A Sombra dos Retalhadores",
        emoji: "🔪",
        category: QuestCategory::Faction,
        scope: QuestScope::Character,
        summary: "Envolva-se com a facção criminosa dos Retalhadores entre Gloomwood e Mudland e enfrente seu líder, Garhyan.",
        recommended_pl: 50,
        start_region: Some(RegionId::Gloomwood),
        boss_encounter_key: Some("garhyan"),
        boss_allowed_regions: &[RegionId::Gloomwood, RegionId::Mudland],
        prerequisites: &[],
        stages: &[
            QuestStageDef {
                id: "meet_shredders",
                title: "Encontro na Floresta",
                description: "Explore Gloomwood ou Mudland para cruzar caminho com os Retalhadores.",
                hint_region: Some(RegionId::Gloomwood),
                objective: QuestObjective::EventFlag {
                    flag: "shredders_met",
                    required_count: 1,
                    description: "Encontre os Retalhadores via `/explorar`",
                },
            },
            QuestStageDef {
                id: "shredders_trial",
                title: "Provação da Facção",
                description: "Enfrente ou negocie nos eventos dos Retalhadores em Mudland/Gloomwood.",
                hint_region: Some(RegionId::Mudland),
                objective: QuestObjective::EventFlag {
                    flag: "shredders_trial_done",
                    required_count: 1,
                    description: "Lide com o campo de treino ou recrutamento dos Retalhadores",
                },
            },
            QuestStageDef {
                id: "defeat_garhyan",
                title: "O Senhor dos Ratos",
                description: "Derrote Garhyan em seu bunker subterrâneo (ou conclua o grande assalto da facção).",
                hint_region: Some(RegionId::Mudland),
                objective: QuestObjective::DefeatBoss {
                    boss_key: "garhyan",
                    description: "Derrote Garhyan, o Senhor dos Ratos",
                },
            },
        ],
        rewards: QuestRewardDef {
            orbs: 500,
            xp: 320,
            lineage_points: 25,
            items: &[("steel_bar", 2), ("invigorating_crystal", 1)],
            lore_unlock: Some("shredders_dossier"),
        },
    },
    QuestDefinition {
        id: "vinizi_mark",
        title: "A Marca do Viajante Errante",
        emoji: "✨",
        category: QuestCategory::Lore,
        scope: QuestScope::World,
        summary: "Descubra o segredo do misterioso viajante Vinizi e escute suas histórias pelo continente.",
        recommended_pl: 25,
        start_region: Some(RegionId::Sunreach),
        boss_encounter_key: None,
        boss_allowed_regions: &[],
        prerequisites: &[],
        stages: &[
            QuestStageDef {
                id: "meet_vinizi",
                title: "Queda do Céu",
                description: "Explore regiões selvagens até encontrar o jovem que cai do céu.",
                hint_region: Some(RegionId::Sunreach),
                objective: QuestObjective::EventFlag {
                    flag: "vinizi_met",
                    required_count: 1,
                    description: "Encontre Vinizi ao explorar",
                },
            },
            QuestStageDef {
                id: "accept_mark",
                title: "A Marca de Éter",
                description: "Apresente-se a Vinizi e receba sua marca de teleporte.",
                hint_region: Some(RegionId::Sunreach),
                objective: QuestObjective::EventFlag {
                    flag: "vinizi_marked",
                    required_count: 1,
                    description: "Aceite a marca de éter de Vinizi",
                },
            },
            QuestStageDef {
                id: "listen_stories",
                title: "Fragmentos de Viagens",
                description: "Reencontre Vinizi graças à marca e ouça 3 de suas histórias.",
                hint_region: None,
                objective: QuestObjective::EventFlag {
                    flag: "vinizi_story",
                    required_count: 3,
                    description: "Converse com Vinizi 3 vezes durante explorações",
                },
            },
        ],
        rewards: QuestRewardDef {
            orbs: 450,
            xp: 300,
            lineage_points: 25,
            items: &[("intelligence_crystal", 1), ("ether_elixir", 2)],
            lore_unlock: Some("vinizi_chronicles"),
        },
    },
    QuestDefinition {
        id: "duelist_trial",
        title: "O Desafio do Duelista",
        emoji: "🤜",
        category: QuestCategory::Boss,
        scope: QuestScope::Character,
        summary: "Atenda ao chamado de Agorath na savana de Sunreach e conceda-lhe um duelo verdadeiro.",
        recommended_pl: 130,
        start_region: Some(RegionId::Sunreach),
        boss_encounter_key: Some("agorath"),
        boss_allowed_regions: &[RegionId::Sunreach],
        prerequisites: &[],
        stages: &[
            QuestStageDef {
                id: "reach_sunreach",
                title: "Rumo à Savana",
                description: "Viaje até Sunreach para buscar o guerreiro invencível.",
                hint_region: Some(RegionId::Sunreach),
                objective: QuestObjective::VisitRegion {
                    region: RegionId::Sunreach,
                    description: "Visite Sunreach",
                },
            },
            QuestStageDef {
                id: "defeat_agorath",
                title: "Duelo Honrado",
                description: "Derrote Agorath em combate tático em Sunreach.",
                hint_region: Some(RegionId::Sunreach),
                objective: QuestObjective::DefeatBoss {
                    boss_key: "agorath",
                    description: "Derrote Duelista Agorath",
                },
            },
        ],
        rewards: QuestRewardDef {
            orbs: 550,
            xp: 380,
            lineage_points: 30,
            items: &[("steel_bar", 3), ("hunter_ration", 2)],
            lore_unlock: Some("agorath_oath"),
        },
    },
    QuestDefinition {
        id: "colossus_awakening",
        title: "O Colosso Forjado",
        emoji: "⚙️",
        category: QuestCategory::Boss,
        scope: QuestScope::World,
        summary: "Investigue as ruínas metálicas nas montanhas de Wornpeaks onde repousa o guardião Orsinium.",
        recommended_pl: 210,
        start_region: Some(RegionId::Wornpeaks),
        boss_encounter_key: Some("orsinium"),
        boss_allowed_regions: &[RegionId::Wornpeaks],
        prerequisites: &[],
        stages: &[
            QuestStageDef {
                id: "reach_wornpeaks",
                title: "Escalada até Wornpeaks",
                description: "Viaje até as montanhas de Wornpeaks em busca da caverna de ferro.",
                hint_region: Some(RegionId::Wornpeaks),
                objective: QuestObjective::VisitRegion {
                    region: RegionId::Wornpeaks,
                    description: "Visite Wornpeaks",
                },
            },
            QuestStageDef {
                id: "defeat_orsinium",
                title: "Última Vigília",
                description: "Derrote Orsinium, o Colosso Forjado, nas profundezas de Wornpeaks.",
                hint_region: Some(RegionId::Wornpeaks),
                objective: QuestObjective::DefeatBoss {
                    boss_key: "orsinium",
                    description: "Derrote Orsinium, o Colosso Forjado",
                },
            },
        ],
        rewards: QuestRewardDef {
            orbs: 750,
            xp: 500,
            lineage_points: 35,
            items: &[("gold_bar", 3), ("invigorating_crystal", 1)],
            lore_unlock: Some("orsinium_memory"),
        },
    },
    QuestDefinition {
        id: "boss_ethria_temple",
        title: "O Templo da Evolução",
        emoji: "💜",
        category: QuestCategory::Boss,
        scope: QuestScope::World,
        summary: "Rastreie as areias púrpuras de Tenypt e Sandywater até o templo oculto de Evolucionária Ethria.",
        recommended_pl: 250,
        start_region: Some(RegionId::Tenypt),
        boss_encounter_key: Some("ethria"),
        boss_allowed_regions: &[RegionId::Tenypt, RegionId::Sandywater],
        prerequisites: &[QuestPrerequisite::MinPl(120)],
        stages: &[
            QuestStageDef {
                id: "reach_tenypt",
                title: "Areias Violetas",
                description: "Viaje até o deserto de Tenypt para localizar vestígios do templo de Ethria.",
                hint_region: Some(RegionId::Tenypt),
                objective: QuestObjective::VisitRegion {
                    region: RegionId::Tenypt,
                    description: "Visite Tenypt",
                },
            },
            QuestStageDef {
                id: "clear_temple_guards",
                title: "Guardas das Dunas",
                description: "Derrote 3 Espadachins Mumificados que vigiam as rotas do deserto.",
                hint_region: Some(RegionId::Tenypt),
                objective: QuestObjective::DefeatEnemy {
                    enemy_id: "mummified_swordsman",
                    required_kills: 3,
                    description: "Derrote 3x Espadachim Mumificado (`mummified_swordsman`)",
                },
            },
            QuestStageDef {
                id: "defeat_ethria",
                title: "Evolução Quebrada",
                description: "Desafie e derrote Evolucionária Ethria em Tenypt ou Sandywater.",
                hint_region: Some(RegionId::Sandywater),
                objective: QuestObjective::DefeatBoss {
                    boss_key: "ethria",
                    description: "Derrote Evolucionária Ethria",
                },
            },
        ],
        rewards: QuestRewardDef {
            orbs: 1000,
            xp: 650,
            lineage_points: 45,
            items: &[
                ("intelligence_crystal", 1),
                ("vital_tonic", 2),
                ("gold_bar", 2),
            ],
            lore_unlock: Some("ethria_manifesto"),
        },
    },
    QuestDefinition {
        id: "corlyn_abnegation",
        title: "A Era da Abnegação",
        emoji: "🌑",
        category: QuestCategory::Lore,
        scope: QuestScope::World,
        summary: "Atenda ao pedido do enigmático Corlyn e entregue a Katana de Ethria em meio às nevascas de Icefields.",
        recommended_pl: 260,
        start_region: Some(RegionId::Murkswamp),
        boss_encounter_key: None,
        boss_allowed_regions: &[],
        prerequisites: &[],
        stages: &[
            QuestStageDef {
                id: "meet_corlyn",
                title: "Sussurros em Murkswamp",
                description: "Encontre Corlyn em Murkswamp ou Sunreach e aceite a tarefa do avatar.",
                hint_region: Some(RegionId::Murkswamp),
                objective: QuestObjective::EventFlag {
                    flag: "corlyn_accepted",
                    required_count: 1,
                    description: "Aceite a tarefa de Corlyn via `/explorar`",
                },
            },
            QuestStageDef {
                id: "deliver_ethria_katana",
                title: "A Katana Profanada",
                description: "Leve a Katana de Ethria até Icefields e entregue-a com `/quests acao:entregar` (ou encontre Corlyn na neve).",
                hint_region: Some(RegionId::Icefields),
                objective: QuestObjective::DeliverItem {
                    item_id: "ethria_katana",
                    quantity: 1,
                    required_region: Some(RegionId::Icefields),
                    description: "Entregue 1x Katana de Ethria em Icefields",
                },
            },
        ],
        rewards: QuestRewardDef {
            orbs: 1100,
            xp: 700,
            lineage_points: 50,
            items: &[
                ("invigorating_crystal", 2),
                ("intelligence_crystal", 1),
                ("gift", 2),
            ],
            lore_unlock: Some("yiuricat_prophecy"),
        },
    },
    QuestDefinition {
        id: "boss_diabolius_sanctum",
        title: "O Refúgio do Microlorde",
        emoji: "❄️",
        category: QuestCategory::Boss,
        scope: QuestScope::World,
        summary: "Penetre na tundra congelada de Icefields e derrube o covarde irmão de Vastorránt, Microlorde Diabolius.",
        recommended_pl: 360,
        start_region: Some(RegionId::Icefields),
        boss_encounter_key: Some("microlord_diabolius"),
        boss_allowed_regions: &[RegionId::Icefields],
        prerequisites: &[
            QuestPrerequisite::DefeatedBoss("ethria"),
            QuestPrerequisite::MinPl(220),
        ],
        stages: &[
            QuestStageDef {
                id: "reach_icefields",
                title: "Fronteira Glacial",
                description: "Viaje até Icefields, onde se escondem os experimentos gélidos de Diabolius.",
                hint_region: Some(RegionId::Icefields),
                objective: QuestObjective::VisitRegion {
                    region: RegionId::Icefields,
                    description: "Visite Icefields",
                },
            },
            QuestStageDef {
                id: "defeat_frost_shamans",
                title: "Guarda de Gelo",
                description: "Derrote 3 Xamãs do Gelo que protegem o santuário de Diabolius.",
                hint_region: Some(RegionId::Icefields),
                objective: QuestObjective::DefeatEnemy {
                    enemy_id: "frost_shaman",
                    required_kills: 3,
                    description: "Derrote 3x Xamã do Gelo (`frost_shaman`)",
                },
            },
            QuestStageDef {
                id: "defeat_diabolius",
                title: "Fim do Microlorde",
                description: "Derrote Microlorde Diabolius em Icefields.",
                hint_region: Some(RegionId::Icefields),
                objective: QuestObjective::DefeatBoss {
                    boss_key: "microlord_diabolius",
                    description: "Derrote Microlorde Diabolius",
                },
            },
        ],
        rewards: QuestRewardDef {
            orbs: 1600,
            xp: 1000,
            lineage_points: 70,
            items: &[
                ("invigorating_crystal", 2),
                ("stardust", 5),
                ("ether_feast", 2),
            ],
            lore_unlock: Some("diabolius_confession"),
        },
    },
    QuestDefinition {
        id: "boss_vastorrant_ascension",
        title: "O Crepúsculo da Ascensão",
        emoji: "🌌",
        category: QuestCategory::Boss,
        scope: QuestScope::World,
        summary: "Enfrente o tirano supremo Macrolorde Vastorránt antes que ele rompa os céus de Etheris sobre Starbreeze.",
        recommended_pl: 520,
        start_region: Some(RegionId::Starbreeze),
        boss_encounter_key: Some("macrolord_vastorrant"),
        boss_allowed_regions: &[RegionId::Starbreeze, RegionId::Ethergrove],
        prerequisites: &[
            QuestPrerequisite::DefeatedBoss("microlord_diabolius"),
            QuestPrerequisite::MinPl(340),
        ],
        stages: &[
            QuestStageDef {
                id: "reach_starbreeze",
                title: "Sob a Fenda Celestial",
                description: "Viaje até Starbreeze e testemunhe o céu sendo rasgado pelo éter.",
                hint_region: Some(RegionId::Starbreeze),
                objective: QuestObjective::VisitRegion {
                    region: RegionId::Starbreeze,
                    description: "Visite Starbreeze",
                },
            },
            QuestStageDef {
                id: "defeat_ethereal_hunters",
                title: "Arautos da Fenda",
                description: "Derrote 3 Caçadores Etéreos enviados para conter intrusos.",
                hint_region: Some(RegionId::Starbreeze),
                objective: QuestObjective::DefeatEnemy {
                    enemy_id: "ethereal_hunter",
                    required_kills: 3,
                    description: "Derrote 3x Caçador Etéreo (`ethereal_hunter`)",
                },
            },
            QuestStageDef {
                id: "defeat_vastorrant",
                title: "Queda do Tirano",
                description: "Derrote Macrolorde Vastorránt em Starbreeze ou Ethergrove.",
                hint_region: Some(RegionId::Starbreeze),
                objective: QuestObjective::DefeatBoss {
                    boss_key: "macrolord_vastorrant",
                    description: "Derrote Macrolorde Vastorránt",
                },
            },
        ],
        rewards: QuestRewardDef {
            orbs: 3000,
            xp: 1800,
            lineage_points: 120,
            items: &[
                ("invigorating_crystal", 3),
                ("intelligence_crystal", 2),
                ("ethereal_ingot", 4),
            ],
            lore_unlock: Some("vastorrant_ascension_codex"),
        },
    },
    QuestDefinition {
        id: "metrolis_order_vigil",
        title: "Vigília da Ordem de Metrolis",
        emoji: "🏛️",
        category: QuestCategory::Faction,
        scope: QuestScope::Character,
        summary: "Aliste-se junto à Ordem de Metrolis para patrulhar as estradas e conter ameaças nas florestas vizinhas.",
        recommended_pl: 80,
        start_region: Some(RegionId::Metrolis),
        boss_encounter_key: None,
        boss_allowed_regions: &[],
        prerequisites: &[],
        stages: &[
            QuestStageDef {
                id: "report_metrolis",
                title: "Juramento na Capital",
                description: "Apresente-se no quartel da Ordem em Metrolis.",
                hint_region: Some(RegionId::Metrolis),
                objective: QuestObjective::VisitRegion {
                    region: RegionId::Metrolis,
                    description: "Visite Metrolis",
                },
            },
            QuestStageDef {
                id: "enlist_order",
                title: "Selo da Patrulha",
                description: "Aceite o protocolo de escolta com os oficiais da Ordem.",
                hint_region: Some(RegionId::Metrolis),
                objective: QuestObjective::EventFlag {
                    flag: "order_enlisted",
                    required_count: 1,
                    description: "Confirme alistamento com a Ordem de Metrolis",
                },
            },
            QuestStageDef {
                id: "clear_forest_threats",
                title: "Limpeza das Rotas",
                description: "Derrote 3 Guardiões da Floresta corrompidos ao norte de Metrolis.",
                hint_region: Some(RegionId::Gloomwood),
                objective: QuestObjective::DefeatEnemy {
                    enemy_id: "forest_guardian",
                    required_kills: 3,
                    description: "Derrote 3x Guardião da Floresta (`forest_guardian`)",
                },
            },
        ],
        rewards: QuestRewardDef {
            orbs: 650,
            xp: 420,
            lineage_points: 30,
            items: &[("camp_ration", 2), ("cure_tonic", 1), ("steel_bar", 2)],
            lore_unlock: Some("metrolis_order_charter"),
        },
    },
    QuestDefinition {
        id: "ether_guardians_attunement",
        title: "Sintonia dos Guardiões do Éter",
        emoji: "🔮",
        category: QuestCategory::Faction,
        scope: QuestScope::World,
        summary: "Colabore com os Guardiões do Éter entre Ethergrove e Starbreeze para estabilizar as correntes astrais.",
        recommended_pl: 380,
        start_region: Some(RegionId::Ethergrove),
        boss_encounter_key: None,
        boss_allowed_regions: &[],
        prerequisites: &[QuestPrerequisite::MinPl(280)],
        stages: &[
            QuestStageDef {
                id: "visit_ethergrove",
                title: "Círculo de Ethergrove",
                description: "Visite Ethergrove e sintonize seu grupo com os pilares etéreos.",
                hint_region: Some(RegionId::Ethergrove),
                objective: QuestObjective::VisitRegion {
                    region: RegionId::Ethergrove,
                    description: "Visite Ethergrove",
                },
            },
            QuestStageDef {
                id: "cull_hunters",
                title: "Contenção Etérea",
                description: "Derrote 3 Caçadores Etéreos descontrolados na floresta astral.",
                hint_region: Some(RegionId::Ethergrove),
                objective: QuestObjective::DefeatEnemy {
                    enemy_id: "ethereal_hunter",
                    required_kills: 3,
                    description: "Derrote 3x Caçador Etéreo (`ethereal_hunter`)",
                },
            },
            QuestStageDef {
                id: "deliver_ether_dust",
                title: "Oferenda Astral",
                description: "Entregue 4x Pó de Éter no observatório de Starbreeze.",
                hint_region: Some(RegionId::Starbreeze),
                objective: QuestObjective::DeliverItem {
                    item_id: "ether_dust",
                    quantity: 4,
                    required_region: Some(RegionId::Starbreeze),
                    description: "Entregue 4x Pó de Éter em Starbreeze",
                },
            },
        ],
        rewards: QuestRewardDef {
            orbs: 1500,
            xp: 950,
            lineage_points: 60,
            items: &[("party_elixir", 2), ("stardust", 4)],
            lore_unlock: Some("ether_guardians_codex"),
        },
    },
    QuestDefinition {
        id: "boss_amelia_citadel",
        title: "O Eco da Soberana Amelia",
        emoji: "🏛️",
        category: QuestCategory::Boss,
        scope: QuestScope::World,
        summary: "Atravesse as montanhas até a Cidadela de Amelia e liberte o eco aprisionado da antiga soberana.",
        recommended_pl: 680,
        start_region: Some(RegionId::AmeliaCitadel),
        boss_encounter_key: Some("amelia_echo"),
        boss_allowed_regions: &[RegionId::AmeliaCitadel],
        prerequisites: &[
            QuestPrerequisite::DefeatedBoss("macrolord_vastorrant"),
            QuestPrerequisite::MinPl(550),
        ],
        stages: &[
            QuestStageDef {
                id: "reach_amelia_citadel",
                title: "Portões da Cidadela",
                description: "Alcance a Cidadela de Amelia ao sul de Wornpeaks.",
                hint_region: Some(RegionId::AmeliaCitadel),
                objective: QuestObjective::VisitRegion {
                    region: RegionId::AmeliaCitadel,
                    description: "Visite Cidadela de Amelia",
                },
            },
            QuestStageDef {
                id: "defeat_echo_mimics",
                title: "Ecos Distorcidos",
                description: "Derrote 3 Ecos Mímicos que rondam as galerias reais.",
                hint_region: Some(RegionId::AmeliaCitadel),
                objective: QuestObjective::DefeatEnemy {
                    enemy_id: "echo_mimic",
                    required_kills: 3,
                    description: "Derrote 3x Eco Mímico (`echo_mimic`)",
                },
            },
            QuestStageDef {
                id: "defeat_amelia_echo",
                title: "Coroa Partida",
                description: "Derrote o Eco de Amelia em sua cidadela.",
                hint_region: Some(RegionId::AmeliaCitadel),
                objective: QuestObjective::DefeatBoss {
                    boss_key: "amelia_echo",
                    description: "Derrote Eco de Amelia",
                },
            },
        ],
        rewards: QuestRewardDef {
            orbs: 4200,
            xp: 2500,
            lineage_points: 160,
            items: &[
                ("amelia_crown_shard", 2),
                ("party_elixir", 2),
                ("ethereal_ingot", 4),
            ],
            lore_unlock: Some("amelia_chronicle"),
        },
    },
    QuestDefinition {
        id: "boss_yiuricat_abnegation",
        title: "O Altar de Yiuricat",
        emoji: "🌑",
        category: QuestCategory::Boss,
        scope: QuestScope::World,
        summary: "Cruze o Véu da Abnegação além de Icefields e confronte Yiuricat em seu altar primordial.",
        recommended_pl: 820,
        start_region: Some(RegionId::AbnegationVeil),
        boss_encounter_key: Some("yiuricat"),
        boss_allowed_regions: &[RegionId::AbnegationVeil],
        prerequisites: &[
            QuestPrerequisite::DefeatedBoss("amelia_echo"),
            QuestPrerequisite::CompletedQuest("corlyn_abnegation"),
            QuestPrerequisite::MinPl(700),
        ],
        stages: &[
            QuestStageDef {
                id: "reach_abnegation_veil",
                title: "Além do Véu",
                description: "Adentre o Véu da Abnegação ao sul de Icefields.",
                hint_region: Some(RegionId::AbnegationVeil),
                objective: QuestObjective::VisitRegion {
                    region: RegionId::AbnegationVeil,
                    description: "Visite Véu da Abnegação",
                },
            },
            QuestStageDef {
                id: "defeat_maquirans",
                title: "Sentinelas da Nevasca",
                description: "Derrote 3 Abomináveis Ma'Quirans que guardam os pilares do véu.",
                hint_region: Some(RegionId::AbnegationVeil),
                objective: QuestObjective::DefeatEnemy {
                    enemy_id: "abominable_maquiran",
                    required_kills: 3,
                    description: "Derrote 3x Abominável Ma'Quiran (`abominable_maquiran`)",
                },
            },
            QuestStageDef {
                id: "defeat_yiuricat",
                title: "Crepúsculo da Abnegação",
                description: "Derrote Yiuricat no Véu da Abnegação.",
                hint_region: Some(RegionId::AbnegationVeil),
                objective: QuestObjective::DefeatBoss {
                    boss_key: "yiuricat",
                    description: "Derrote Yiuricat",
                },
            },
        ],
        rewards: QuestRewardDef {
            orbs: 5800,
            xp: 3400,
            lineage_points: 220,
            items: &[
                ("abnegation_veil_cloth", 2),
                ("cure_tonic", 3),
                ("invigorating_crystal", 3),
            ],
            lore_unlock: Some("yiuricat_awakening"),
        },
    },
    QuestDefinition {
        id: "primordial_rift_convergence",
        title: "Convergência da Fenda Primordial",
        emoji: "🌀",
        category: QuestCategory::World,
        scope: QuestScope::World,
        summary: "Una os vestígios de Amelia e Yiuricat na Fenda Primordial para decidir o destino da própria linhagem de Etheris.",
        recommended_pl: 900,
        start_region: Some(RegionId::PrimordialRift),
        boss_encounter_key: None,
        boss_allowed_regions: &[],
        prerequisites: &[
            QuestPrerequisite::DefeatedBoss("amelia_echo"),
            QuestPrerequisite::DefeatedBoss("yiuricat"),
        ],
        stages: &[
            QuestStageDef {
                id: "reach_primordial_rift",
                title: "Núcleo da Fenda",
                description: "Entre na Fenda Primordial entre a Cidadela de Amelia e o Véu da Abnegação.",
                hint_region: Some(RegionId::PrimordialRift),
                objective: QuestObjective::VisitRegion {
                    region: RegionId::PrimordialRift,
                    description: "Visite Fenda Primordial",
                },
            },
            QuestStageDef {
                id: "clear_abnegation_altar",
                title: "Purificação do Altar",
                description: "Conclua a Dungeon Altar da Abnegação em 5 ondas.",
                hint_region: Some(RegionId::AbnegationVeil),
                objective: QuestObjective::ClearDungeon {
                    dungeon_id: "abnegation_altar",
                    description: "Conclua a Dungeon Altar da Abnegação",
                },
            },
            QuestStageDef {
                id: "deliver_rift_essence",
                title: "Selo do Destino",
                description: "Entregue 3x Essência da Fenda no coração da Fenda Primordial.",
                hint_region: Some(RegionId::PrimordialRift),
                objective: QuestObjective::DeliverItem {
                    item_id: "rift_essence",
                    quantity: 3,
                    required_region: Some(RegionId::PrimordialRift),
                    description: "Entregue 3x Essência da Fenda na Fenda Primordial",
                },
            },
        ],
        rewards: QuestRewardDef {
            orbs: 7500,
            xp: 4500,
            lineage_points: 300,
            items: &[
                ("rift_essence", 3),
                ("party_elixir", 3),
                ("intelligence_crystal", 3),
            ],
            lore_unlock: Some("primordial_rift_log"),
        },
    },
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestProgress {
    pub quest_id: String,
    pub status: QuestStatus,
    pub stage_index: usize,
    #[serde(default)]
    pub stage_progress: u32,
    #[serde(default)]
    pub flags: BTreeSet<String>,
    pub started_at: DateTime<Utc>,
    #[serde(default)]
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CharacterQuests {
    #[serde(default)]
    pub entries: BTreeMap<String, QuestProgress>,
}

impl CharacterQuests {
    pub fn get(&self, quest_id: &str) -> Option<&QuestProgress> {
        self.entries.get(quest_id)
    }

    pub fn is_active(&self, quest_id: &str) -> bool {
        self.entries
            .get(quest_id)
            .is_some_and(|entry| entry.status == QuestStatus::Active)
    }

    pub fn is_completed(&self, quest_id: &str) -> bool {
        self.entries
            .get(quest_id)
            .is_some_and(|entry| entry.status == QuestStatus::Completed)
    }

    pub fn is_failed(&self, quest_id: &str) -> bool {
        self.entries
            .get(quest_id)
            .is_some_and(|entry| entry.status == QuestStatus::Failed)
    }

    pub fn stage_index(&self, quest_id: &str) -> Option<usize> {
        self.entries.get(quest_id).map(|entry| entry.stage_index)
    }

    pub fn has_flag(&self, quest_id: &str, flag: &str) -> bool {
        self.entries
            .get(quest_id)
            .is_some_and(|entry| entry.flags.contains(flag))
    }

    pub fn set_flag(&mut self, quest_id: &str, flag: &str, now: DateTime<Utc>) {
        let entry = self
            .entries
            .entry(quest_id.to_string())
            .or_insert_with(|| QuestProgress {
                quest_id: quest_id.to_string(),
                status: QuestStatus::Active,
                stage_index: 0,
                stage_progress: 0,
                flags: BTreeSet::new(),
                started_at: now,
                completed_at: None,
            });
        entry.flags.insert(flag.to_string());
    }

    pub fn remove_flag(&mut self, quest_id: &str, flag: &str) -> bool {
        self.entries
            .get_mut(quest_id)
            .is_some_and(|entry| entry.flags.remove(flag))
    }

    pub fn active_entries(&self) -> Vec<&QuestProgress> {
        self.entries
            .values()
            .filter(|entry| entry.status == QuestStatus::Active)
            .collect()
    }

    pub fn completed_entries(&self) -> Vec<&QuestProgress> {
        self.entries
            .values()
            .filter(|entry| entry.status == QuestStatus::Completed)
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QuestContextSnapshot {
    pub player_pl: i64,
    pub current_region: RegionId,
    pub visited_regions: BTreeSet<RegionId>,
    pub defeated_bosses: BTreeSet<String>,
    pub bestiary_discoveries: usize,
    pub world_quests_completed: BTreeSet<String>,
}

impl Default for RegionId {
    fn default() -> Self {
        Self::Greenagis
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuestError {
    UnknownQuest(String),
    AlreadyActive(String),
    AlreadyCompleted(String),
    QuestFailed(String),
    NotActive(String),
    CannotAbandonCompleted(String),
    PrerequisitesNotMet(Vec<String>),
    NotAtDeliverStage,
    WrongDeliveryRegion {
        expected: RegionId,
        current: RegionId,
    },
    MissingDeliveryItem {
        item_id: &'static str,
        required: usize,
        available: usize,
    },
}

impl Display for QuestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownQuest(q) => write!(f, "Quest `{q}` não encontrada."),
            Self::AlreadyActive(title) => write!(f, "A quest **{title}** já está ativa."),
            Self::AlreadyCompleted(title) => {
                write!(f, "Você já concluiu a quest **{title}** neste personagem.")
            }
            Self::QuestFailed(title) => write!(
                f,
                "A quest **{title}** falhou anteriormente; use `/quests acao:abandonar` para reiniciá-la."
            ),
            Self::NotActive(title) => write!(f, "A quest **{title}** não está ativa no momento."),
            Self::CannotAbandonCompleted(title) => {
                write!(f, "Não é possível abandonar **{title}** pois já foi concluída.")
            }
            Self::PrerequisitesNotMet(reasons) => write!(
                f,
                "Pré-requisitos pendentes:\n{}",
                reasons
                    .iter()
                    .map(|r| format!("• {r}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
            Self::NotAtDeliverStage => {
                write!(f, "Esta quest não está em uma etapa de entrega de item.")
            }
            Self::WrongDeliveryRegion { expected, current } => write!(
                f,
                "Você precisa estar em **{}** para entregar o item (região atual: **{}**).",
                expected.display_name(),
                current.display_name()
            ),
            Self::MissingDeliveryItem {
                item_id,
                required,
                available,
            } => write!(
                f,
                "Item insuficiente para entrega (`{item_id}`): necessário `{required}x`, você possui `{available}x`."
            ),
        }
    }
}

impl std::error::Error for QuestError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestCompletionReport {
    pub quest_id: &'static str,
    pub quest_title: &'static str,
    pub quest_emoji: &'static str,
    pub scope: QuestScope,
    pub orbs_awarded: i64,
    pub xp_awarded: u32,
    pub lineage_points_awarded: u64,
    pub items_awarded: Vec<(&'static str, usize)>,
    pub unlocked_lore: Option<&'static str>,
    pub newly_recorded_world_quest: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestProgressUpdate {
    pub quest_id: &'static str,
    pub quest_title: &'static str,
    pub quest_emoji: &'static str,
    pub new_stage_index: usize,
    pub stage_progress: u32,
    pub stage_target: u32,
    pub stage_advanced: bool,
    pub completed: Option<QuestCompletionReport>,
}

pub fn get_quest(id: &str) -> Option<&'static QuestDefinition> {
    ALL_QUESTS.iter().find(|q| q.id == id)
}

pub fn find_quest_flexible(query: &str) -> Option<&'static QuestDefinition> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(exact) = get_quest(trimmed) {
        return Some(exact);
    }
    let norm = clear_string(trimmed);
    ALL_QUESTS
        .iter()
        .find(|q| clear_string(q.id) == norm || clear_string(q.title) == norm)
        .or_else(|| {
            ALL_QUESTS.iter().find(|q| {
                clear_string(q.title).contains(&norm) || clear_string(q.id).contains(&norm)
            })
        })
}

pub fn prerequisite_label(prereq: QuestPrerequisite) -> String {
    match prereq {
        QuestPrerequisite::MinPl(pl) => format!("Nível de Poder >= `{pl} PL`"),
        QuestPrerequisite::CompletedQuest(qid) => {
            let name = get_quest(qid).map(|q| q.title).unwrap_or(qid);
            format!("Concluir quest **{name}**")
        }
        QuestPrerequisite::DefeatedBoss(boss_key) => {
            format!("Derrotar boss `{}`", boss_display_name(boss_key))
        }
        QuestPrerequisite::VisitedRegion(region) => {
            format!("Visitar região **{}**", region.display_name())
        }
        QuestPrerequisite::MinBestiaryDiscoveries(count) => {
            format!("Descobrir `{count}` entradas no Bestiário")
        }
    }
}

pub fn is_prerequisite_met(prereq: QuestPrerequisite, snapshot: &QuestContextSnapshot) -> bool {
    match prereq {
        QuestPrerequisite::MinPl(pl) => snapshot.player_pl >= pl,
        QuestPrerequisite::CompletedQuest(qid) => snapshot.world_quests_completed.contains(qid),
        QuestPrerequisite::DefeatedBoss(boss_key) => snapshot.defeated_bosses.contains(boss_key),
        QuestPrerequisite::VisitedRegion(region) => {
            snapshot.current_region == region || snapshot.visited_regions.contains(&region)
        }
        QuestPrerequisite::MinBestiaryDiscoveries(count) => snapshot.bestiary_discoveries >= count,
    }
}

pub fn check_prerequisites(
    quest: &QuestDefinition,
    snapshot: &QuestContextSnapshot,
) -> Result<(), Vec<String>> {
    let missing: Vec<String> = quest
        .prerequisites
        .iter()
        .copied()
        .filter(|prereq| !is_prerequisite_met(*prereq, snapshot))
        .map(prerequisite_label)
        .collect();

    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing)
    }
}

fn boss_display_name(boss_key: &str) -> &'static str {
    match boss_key {
        "garhyan" => "Garhyan, o Senhor dos Ratos",
        "agorath" => "Duelista Agorath",
        "orsinium" => "Orsinium, o Colosso Forjado",
        "ethria" => "Evolucionária Ethria",
        "microlord_diabolius" => "Microlorde Diabolius",
        "macrolord_vastorrant" => "Macrolorde Vastorránt",
        "amelia_echo" => "Eco de Amelia",
        "yiuricat" => "Yiuricat",
        _ => "Boss Desconhecido",
    }
}

fn finalize_quest_completion(
    entry: &mut QuestProgress,
    quest: &'static QuestDefinition,
    account: &mut AccountState,
    now: DateTime<Utc>,
) -> QuestCompletionReport {
    entry.status = QuestStatus::Completed;
    entry.stage_index = quest.stages.len().saturating_sub(1);
    entry.stage_progress = quest
        .stages
        .last()
        .map(|s| s.objective.target_count())
        .unwrap_or(1);
    entry.completed_at = Some(now);

    let first_time_account = match quest.rewards.lore_unlock {
        Some(lore_id) => {
            let lore_title = get_lore_entry(lore_id)
                .map(|e| e.title)
                .unwrap_or(quest.title);
            record_lore_discovery(account, lore_id, lore_title)
        }
        None => !account
            .world_quests_completed
            .iter()
            .any(|id| id == quest.id),
    };

    let lineage_points_awarded = if first_time_account {
        quest.rewards.lineage_points
    } else {
        0
    };
    if lineage_points_awarded > 0 {
        account.lineage_points = account
            .lineage_points
            .saturating_add(lineage_points_awarded);
    }

    let mut newly_recorded_world_quest = false;
    if quest.scope == QuestScope::World
        && !account
            .world_quests_completed
            .iter()
            .any(|id| id == quest.id)
    {
        account.world_quests_completed.push(quest.id.to_string());
        newly_recorded_world_quest = true;
    }

    account.event_log.push(
        EventLogKind::Quest,
        format!(
            "Quest concluída: {} **{}** (+{} ◎, +{} XP{}).",
            quest.emoji,
            quest.title,
            quest.rewards.orbs,
            quest.rewards.xp,
            if lineage_points_awarded > 0 {
                format!(", +{lineage_points_awarded} pts linhagem")
            } else {
                String::new()
            }
        ),
    );
    account.updated_at = now;

    QuestCompletionReport {
        quest_id: quest.id,
        quest_title: quest.title,
        quest_emoji: quest.emoji,
        scope: quest.scope,
        orbs_awarded: quest.rewards.orbs,
        xp_awarded: quest.rewards.xp,
        lineage_points_awarded,
        items_awarded: quest.rewards.items.to_vec(),
        unlocked_lore: quest.rewards.lore_unlock,
        newly_recorded_world_quest,
    }
}

fn advance_stage_or_complete(
    entry: &mut QuestProgress,
    quest: &'static QuestDefinition,
    account: &mut AccountState,
    now: DateTime<Utc>,
) -> QuestProgressUpdate {
    if entry.stage_index + 1 >= quest.stages.len() {
        let report = finalize_quest_completion(entry, quest, account, now);
        return QuestProgressUpdate {
            quest_id: quest.id,
            quest_title: quest.title,
            quest_emoji: quest.emoji,
            new_stage_index: entry.stage_index,
            stage_progress: entry.stage_progress,
            stage_target: quest
                .stages
                .last()
                .map(|s| s.objective.target_count())
                .unwrap_or(1),
            stage_advanced: true,
            completed: Some(report),
        };
    }

    entry.stage_index += 1;
    entry.stage_progress = 0;
    let next_target = quest.stages[entry.stage_index].objective.target_count();
    QuestProgressUpdate {
        quest_id: quest.id,
        quest_title: quest.title,
        quest_emoji: quest.emoji,
        new_stage_index: entry.stage_index,
        stage_progress: 0,
        stage_target: next_target,
        stage_advanced: true,
        completed: None,
    }
}

pub fn start_quest(
    quests: &mut CharacterQuests,
    account: &mut AccountState,
    quest_id: &str,
    snapshot: &QuestContextSnapshot,
    now: DateTime<Utc>,
    bypass_prereqs: bool,
) -> Result<QuestProgressUpdate, QuestError> {
    let quest =
        get_quest(quest_id).ok_or_else(|| QuestError::UnknownQuest(quest_id.to_string()))?;

    if let Some(existing) = quests.entries.get(quest.id) {
        match existing.status {
            QuestStatus::Active => return Err(QuestError::AlreadyActive(quest.title.to_string())),
            QuestStatus::Completed => {
                return Err(QuestError::AlreadyCompleted(quest.title.to_string()));
            }
            QuestStatus::Failed => return Err(QuestError::QuestFailed(quest.title.to_string())),
        }
    }

    if !bypass_prereqs {
        if let Err(missing) = check_prerequisites(quest, snapshot) {
            return Err(QuestError::PrerequisitesNotMet(missing));
        }
    }

    let mut entry = QuestProgress {
        quest_id: quest.id.to_string(),
        status: QuestStatus::Active,
        stage_index: 0,
        stage_progress: 0,
        flags: BTreeSet::new(),
        started_at: now,
        completed_at: None,
    };

    let mut update = QuestProgressUpdate {
        quest_id: quest.id,
        quest_title: quest.title,
        quest_emoji: quest.emoji,
        new_stage_index: 0,
        stage_progress: 0,
        stage_target: quest
            .stages
            .first()
            .map(|s| s.objective.target_count())
            .unwrap_or(1),
        stage_advanced: false,
        completed: None,
    };

    if let Some(first_stage) = quest.stages.first() {
        if let QuestObjective::VisitRegion { region, .. } = first_stage.objective {
            if snapshot.current_region == region || snapshot.visited_regions.contains(&region) {
                update = advance_stage_or_complete(&mut entry, quest, account, now);
            }
        }
    }

    quests.entries.insert(quest.id.to_string(), entry);
    Ok(update)
}

pub fn abandon_quest(quests: &mut CharacterQuests, quest_id: &str) -> Result<(), QuestError> {
    let quest =
        get_quest(quest_id).ok_or_else(|| QuestError::UnknownQuest(quest_id.to_string()))?;
    let Some(existing) = quests.entries.get(quest.id) else {
        return Err(QuestError::NotActive(quest.title.to_string()));
    };
    if existing.status == QuestStatus::Completed {
        return Err(QuestError::CannotAbandonCompleted(quest.title.to_string()));
    }
    quests.entries.remove(quest.id);
    Ok(())
}

pub fn fail_quest(
    quests: &mut CharacterQuests,
    account: &mut AccountState,
    quest_id: &str,
    reason_note: &str,
) -> Option<&'static QuestDefinition> {
    let quest = get_quest(quest_id)?;
    let entry = quests
        .entries
        .entry(quest.id.to_string())
        .or_insert_with(|| QuestProgress {
            quest_id: quest.id.to_string(),
            status: QuestStatus::Failed,
            stage_index: 0,
            stage_progress: 0,
            flags: BTreeSet::new(),
            started_at: Utc::now(),
            completed_at: None,
        });

    if entry.status == QuestStatus::Completed {
        return None;
    }

    entry.status = QuestStatus::Failed;
    account.event_log.push(
        EventLogKind::Quest,
        format!(
            "Quest falhou: {} **{}** ({reason_note}).",
            quest.emoji, quest.title
        ),
    );
    account.updated_at = Utc::now();
    Some(quest)
}

pub fn record_quest_event_flag(
    quests: &mut CharacterQuests,
    account: &mut AccountState,
    quest_id: &str,
    flag: &str,
    now: DateTime<Utc>,
) -> Option<QuestProgressUpdate> {
    let quest = get_quest(quest_id)?;
    if let Some(existing) = quests.entries.get(quest.id) {
        if existing.status != QuestStatus::Active {
            return None;
        }
    }

    let entry = quests
        .entries
        .entry(quest.id.to_string())
        .or_insert_with(|| QuestProgress {
            quest_id: quest.id.to_string(),
            status: QuestStatus::Active,
            stage_index: 0,
            stage_progress: 0,
            flags: BTreeSet::new(),
            started_at: now,
            completed_at: None,
        });

    entry.flags.insert(flag.to_string());

    let stage = quest.stages.get(entry.stage_index)?;
    let QuestObjective::EventFlag {
        flag: req_flag,
        required_count,
        ..
    } = stage.objective
    else {
        return None;
    };

    if req_flag != flag {
        return None;
    }

    entry.stage_progress = entry.stage_progress.saturating_add(1);
    if entry.stage_progress >= required_count {
        Some(advance_stage_or_complete(entry, quest, account, now))
    } else {
        Some(QuestProgressUpdate {
            quest_id: quest.id,
            quest_title: quest.title,
            quest_emoji: quest.emoji,
            new_stage_index: entry.stage_index,
            stage_progress: entry.stage_progress,
            stage_target: required_count,
            stage_advanced: false,
            completed: None,
        })
    }
}

pub fn remove_quest_event_flag(quests: &mut CharacterQuests, quest_id: &str, flag: &str) -> bool {
    quests.remove_flag(quest_id, flag)
}

pub fn record_quest_enemy_kills(
    quests: &mut CharacterQuests,
    account: &mut AccountState,
    enemy_id: &str,
    count: u32,
    now: DateTime<Utc>,
) -> Vec<QuestProgressUpdate> {
    if count == 0 {
        return Vec::new();
    }

    let mut updates = Vec::new();
    for quest in ALL_QUESTS {
        let Some(entry) = quests.entries.get_mut(quest.id) else {
            continue;
        };
        if entry.status != QuestStatus::Active {
            continue;
        }
        let Some(stage) = quest.stages.get(entry.stage_index) else {
            continue;
        };
        let QuestObjective::DefeatEnemy {
            enemy_id: req_enemy,
            required_kills,
            ..
        } = stage.objective
        else {
            continue;
        };
        if req_enemy != enemy_id {
            continue;
        }

        entry.stage_progress = entry
            .stage_progress
            .saturating_add(count)
            .min(required_kills);
        if entry.stage_progress >= required_kills {
            updates.push(advance_stage_or_complete(entry, quest, account, now));
        } else {
            updates.push(QuestProgressUpdate {
                quest_id: quest.id,
                quest_title: quest.title,
                quest_emoji: quest.emoji,
                new_stage_index: entry.stage_index,
                stage_progress: entry.stage_progress,
                stage_target: required_kills,
                stage_advanced: false,
                completed: None,
            });
        }
    }
    updates
}

pub fn record_quest_enemy_kill(
    quests: &mut CharacterQuests,
    account: &mut AccountState,
    enemy_id: &str,
    now: DateTime<Utc>,
) -> Vec<QuestProgressUpdate> {
    record_quest_enemy_kills(quests, account, enemy_id, 1, now)
}

pub fn record_quest_boss_defeat(
    quests: &mut CharacterQuests,
    account: &mut AccountState,
    boss_key: &str,
    now: DateTime<Utc>,
) -> Vec<QuestProgressUpdate> {
    let mut updates = Vec::new();
    for quest in ALL_QUESTS {
        let Some(entry) = quests.entries.get_mut(quest.id) else {
            continue;
        };
        if entry.status != QuestStatus::Active {
            continue;
        }

        let matching_stage_idx = quest
            .stages
            .iter()
            .enumerate()
            .skip(entry.stage_index)
            .find_map(|(idx, stage)| match stage.objective {
                QuestObjective::DefeatBoss { boss_key: req, .. } if req == boss_key => Some(idx),
                _ => None,
            });

        if let Some(target_idx) = matching_stage_idx {
            entry.stage_index = target_idx;
            entry.stage_progress = 1;
            updates.push(advance_stage_or_complete(entry, quest, account, now));
        }
    }
    updates
}

pub fn record_quest_region_visit(
    quests: &mut CharacterQuests,
    account: &mut AccountState,
    region: RegionId,
    now: DateTime<Utc>,
) -> Vec<QuestProgressUpdate> {
    let mut updates = Vec::new();
    for quest in ALL_QUESTS {
        let Some(entry) = quests.entries.get_mut(quest.id) else {
            continue;
        };
        if entry.status != QuestStatus::Active {
            continue;
        }
        let Some(stage) = quest.stages.get(entry.stage_index) else {
            continue;
        };
        let QuestObjective::VisitRegion {
            region: req_region, ..
        } = stage.objective
        else {
            continue;
        };
        if req_region != region {
            continue;
        }

        entry.stage_progress = 1;
        updates.push(advance_stage_or_complete(entry, quest, account, now));
    }
    updates
}

pub fn record_quest_dungeon_clear(
    quests: &mut CharacterQuests,
    account: &mut AccountState,
    dungeon_id: &str,
    now: DateTime<Utc>,
) -> Vec<QuestProgressUpdate> {
    let mut updates = Vec::new();
    for quest in ALL_QUESTS {
        let Some(entry) = quests.entries.get_mut(quest.id) else {
            continue;
        };
        if entry.status != QuestStatus::Active {
            continue;
        }
        let Some(stage) = quest.stages.get(entry.stage_index) else {
            continue;
        };
        let QuestObjective::ClearDungeon {
            dungeon_id: req_dungeon,
            ..
        } = stage.objective
        else {
            continue;
        };
        if req_dungeon != dungeon_id {
            continue;
        }

        entry.stage_progress = 1;
        updates.push(advance_stage_or_complete(entry, quest, account, now));
    }
    updates
}

pub fn deliver_quest_item(
    quests: &mut CharacterQuests,
    account: &mut AccountState,
    quest_id: &str,
    current_region: RegionId,
    available_qty: usize,
    now: DateTime<Utc>,
) -> Result<(&'static str, usize, QuestProgressUpdate), QuestError> {
    let quest =
        get_quest(quest_id).ok_or_else(|| QuestError::UnknownQuest(quest_id.to_string()))?;
    let entry = quests
        .entries
        .get_mut(quest.id)
        .ok_or_else(|| QuestError::NotActive(quest.title.to_string()))?;

    if entry.status != QuestStatus::Active {
        return Err(QuestError::NotActive(quest.title.to_string()));
    }

    let stage = quest
        .stages
        .get(entry.stage_index)
        .ok_or(QuestError::NotAtDeliverStage)?;
    let QuestObjective::DeliverItem {
        item_id,
        quantity,
        required_region,
        ..
    } = stage.objective
    else {
        return Err(QuestError::NotAtDeliverStage);
    };

    if let Some(req_region) = required_region {
        if current_region != req_region {
            return Err(QuestError::WrongDeliveryRegion {
                expected: req_region,
                current: current_region,
            });
        }
    }

    if available_qty < quantity {
        return Err(QuestError::MissingDeliveryItem {
            item_id,
            required: quantity,
            available: available_qty,
        });
    }

    entry.stage_progress = quantity as u32;
    let update = advance_stage_or_complete(entry, quest, account, now);
    Ok((item_id, quantity, update))
}

pub fn complete_quest_directly(
    quests: &mut CharacterQuests,
    account: &mut AccountState,
    quest_id: &str,
    now: DateTime<Utc>,
) -> Option<QuestCompletionReport> {
    let quest = get_quest(quest_id)?;
    if let Some(existing) = quests.entries.get(quest.id) {
        if existing.status == QuestStatus::Completed {
            return None;
        }
    }

    let entry = quests
        .entries
        .entry(quest.id.to_string())
        .or_insert_with(|| QuestProgress {
            quest_id: quest.id.to_string(),
            status: QuestStatus::Active,
            stage_index: 0,
            stage_progress: 0,
            flags: BTreeSet::new(),
            started_at: now,
            completed_at: None,
        });

    Some(finalize_quest_completion(entry, quest, account, now))
}

pub const LEGACY_QUEST_TAGS: &[&str] = &[
    "knows_about_shredders",
    "shredders_toy",
    "hated_by_shredders",
    "shredder_member",
    "shredder_in_debt",
    "fighting_garhyan",
    "has_known_vinizi",
    "vinizi_first_stage",
    "has_known_corlyn",
    "ignored_by_corlyn",
    "corlyn_quest",
    "fighting_agorath",
    "fighting_orsinium",
    "fighting_ethria",
];

fn ensure_entry_mut<'a>(
    quests: &'a mut CharacterQuests,
    quest_id: &str,
    now: DateTime<Utc>,
) -> &'a mut QuestProgress {
    quests
        .entries
        .entry(quest_id.to_string())
        .or_insert_with(|| QuestProgress {
            quest_id: quest_id.to_string(),
            status: QuestStatus::Active,
            stage_index: 0,
            stage_progress: 0,
            flags: BTreeSet::new(),
            started_at: now,
            completed_at: None,
        })
}

pub fn migrate_legacy_tags_to_quests(
    quests: &mut CharacterQuests,
    legacy_tags: &BTreeSet<String>,
    defeated_boss_keys: &BTreeSet<String>,
    now: DateTime<Utc>,
) -> usize {
    let mut migrated_tags = 0usize;

    let shredder_tags = [
        "knows_about_shredders",
        "shredders_toy",
        "hated_by_shredders",
        "shredder_member",
        "shredder_in_debt",
        "fighting_garhyan",
    ];
    if shredder_tags.iter().any(|t| legacy_tags.contains(*t)) {
        let entry = ensure_entry_mut(quests, "shredders_pact", now);
        if legacy_tags.contains("knows_about_shredders") {
            migrated_tags += 1;
            entry.flags.insert("shredders_met".to_string());
            if entry.stage_index == 0 {
                entry.stage_index = 1;
                entry.stage_progress = 0;
            }
        }
        if legacy_tags.contains("shredders_toy") {
            migrated_tags += 1;
            entry.flags.insert("toy".to_string());
        }
        if legacy_tags.contains("hated_by_shredders") {
            migrated_tags += 1;
            entry.flags.insert("hated".to_string());
        }
        if legacy_tags.contains("shredder_member") {
            migrated_tags += 1;
            entry.flags.insert("member".to_string());
            entry.flags.insert("shredders_trial_done".to_string());
            if entry.stage_index < 2 {
                entry.stage_index = 2;
                entry.stage_progress = 0;
            }
        }
        if legacy_tags.contains("shredder_in_debt") {
            migrated_tags += 1;
            entry.flags.insert("in_debt".to_string());
        }
        if legacy_tags.contains("fighting_garhyan") {
            migrated_tags += 1;
            entry.flags.insert("fighting_garhyan".to_string());
            entry.flags.insert("shredders_trial_done".to_string());
            if entry.stage_index < 2 {
                entry.stage_index = 2;
                entry.stage_progress = 0;
            }
        }
        if defeated_boss_keys.contains("garhyan") {
            entry.status = QuestStatus::Completed;
            entry.stage_index = 2;
            entry.stage_progress = 1;
            if entry.completed_at.is_none() {
                entry.completed_at = Some(now);
            }
        }
    }

    if legacy_tags.contains("has_known_vinizi") || legacy_tags.contains("vinizi_first_stage") {
        let entry = ensure_entry_mut(quests, "vinizi_mark", now);
        if legacy_tags.contains("has_known_vinizi") {
            migrated_tags += 1;
            entry.flags.insert("vinizi_met".to_string());
            if entry.stage_index == 0 {
                entry.stage_index = 1;
                entry.stage_progress = 0;
            }
        }
        if legacy_tags.contains("vinizi_first_stage") {
            migrated_tags += 1;
            entry.flags.insert("vinizi_marked".to_string());
            if entry.stage_index < 2 {
                entry.stage_index = 2;
                entry.stage_progress = 0;
            }
        }
    }

    if legacy_tags.contains("has_known_corlyn")
        || legacy_tags.contains("ignored_by_corlyn")
        || legacy_tags.contains("corlyn_quest")
    {
        let entry = ensure_entry_mut(quests, "corlyn_abnegation", now);
        if legacy_tags.contains("has_known_corlyn") {
            migrated_tags += 1;
            entry.flags.insert("corlyn_met".to_string());
        }
        if legacy_tags.contains("corlyn_quest") {
            migrated_tags += 1;
            entry.flags.insert("corlyn_accepted".to_string());
            if entry.stage_index < 1 {
                entry.stage_index = 1;
                entry.stage_progress = 0;
            }
        }
        if legacy_tags.contains("ignored_by_corlyn") {
            migrated_tags += 1;
            if entry.status != QuestStatus::Completed {
                entry.status = QuestStatus::Failed;
            }
        }
    }

    if legacy_tags.contains("fighting_agorath") {
        migrated_tags += 1;
        let entry = ensure_entry_mut(quests, "duelist_trial", now);
        entry.flags.insert("fighting_agorath".to_string());
        if entry.stage_index < 1 {
            entry.stage_index = 1;
            entry.stage_progress = 0;
        }
    }

    if legacy_tags.contains("fighting_orsinium") {
        migrated_tags += 1;
        let entry = ensure_entry_mut(quests, "colossus_awakening", now);
        entry.flags.insert("fighting_orsinium".to_string());
        if entry.stage_index < 1 {
            entry.stage_index = 1;
            entry.stage_progress = 0;
        }
    }

    if legacy_tags.contains("fighting_ethria") {
        migrated_tags += 1;
        let entry = ensure_entry_mut(quests, "boss_ethria_temple", now);
        entry.flags.insert("fighting_ethria".to_string());
        if entry.stage_index < 2 {
            entry.stage_index = 2;
            entry.stage_progress = 0;
        }
    }

    migrated_tags
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn full_snapshot(pl: i64) -> QuestContextSnapshot {
        QuestContextSnapshot {
            player_pl: pl,
            current_region: RegionId::Greenagis,
            visited_regions: RegionId::ALL.into_iter().collect(),
            defeated_bosses: ["ethria".to_string(), "microlord_diabolius".to_string()]
                .into_iter()
                .collect(),
            bestiary_discoveries: 10,
            world_quests_completed: BTreeSet::new(),
        }
    }

    #[test]
    fn test_all_quests_catalog_integrity_and_unique_ids() {
        assert_eq!(ALL_QUESTS.len(), 14);
        let mut ids = HashSet::new();
        let mut lore_ids = HashSet::new();

        for q in ALL_QUESTS {
            assert!(ids.insert(q.id), "Duplicate quest id: {}", q.id);
            assert!(!q.stages.is_empty(), "Quest '{}' has no stages", q.id);
            let lore = q
                .rewards
                .lore_unlock
                .expect("Every quest unlocks a unique lore entry");
            assert!(lore_ids.insert(lore), "Duplicate lore unlock: {lore}");
            assert!(
                get_lore_entry(lore).is_some(),
                "Missing lore codex entry '{lore}' for quest '{}'",
                q.id
            );
        }

        // All 8 bosses are referenced by formal quests
        for boss in [
            "garhyan",
            "agorath",
            "orsinium",
            "ethria",
            "microlord_diabolius",
            "macrolord_vastorrant",
            "amelia_echo",
            "yiuricat",
        ] {
            assert!(
                ALL_QUESTS
                    .iter()
                    .any(|q| q.boss_encounter_key == Some(boss)),
                "Boss '{boss}' missing from quest catalog"
            );
        }
    }

    #[test]
    fn test_start_quest_checks_prereqs_and_auto_advances_initial_visit() {
        let mut quests = CharacterQuests::default();
        let mut acc = AccountState::new("u1".into());
        let now = Utc::now();

        let weak_snap = QuestContextSnapshot {
            player_pl: 80,
            current_region: RegionId::Greenagis,
            visited_regions: [RegionId::Greenagis].into_iter().collect(),
            defeated_bosses: BTreeSet::new(),
            bestiary_discoveries: 0,
            world_quests_completed: BTreeSet::new(),
        };

        assert!(matches!(
            start_quest(
                &mut quests,
                &mut acc,
                "boss_ethria_temple",
                &weak_snap,
                now,
                false
            ),
            Err(QuestError::PrerequisitesNotMet(_))
        ));

        let snap = QuestContextSnapshot {
            player_pl: 200,
            current_region: RegionId::Tenypt,
            visited_regions: [RegionId::Tenypt].into_iter().collect(),
            defeated_bosses: BTreeSet::new(),
            bestiary_discoveries: 2,
            world_quests_completed: BTreeSet::new(),
        };

        let upd = start_quest(
            &mut quests,
            &mut acc,
            "boss_ethria_temple",
            &snap,
            now,
            false,
        )
        .unwrap();
        assert!(upd.stage_advanced);
        assert_eq!(upd.new_stage_index, 1);
        assert_eq!(upd.stage_target, 3);
    }

    #[test]
    fn test_quest_enemy_boss_deliver_and_lineage_idempotency() {
        let mut quests = CharacterQuests::default();
        let mut acc = AccountState::new("u1".into());
        let now = Utc::now();
        let snap = full_snapshot(400);

        start_quest(
            &mut quests,
            &mut acc,
            "boss_ethria_temple",
            &snap,
            now,
            false,
        )
        .unwrap();

        let u1 = record_quest_enemy_kills(&mut quests, &mut acc, "mummified_swordsman", 2, now);
        assert_eq!(u1.len(), 1);
        assert!(!u1[0].stage_advanced);
        assert_eq!(u1[0].stage_progress, 2);

        let u2 = record_quest_enemy_kill(&mut quests, &mut acc, "mummified_swordsman", now);
        assert_eq!(u2.len(), 1);
        assert!(u2[0].stage_advanced);
        assert_eq!(u2[0].new_stage_index, 2);

        let ub = record_quest_boss_defeat(&mut quests, &mut acc, "ethria", now);
        assert_eq!(ub.len(), 1);
        let rep = ub[0].completed.as_ref().unwrap();
        assert_eq!(rep.lineage_points_awarded, 45);
        assert!(rep.newly_recorded_world_quest);
        assert_eq!(acc.lineage_points, 45);
        assert!(acc
            .world_quests_completed
            .contains(&"boss_ethria_temple".to_string()));
        assert!(acc
            .discovered_lore
            .contains(&"ethria_manifesto".to_string()));

        // Second generation character completing the same quest must NOT duplicate lineage_points
        let mut gen2_quests = CharacterQuests::default();
        start_quest(
            &mut gen2_quests,
            &mut acc,
            "boss_ethria_temple",
            &snap,
            now,
            false,
        )
        .unwrap();
        let ub2 = record_quest_boss_defeat(&mut gen2_quests, &mut acc, "ethria", now);
        assert_eq!(ub2[0].completed.as_ref().unwrap().lineage_points_awarded, 0);
        assert_eq!(acc.lineage_points, 45);
    }

    #[test]
    fn test_corlyn_deliver_item_requires_icefields_and_completes() {
        let mut quests = CharacterQuests::default();
        let mut acc = AccountState::new("u1".into());
        let now = Utc::now();

        let flag_upd = record_quest_event_flag(
            &mut quests,
            &mut acc,
            "corlyn_abnegation",
            "corlyn_accepted",
            now,
        )
        .unwrap();
        assert!(flag_upd.stage_advanced);
        assert_eq!(flag_upd.new_stage_index, 1);

        assert!(matches!(
            deliver_quest_item(
                &mut quests,
                &mut acc,
                "corlyn_abnegation",
                RegionId::Greenagis,
                1,
                now
            ),
            Err(QuestError::WrongDeliveryRegion { .. })
        ));
        assert!(matches!(
            deliver_quest_item(
                &mut quests,
                &mut acc,
                "corlyn_abnegation",
                RegionId::Icefields,
                0,
                now
            ),
            Err(QuestError::MissingDeliveryItem { .. })
        ));

        let (item_id, qty, done) = deliver_quest_item(
            &mut quests,
            &mut acc,
            "corlyn_abnegation",
            RegionId::Icefields,
            1,
            now,
        )
        .unwrap();
        assert_eq!(item_id, "ethria_katana");
        assert_eq!(qty, 1);
        assert!(done.completed.is_some());
        assert!(quests.is_completed("corlyn_abnegation"));
    }

    #[test]
    fn test_fail_and_abandon_quest_allows_restart() {
        let mut quests = CharacterQuests::default();
        let mut acc = AccountState::new("u1".into());
        let now = Utc::now();
        let snap = full_snapshot(100);

        fail_quest(&mut quests, &mut acc, "corlyn_abnegation", "Recusou Corlyn");
        assert!(quests.is_failed("corlyn_abnegation"));
        assert!(matches!(
            start_quest(
                &mut quests,
                &mut acc,
                "corlyn_abnegation",
                &snap,
                now,
                false
            ),
            Err(QuestError::QuestFailed(_))
        ));

        abandon_quest(&mut quests, "corlyn_abnegation").unwrap();
        assert!(!quests.is_failed("corlyn_abnegation"));
        assert!(start_quest(
            &mut quests,
            &mut acc,
            "corlyn_abnegation",
            &snap,
            now,
            false
        )
        .is_ok());
    }

    #[test]
    fn test_migrate_legacy_tags_to_quests_is_idempotent() {
        let mut quests = CharacterQuests::default();
        let now = Utc::now();
        let tags: BTreeSet<String> = [
            "knows_about_shredders",
            "hated_by_shredders",
            "has_known_vinizi",
            "vinizi_first_stage",
            "has_known_corlyn",
            "corlyn_quest",
            "fighting_ethria",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();
        let defeated: BTreeSet<String> = ["garhyan".to_string()].into_iter().collect();

        let count = migrate_legacy_tags_to_quests(&mut quests, &tags, &defeated, now);
        assert_eq!(count, 7);
        assert!(quests.is_completed("shredders_pact"));
        assert!(quests.has_flag("shredders_pact", "hated"));
        assert!(quests.is_active("vinizi_mark"));
        assert_eq!(quests.stage_index("vinizi_mark"), Some(2));
        assert!(quests.has_flag("vinizi_mark", "vinizi_marked"));
        assert!(quests.is_active("corlyn_abnegation"));
        assert_eq!(quests.stage_index("corlyn_abnegation"), Some(1));
        assert!(quests.is_active("boss_ethria_temple"));
        assert_eq!(quests.stage_index("boss_ethria_temple"), Some(2));
        assert!(quests.has_flag("boss_ethria_temple", "fighting_ethria"));
    }
}
