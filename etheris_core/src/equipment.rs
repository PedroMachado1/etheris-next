use std::{collections::BTreeMap, fmt::Display};

use etheris_common::clear_string;
use serde::{Deserialize, Serialize};

use crate::{
    account::{RelicInstance, RelicRarity},
    professions::{ItemStackSpec, ProfessionKind},
};

pub const MAX_REFINE_LEVEL: u8 = 5;
pub const MAX_DAMAGE_REDUCTION_PCT: i32 = 50;
pub const MAX_CRIT_CHANCE_PCT: i32 = 50;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum CombatStyle {
    #[default]
    Melee,
    Ranged,
    Ether,
}

impl CombatStyle {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Melee => "Corpo-a-Corpo",
            Self::Ranged => "Distância",
            Self::Ether => "Éter",
        }
    }

    pub const fn emoji(self) -> &'static str {
        match self {
            Self::Melee => "⚔️",
            Self::Ranged => "🏹",
            Self::Ether => "🔮",
        }
    }
}

impl Display for CombatStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum EquipmentSlot {
    MainHand,
    OffHand,
    Head,
    Chest,
    Legs,
    Boots,
    Ring,
    #[default]
    Amulet,
}

impl EquipmentSlot {
    pub const ALL: [Self; 8] = [
        Self::MainHand,
        Self::OffHand,
        Self::Head,
        Self::Chest,
        Self::Legs,
        Self::Boots,
        Self::Ring,
        Self::Amulet,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::MainHand => "main_hand",
            Self::OffHand => "off_hand",
            Self::Head => "head",
            Self::Chest => "chest",
            Self::Legs => "legs",
            Self::Boots => "boots",
            Self::Ring => "ring",
            Self::Amulet => "amulet",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::MainHand => "Mão Principal",
            Self::OffHand => "Mão Secundária",
            Self::Head => "Cabeça",
            Self::Chest => "Peitoral",
            Self::Legs => "Pernas",
            Self::Boots => "Botas",
            Self::Ring => "Anel",
            Self::Amulet => "Amuleto",
        }
    }

    pub const fn emoji(self) -> &'static str {
        match self {
            Self::MainHand => "⚔️",
            Self::OffHand => "🛡️",
            Self::Head => "🪖",
            Self::Chest => "🦺",
            Self::Legs => "👖",
            Self::Boots => "🥾",
            Self::Ring => "💍",
            Self::Amulet => "📿",
        }
    }

    pub fn from_str_flexible(input: &str) -> Option<Self> {
        let norm = clear_string(input.trim());
        match norm.as_str() {
            "mainhand" | "main_hand" | "mao principal" | "maoprincipal" | "arma"
            | "armaprincipal" | "weapon" | "1" => Some(Self::MainHand),
            "offhand" | "off_hand" | "mao secundaria" | "maosecundaria" | "secundaria"
            | "escudo" | "shield" | "foco" | "aljava" | "2" => Some(Self::OffHand),
            "head" | "cabeca" | "capacete" | "elmo" | "helmet" | "capuz" | "diadema" | "3" => {
                Some(Self::Head)
            }
            "chest" | "peitoral" | "armadura" | "armor" | "torso" | "peito" | "colete"
            | "manto" | "4" => Some(Self::Chest),
            "legs" | "pernas" | "perna" | "calca" | "calcas" | "grevas" | "perneiras" | "5" => {
                Some(Self::Legs)
            }
            "boots" | "botas" | "bota" | "pes" | "pe" | "calcado" | "6" => Some(Self::Boots),
            "ring" | "anel" | "alianca" | "sinete" | "7" => Some(Self::Ring),
            "amulet" | "amuleto" | "colar" | "pingente" | "talisma" | "8" => Some(Self::Amulet),
            _ => None,
        }
    }
}

impl Display for EquipmentSlot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

fn scale_flat_refine(value: i32, level: u8) -> i32 {
    if value <= 0 || level == 0 {
        return value;
    }
    let scaled = ((value as f64) * 0.12 * (level as f64)).round() as i32;
    value + scaled.max(level as i32)
}

fn scale_step_refine(value: i32, level: u8) -> i32 {
    if value <= 0 || level == 0 {
        return value;
    }
    let bonus = if level >= 5 {
        2
    } else if level >= 3 {
        1
    } else {
        0
    };
    value + bonus
}

fn push_stat_label(out: &mut Vec<String>, label: &str, value: i32, suffix: &str) {
    if value == 0 {
        return;
    }
    let formatted = if value > 0 {
        format!("+{value}{suffix} {label}")
    } else {
        format!("{value}{suffix} {label}")
    };
    out.push(formatted);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GearStats {
    #[serde(default)]
    pub physical_attack: i32,
    #[serde(default)]
    pub ranged_attack: i32,
    #[serde(default)]
    pub ether_attack: i32,
    #[serde(default)]
    pub defense: i32,
    #[serde(default)]
    pub damage_reduction_pct: i32,
    #[serde(default)]
    pub resistance_bonus: i32,
    #[serde(default)]
    pub vitality_bonus: i32,
    #[serde(default)]
    pub ether_bonus: i32,
    #[serde(default)]
    pub accuracy_bonus: i32,
    #[serde(default)]
    pub crit_chance_pct: i32,
    #[serde(default)]
    pub ether_regen_bonus: i32,
}

impl GearStats {
    pub const ZERO: Self = Self {
        physical_attack: 0,
        ranged_attack: 0,
        ether_attack: 0,
        defense: 0,
        damage_reduction_pct: 0,
        resistance_bonus: 0,
        vitality_bonus: 0,
        ether_bonus: 0,
        accuracy_bonus: 0,
        crit_chance_pct: 0,
        ether_regen_bonus: 0,
    };

    pub const fn add(self, rhs: Self) -> Self {
        Self {
            physical_attack: self.physical_attack + rhs.physical_attack,
            ranged_attack: self.ranged_attack + rhs.ranged_attack,
            ether_attack: self.ether_attack + rhs.ether_attack,
            defense: self.defense + rhs.defense,
            damage_reduction_pct: self.damage_reduction_pct + rhs.damage_reduction_pct,
            resistance_bonus: self.resistance_bonus + rhs.resistance_bonus,
            vitality_bonus: self.vitality_bonus + rhs.vitality_bonus,
            ether_bonus: self.ether_bonus + rhs.ether_bonus,
            accuracy_bonus: self.accuracy_bonus + rhs.accuracy_bonus,
            crit_chance_pct: self.crit_chance_pct + rhs.crit_chance_pct,
            ether_regen_bonus: self.ether_regen_bonus + rhs.ether_regen_bonus,
        }
    }

    pub const fn sub(self, rhs: Self) -> Self {
        Self {
            physical_attack: self.physical_attack - rhs.physical_attack,
            ranged_attack: self.ranged_attack - rhs.ranged_attack,
            ether_attack: self.ether_attack - rhs.ether_attack,
            defense: self.defense - rhs.defense,
            damage_reduction_pct: self.damage_reduction_pct - rhs.damage_reduction_pct,
            resistance_bonus: self.resistance_bonus - rhs.resistance_bonus,
            vitality_bonus: self.vitality_bonus - rhs.vitality_bonus,
            ether_bonus: self.ether_bonus - rhs.ether_bonus,
            accuracy_bonus: self.accuracy_bonus - rhs.accuracy_bonus,
            crit_chance_pct: self.crit_chance_pct - rhs.crit_chance_pct,
            ether_regen_bonus: self.ether_regen_bonus - rhs.ether_regen_bonus,
        }
    }

    pub fn clamped_totals(self) -> Self {
        Self {
            physical_attack: self.physical_attack.max(0),
            ranged_attack: self.ranged_attack.max(0),
            ether_attack: self.ether_attack.max(0),
            defense: self.defense.max(0),
            damage_reduction_pct: self.damage_reduction_pct.clamp(0, MAX_DAMAGE_REDUCTION_PCT),
            resistance_bonus: self.resistance_bonus.max(0),
            vitality_bonus: self.vitality_bonus.max(0),
            ether_bonus: self.ether_bonus.max(0),
            accuracy_bonus: self.accuracy_bonus,
            crit_chance_pct: self.crit_chance_pct.clamp(0, MAX_CRIT_CHANCE_PCT),
            ether_regen_bonus: self.ether_regen_bonus.max(0),
        }
    }

    pub fn scale_by_refine(self, refine_level: u8) -> Self {
        let lv = refine_level.min(MAX_REFINE_LEVEL);
        if lv == 0 {
            return self;
        }
        Self {
            physical_attack: scale_flat_refine(self.physical_attack, lv),
            ranged_attack: scale_flat_refine(self.ranged_attack, lv),
            ether_attack: scale_flat_refine(self.ether_attack, lv),
            defense: scale_flat_refine(self.defense, lv),
            damage_reduction_pct: scale_step_refine(self.damage_reduction_pct, lv),
            resistance_bonus: scale_flat_refine(self.resistance_bonus, lv),
            vitality_bonus: scale_flat_refine(self.vitality_bonus, lv),
            ether_bonus: scale_flat_refine(self.ether_bonus, lv),
            accuracy_bonus: scale_step_refine(self.accuracy_bonus, lv),
            crit_chance_pct: scale_step_refine(self.crit_chance_pct, lv),
            ether_regen_bonus: scale_step_refine(self.ether_regen_bonus, lv),
        }
    }

    pub fn combat_power_score(self) -> i32 {
        let peak_atk = self
            .physical_attack
            .max(self.ranged_attack)
            .max(self.ether_attack);
        peak_atk * 2
            + self.defense * 2
            + self.damage_reduction_pct * 4
            + (self.resistance_bonus / 4)
            + (self.vitality_bonus / 3)
            + (self.ether_bonus / 3)
            + self.accuracy_bonus
            + self.crit_chance_pct * 2
            + self.ether_regen_bonus * 3
    }

    pub const fn is_zero(self) -> bool {
        self.physical_attack == 0
            && self.ranged_attack == 0
            && self.ether_attack == 0
            && self.defense == 0
            && self.damage_reduction_pct == 0
            && self.resistance_bonus == 0
            && self.vitality_bonus == 0
            && self.ether_bonus == 0
            && self.accuracy_bonus == 0
            && self.crit_chance_pct == 0
            && self.ether_regen_bonus == 0
    }

    pub fn format_summary_parts(self) -> Vec<String> {
        let mut parts = Vec::new();
        push_stat_label(&mut parts, "ATK Físico", self.physical_attack, "");
        push_stat_label(&mut parts, "ATK Distância", self.ranged_attack, "");
        push_stat_label(&mut parts, "ATK Éter", self.ether_attack, "");
        push_stat_label(&mut parts, "DEF", self.defense, "");
        push_stat_label(&mut parts, "Redução", self.damage_reduction_pct, "%");
        push_stat_label(&mut parts, "Resistência", self.resistance_bonus, "");
        push_stat_label(&mut parts, "Vitalidade", self.vitality_bonus, "");
        push_stat_label(&mut parts, "Éter", self.ether_bonus, "");
        push_stat_label(&mut parts, "Precisão", self.accuracy_bonus, "");
        push_stat_label(&mut parts, "Crítico", self.crit_chance_pct, "%");
        push_stat_label(&mut parts, "Regen Éter", self.ether_regen_bonus, "/t");
        parts
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EquipmentDelta {
    pub before: GearStats,
    pub after: GearStats,
}

impl EquipmentDelta {
    pub fn compute(before: GearStats, after: GearStats) -> Self {
        Self { before, after }
    }

    pub fn diff(&self) -> GearStats {
        self.after.sub(self.before)
    }

    pub fn is_empty(&self) -> bool {
        self.diff().is_zero()
    }

    pub fn format_lines(&self) -> Vec<String> {
        let d = self.diff();
        let mut lines = Vec::new();
        push_stat_label(&mut lines, "ATK Físico", d.physical_attack, "");
        push_stat_label(&mut lines, "ATK Distância", d.ranged_attack, "");
        push_stat_label(&mut lines, "ATK Éter", d.ether_attack, "");
        push_stat_label(&mut lines, "DEF", d.defense, "");
        push_stat_label(&mut lines, "Redução", d.damage_reduction_pct, "%");
        push_stat_label(&mut lines, "Res", d.resistance_bonus, "");
        push_stat_label(&mut lines, "Vit", d.vitality_bonus, "");
        push_stat_label(&mut lines, "Éter", d.ether_bonus, "");
        push_stat_label(&mut lines, "Precisão", d.accuracy_bonus, "");
        push_stat_label(&mut lines, "Crítico", d.crit_chance_pct, "%");
        push_stat_label(&mut lines, "Regen Éter", d.ether_regen_bonus, "/t");
        lines
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnchantCost {
    pub orbs: i64,
    pub materials: &'static [ItemStackSpec],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EnchantmentKind {
    Fierce,
    EagleEye,
    Arcane,
    Fortified,
    Vital,
    Astral,
}

impl EnchantmentKind {
    pub const ALL: [Self; 6] = [
        Self::Fierce,
        Self::EagleEye,
        Self::Arcane,
        Self::Fortified,
        Self::Vital,
        Self::Astral,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Fierce => "fierce",
            Self::EagleEye => "eagle_eye",
            Self::Arcane => "arcane",
            Self::Fortified => "fortified",
            Self::Vital => "vital",
            Self::Astral => "astral",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Fierce => "Feroz",
            Self::EagleEye => "Olho de Águia",
            Self::Arcane => "Arcano",
            Self::Fortified => "Fortificado",
            Self::Vital => "Vital",
            Self::Astral => "Astral",
        }
    }

    pub const fn emoji(self) -> &'static str {
        match self {
            Self::Fierce => "⚔️",
            Self::EagleEye => "🎯",
            Self::Arcane => "🔮",
            Self::Fortified => "🛡️",
            Self::Vital => "❤️",
            Self::Astral => "✨",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Fierce => "ATK Físico +8 · Crítico +4%",
            Self::EagleEye => "ATK Distância +8 · Precisão +8 · Crítico +3%",
            Self::Arcane => "ATK Éter +10 · Éter +25 · Regen Éter +2/t",
            Self::Fortified => "DEF +10 · Redução +3%",
            Self::Vital => "Resistência +45 · Vitalidade +20",
            Self::Astral => "Éter +30 · Precisão +5 · Crítico +3% · Regen Éter +3/t",
        }
    }

    pub const fn bonus_stats(self) -> GearStats {
        match self {
            Self::Fierce => GearStats {
                physical_attack: 8,
                crit_chance_pct: 4,
                ..GearStats::ZERO
            },
            Self::EagleEye => GearStats {
                ranged_attack: 8,
                accuracy_bonus: 8,
                crit_chance_pct: 3,
                ..GearStats::ZERO
            },
            Self::Arcane => GearStats {
                ether_attack: 10,
                ether_bonus: 25,
                ether_regen_bonus: 2,
                ..GearStats::ZERO
            },
            Self::Fortified => GearStats {
                defense: 10,
                damage_reduction_pct: 3,
                ..GearStats::ZERO
            },
            Self::Vital => GearStats {
                resistance_bonus: 45,
                vitality_bonus: 20,
                ..GearStats::ZERO
            },
            Self::Astral => GearStats {
                ether_bonus: 30,
                accuracy_bonus: 5,
                crit_chance_pct: 3,
                ether_regen_bonus: 3,
                ..GearStats::ZERO
            },
        }
    }

    pub const fn cost(self) -> EnchantCost {
        const FIERCE: &[ItemStackSpec] = &[
            ItemStackSpec::new("steel_bar", 2),
            ItemStackSpec::new("stardust", 2),
        ];
        const EAGLE_EYE: &[ItemStackSpec] = &[
            ItemStackSpec::new("treated_leather", 2),
            ItemStackSpec::new("stardust", 2),
        ];
        const ARCANE: &[ItemStackSpec] = &[
            ItemStackSpec::new("ether_dust", 2),
            ItemStackSpec::new("ether_blossom", 2),
        ];
        const FORTIFIED: &[ItemStackSpec] = &[
            ItemStackSpec::new("iron_bar", 2),
            ItemStackSpec::new("stardust", 2),
        ];
        const VITAL: &[ItemStackSpec] = &[
            ItemStackSpec::new("sunleaf_herb", 2),
            ItemStackSpec::new("frost_lotus", 1),
            ItemStackSpec::new("stardust", 2),
        ];
        const ASTRAL: &[ItemStackSpec] = &[
            ItemStackSpec::new("stardust", 3),
            ItemStackSpec::new("ether_dust", 2),
        ];

        match self {
            Self::Fierce => EnchantCost {
                orbs: 350,
                materials: FIERCE,
            },
            Self::EagleEye => EnchantCost {
                orbs: 350,
                materials: EAGLE_EYE,
            },
            Self::Arcane => EnchantCost {
                orbs: 400,
                materials: ARCANE,
            },
            Self::Fortified => EnchantCost {
                orbs: 350,
                materials: FORTIFIED,
            },
            Self::Vital => EnchantCost {
                orbs: 350,
                materials: VITAL,
            },
            Self::Astral => EnchantCost {
                orbs: 500,
                materials: ASTRAL,
            },
        }
    }

    pub fn from_str_flexible(input: &str) -> Option<Self> {
        let norm = clear_string(input.trim());
        match norm.as_str() {
            "fierce" | "feroz" => Some(Self::Fierce),
            "eagle_eye" | "eagleeye" | "olho de aguia" | "olhodeaguia" | "aguia" => {
                Some(Self::EagleEye)
            }
            "arcane" | "arcano" | "arcana" => Some(Self::Arcane),
            "fortified" | "fortificado" | "fortificada" | "defesa" => Some(Self::Fortified),
            "vital" | "vida" => Some(Self::Vital),
            "astral" | "estrelas" => Some(Self::Astral),
            _ => None,
        }
    }
}

impl Display for EnchantmentKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RelicPassive {
    LifestealPct(u8),
    BleedOnHitPct(u8),
    ElementalWardPct(u8),
    TurnResistanceRegen(i32),
    OverloadDampeningPct(u8),
    ExecutionDamagePct(u8),
}

impl RelicPassive {
    pub fn description(self) -> String {
        match self {
            Self::LifestealPct(pct) => {
                format!("Roubo de Vida: cura {pct}% do dano direto causado.")
            }
            Self::BleedOnHitPct(pct) => {
                format!("Lâmina Infesta: {pct}% de chance de causar Sangramento ao acertar.")
            }
            Self::ElementalWardPct(pct) => {
                format!("Égide Elemental: reduz em +{pct}% o dano elemental recebido.")
            }
            Self::TurnResistanceRegen(amount) => {
                format!("Fôlego Eterno: regenera +{amount} Resistência por turno ativo.")
            }
            Self::OverloadDampeningPct(pct) => {
                format!("Estabilizador Etéreo: reduz em {pct}% o ganho de sobrecarga de éter.")
            }
            Self::ExecutionDamagePct(pct) => {
                format!("Instinto Executor: +{pct}% de dano contra alvos com <=40% de vida.")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelicTemplate {
    pub boss_key: &'static str,
    pub item_identifier: &'static str,
    pub display_name: &'static str,
    pub rarity: RelicRarity,
    pub slot: EquipmentSlot,
    pub stats: GearStats,
    pub passive: RelicPassive,
}

pub const ALL_RELIC_TEMPLATES: &[RelicTemplate] = &[
    RelicTemplate {
        boss_key: "garhyan",
        item_identifier: "relic_garhyan_crown",
        display_name: "Coroa Roída de Garhyan",
        rarity: RelicRarity::Rare,
        slot: EquipmentSlot::Head,
        stats: GearStats {
            ether_attack: 12,
            defense: 14,
            resistance_bonus: 55,
            ether_bonus: 25,
            ..GearStats::ZERO
        },
        passive: RelicPassive::BleedOnHitPct(35),
    },
    RelicTemplate {
        boss_key: "agorath",
        item_identifier: "relic_agorath_creed",
        display_name: "Sinete de Duelo de Agorath",
        rarity: RelicRarity::Epic,
        slot: EquipmentSlot::Ring,
        stats: GearStats {
            physical_attack: 22,
            defense: 10,
            accuracy_bonus: 10,
            crit_chance_pct: 12,
            ..GearStats::ZERO
        },
        passive: RelicPassive::ExecutionDamagePct(25),
    },
    RelicTemplate {
        boss_key: "orsinium",
        item_identifier: "relic_orsinium_bulwark",
        display_name: "Égide Forjada de Orsinium",
        rarity: RelicRarity::Epic,
        slot: EquipmentSlot::OffHand,
        stats: GearStats {
            defense: 32,
            damage_reduction_pct: 12,
            resistance_bonus: 120,
            vitality_bonus: 40,
            ..GearStats::ZERO
        },
        passive: RelicPassive::TurnResistanceRegen(18),
    },
    RelicTemplate {
        boss_key: "ethria",
        item_identifier: "relic_ethria_heart",
        display_name: "Coração Evolutivo de Ethria",
        rarity: RelicRarity::Legendary,
        slot: EquipmentSlot::Amulet,
        stats: GearStats {
            ether_attack: 34,
            ether_bonus: 70,
            accuracy_bonus: 10,
            crit_chance_pct: 10,
            ether_regen_bonus: 6,
            ..GearStats::ZERO
        },
        passive: RelicPassive::OverloadDampeningPct(35),
    },
    RelicTemplate {
        boss_key: "microlord_diabolius",
        item_identifier: "relic_diabolius_shroud",
        display_name: "Manto Abissal de Diabolius",
        rarity: RelicRarity::Legendary,
        slot: EquipmentSlot::Chest,
        stats: GearStats {
            ether_attack: 26,
            defense: 26,
            damage_reduction_pct: 10,
            resistance_bonus: 140,
            ether_bonus: 50,
            ..GearStats::ZERO
        },
        passive: RelicPassive::ElementalWardPct(20),
    },
    RelicTemplate {
        boss_key: "macrolord_vastorrant",
        item_identifier: "relic_vastorrant_greaves",
        display_name: "Grevas Titânicas de Vastorránt",
        rarity: RelicRarity::Mythic,
        slot: EquipmentSlot::Legs,
        stats: GearStats {
            physical_attack: 30,
            defense: 34,
            damage_reduction_pct: 10,
            resistance_bonus: 160,
            vitality_bonus: 75,
            ..GearStats::ZERO
        },
        passive: RelicPassive::LifestealPct(18),
    },
    RelicTemplate {
        boss_key: "amelia_echo",
        item_identifier: "relic_amelia_broken_crown",
        display_name: "Coroa Partida de Amelia",
        rarity: RelicRarity::Mythic,
        slot: EquipmentSlot::Head,
        stats: GearStats {
            physical_attack: 22,
            ether_attack: 36,
            defense: 36,
            damage_reduction_pct: 12,
            resistance_bonus: 185,
            vitality_bonus: 80,
            ether_bonus: 85,
            accuracy_bonus: 12,
            crit_chance_pct: 12,
            ..GearStats::ZERO
        },
        passive: RelicPassive::TurnResistanceRegen(26),
    },
    RelicTemplate {
        boss_key: "yiuricat",
        item_identifier: "relic_yiuricat_abnegation_mantle",
        display_name: "Manto da Abnegação",
        rarity: RelicRarity::Mythic,
        slot: EquipmentSlot::Chest,
        stats: GearStats {
            physical_attack: 28,
            ranged_attack: 28,
            ether_attack: 44,
            defense: 40,
            damage_reduction_pct: 14,
            resistance_bonus: 220,
            vitality_bonus: 100,
            ether_bonus: 110,
            crit_chance_pct: 14,
            ether_regen_bonus: 8,
            ..GearStats::ZERO
        },
        passive: RelicPassive::ExecutionDamagePct(35),
    },
];

pub fn get_boss_relic_template(boss_key: &str) -> Option<&'static RelicTemplate> {
    ALL_RELIC_TEMPLATES.iter().find(|t| t.boss_key == boss_key)
}

pub fn create_boss_relic(boss_key: &str, instance_id: String) -> Option<RelicInstance> {
    let tpl = get_boss_relic_template(boss_key)?;
    Some(RelicInstance {
        id: instance_id,
        item_identifier: tpl.item_identifier.to_string(),
        display_name: tpl.display_name.to_string(),
        rarity: tpl.rarity,
        passive_description: tpl.passive.description(),
        slot: tpl.slot,
        stats: tpl.stats,
        passive: Some(tpl.passive),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EquipmentRecipe {
    pub profession: ProfessionKind,
    pub required_level: u32,
    pub base_xp: u64,
    pub base_mastery_xp: u64,
    pub inputs: &'static [ItemStackSpec],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EquipmentDefinition {
    pub item_id: &'static str,
    pub display_name: &'static str,
    pub slot: EquipmentSlot,
    pub tier: u8,
    pub style: Option<CombatStyle>,
    pub base_stats: GearStats,
    pub recipe: Option<EquipmentRecipe>,
}

pub const ALL_EQUIPMENT: &[EquipmentDefinition] = &[
    // --- Legacy Weapons (8, unforgeable compat) ---
    EquipmentDefinition {
        item_id: "stick",
        display_name: "Graveto",
        slot: EquipmentSlot::MainHand,
        tier: 1,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            physical_attack: 3,
            ..GearStats::ZERO
        },
        recipe: None,
    },
    EquipmentDefinition {
        item_id: "knife",
        display_name: "Faca",
        slot: EquipmentSlot::MainHand,
        tier: 1,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            physical_attack: 6,
            crit_chance_pct: 4,
            ..GearStats::ZERO
        },
        recipe: None,
    },
    EquipmentDefinition {
        item_id: "umbrella",
        display_name: "Guarda-Chuva",
        slot: EquipmentSlot::MainHand,
        tier: 2,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            physical_attack: 8,
            defense: 4,
            accuracy_bonus: 4,
            ..GearStats::ZERO
        },
        recipe: None,
    },
    EquipmentDefinition {
        item_id: "bat",
        display_name: "Taco",
        slot: EquipmentSlot::MainHand,
        tier: 2,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            physical_attack: 14,
            ..GearStats::ZERO
        },
        recipe: None,
    },
    EquipmentDefinition {
        item_id: "spear",
        display_name: "Lança",
        slot: EquipmentSlot::MainHand,
        tier: 3,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            physical_attack: 16,
            accuracy_bonus: 5,
            crit_chance_pct: 4,
            ..GearStats::ZERO
        },
        recipe: None,
    },
    EquipmentDefinition {
        item_id: "scorpion_fang",
        display_name: "Presa de Escorpião",
        slot: EquipmentSlot::MainHand,
        tier: 3,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            physical_attack: 15,
            crit_chance_pct: 6,
            ..GearStats::ZERO
        },
        recipe: None,
    },
    EquipmentDefinition {
        item_id: "katana",
        display_name: "Katana",
        slot: EquipmentSlot::MainHand,
        tier: 4,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            physical_attack: 20,
            ether_attack: 8,
            crit_chance_pct: 8,
            ..GearStats::ZERO
        },
        recipe: None,
    },
    EquipmentDefinition {
        item_id: "ethria_katana",
        display_name: "Katana de Ethria",
        slot: EquipmentSlot::MainHand,
        tier: 5,
        style: Some(CombatStyle::Ether),
        base_stats: GearStats {
            physical_attack: 22,
            ether_attack: 30,
            accuracy_bonus: 8,
            crit_chance_pct: 10,
            ..GearStats::ZERO
        },
        recipe: None,
    },
    // --- MainHand Melee (3) ---
    EquipmentDefinition {
        item_id: "bronze_sword",
        display_name: "Espada de Bronze",
        slot: EquipmentSlot::MainHand,
        tier: 2,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            physical_attack: 16,
            accuracy_bonus: 4,
            crit_chance_pct: 4,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 15,
            base_xp: 90,
            base_mastery_xp: 60,
            inputs: &[
                ItemStackSpec::new("bronze_bar", 3),
                ItemStackSpec::new("tool_handle", 1),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "steel_greatsword",
        display_name: "Montante de Aço",
        slot: EquipmentSlot::MainHand,
        tier: 4,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            physical_attack: 30,
            defense: 4,
            crit_chance_pct: 7,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 50,
            base_xp: 260,
            base_mastery_xp: 140,
            inputs: &[
                ItemStackSpec::new("steel_bar", 4),
                ItemStackSpec::new("hardwood_plank", 1),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "ethereal_blade",
        display_name: "Lâmina Etérea",
        slot: EquipmentSlot::MainHand,
        tier: 5,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            physical_attack: 44,
            ether_attack: 12,
            accuracy_bonus: 8,
            crit_chance_pct: 10,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 80,
            base_xp: 520,
            base_mastery_xp: 240,
            inputs: &[
                ItemStackSpec::new("ethereal_ingot", 3),
                ItemStackSpec::new("ether_sinew", 2),
                ItemStackSpec::new("ether_dust", 2),
            ],
        }),
    },
    // --- MainHand Ranged (3) ---
    EquipmentDefinition {
        item_id: "oak_shortbow",
        display_name: "Arco Curto de Carvalho",
        slot: EquipmentSlot::MainHand,
        tier: 2,
        style: Some(CombatStyle::Ranged),
        base_stats: GearStats {
            ranged_attack: 15,
            accuracy_bonus: 8,
            crit_chance_pct: 5,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 20,
            base_xp: 110,
            base_mastery_xp: 70,
            inputs: &[
                ItemStackSpec::new("oak_log", 3),
                ItemStackSpec::new("treated_leather", 1),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "willow_longbow",
        display_name: "Arco Longo de Salgueiro",
        slot: EquipmentSlot::MainHand,
        tier: 3,
        style: Some(CombatStyle::Ranged),
        base_stats: GearStats {
            ranged_attack: 28,
            accuracy_bonus: 12,
            crit_chance_pct: 8,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 45,
            base_xp: 250,
            base_mastery_xp: 135,
            inputs: &[
                ItemStackSpec::new("swamp_willow_log", 3),
                ItemStackSpec::new("hardwood_plank", 1),
                ItemStackSpec::new("treated_leather", 1),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "ethereal_bow",
        display_name: "Arco Etéreo",
        slot: EquipmentSlot::MainHand,
        tier: 5,
        style: Some(CombatStyle::Ranged),
        base_stats: GearStats {
            ranged_attack: 42,
            accuracy_bonus: 16,
            crit_chance_pct: 12,
            ether_bonus: 15,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 75,
            base_xp: 500,
            base_mastery_xp: 230,
            inputs: &[
                ItemStackSpec::new("ether_wood_log", 3),
                ItemStackSpec::new("ether_sinew", 2),
                ItemStackSpec::new("stardust", 3),
            ],
        }),
    },
    // --- MainHand Ether (3) ---
    EquipmentDefinition {
        item_id: "oak_staff",
        display_name: "Cajado de Carvalho",
        slot: EquipmentSlot::MainHand,
        tier: 2,
        style: Some(CombatStyle::Ether),
        base_stats: GearStats {
            ether_attack: 16,
            ether_bonus: 20,
            ether_regen_bonus: 2,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 20,
            base_xp: 110,
            base_mastery_xp: 70,
            inputs: &[
                ItemStackSpec::new("oak_log", 2),
                ItemStackSpec::new("sunleaf_herb", 2),
                ItemStackSpec::new("stardust", 1),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "frost_wand",
        display_name: "Varinha Glacial",
        slot: EquipmentSlot::MainHand,
        tier: 4,
        style: Some(CombatStyle::Ether),
        base_stats: GearStats {
            ether_attack: 30,
            ether_bonus: 35,
            accuracy_bonus: 6,
            ether_regen_bonus: 3,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 55,
            base_xp: 310,
            base_mastery_xp: 160,
            inputs: &[
                ItemStackSpec::new("hardwood_plank", 2),
                ItemStackSpec::new("frost_lotus", 2),
                ItemStackSpec::new("ether_dust", 2),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "ethereal_staff",
        display_name: "Cajado Etéreo",
        slot: EquipmentSlot::MainHand,
        tier: 5,
        style: Some(CombatStyle::Ether),
        base_stats: GearStats {
            ether_attack: 46,
            ether_bonus: 60,
            accuracy_bonus: 8,
            crit_chance_pct: 8,
            ether_regen_bonus: 5,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 80,
            base_xp: 540,
            base_mastery_xp: 250,
            inputs: &[
                ItemStackSpec::new("ether_wood_log", 2),
                ItemStackSpec::new("ethereal_ingot", 2),
                ItemStackSpec::new("ether_blossom", 2),
            ],
        }),
    },
    // --- OffHand (5) ---
    EquipmentDefinition {
        item_id: "copper_buckler",
        display_name: "Broquel de Cobre",
        slot: EquipmentSlot::OffHand,
        tier: 1,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            defense: 8,
            damage_reduction_pct: 3,
            resistance_bonus: 25,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 1,
            base_xp: 48,
            base_mastery_xp: 38,
            inputs: &[
                ItemStackSpec::new("copper_bar", 2),
                ItemStackSpec::new("plank", 1),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "iron_kite_shield",
        display_name: "Escudo de Ferro",
        slot: EquipmentSlot::OffHand,
        tier: 3,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            defense: 18,
            damage_reduction_pct: 6,
            resistance_bonus: 60,
            vitality_bonus: 15,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 30,
            base_xp: 160,
            base_mastery_xp: 95,
            inputs: &[
                ItemStackSpec::new("iron_bar", 3),
                ItemStackSpec::new("hardwood_plank", 1),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "ethereal_aegis",
        display_name: "Égide Etérea",
        slot: EquipmentSlot::OffHand,
        tier: 5,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            defense: 30,
            damage_reduction_pct: 11,
            resistance_bonus: 110,
            vitality_bonus: 35,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 80,
            base_xp: 480,
            base_mastery_xp: 220,
            inputs: &[
                ItemStackSpec::new("ethereal_ingot", 2),
                ItemStackSpec::new("steel_bar", 2),
                ItemStackSpec::new("stardust", 3),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "hunter_quiver",
        display_name: "Aljava de Couro Tratado",
        slot: EquipmentSlot::OffHand,
        tier: 3,
        style: Some(CombatStyle::Ranged),
        base_stats: GearStats {
            ranged_attack: 12,
            accuracy_bonus: 10,
            crit_chance_pct: 6,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 30,
            base_xp: 150,
            base_mastery_xp: 90,
            inputs: &[
                ItemStackSpec::new("treated_leather", 2),
                ItemStackSpec::new("bone", 2),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "astral_focus",
        display_name: "Foco Astral",
        slot: EquipmentSlot::OffHand,
        tier: 4,
        style: Some(CombatStyle::Ether),
        base_stats: GearStats {
            ether_attack: 16,
            ether_bonus: 45,
            ether_regen_bonus: 4,
            crit_chance_pct: 5,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 55,
            base_xp: 290,
            base_mastery_xp: 150,
            inputs: &[
                ItemStackSpec::new("silver_bar", 2),
                ItemStackSpec::new("stardust", 3),
                ItemStackSpec::new("ether_dust", 2),
            ],
        }),
    },
    // --- Set Cobre (T1) ---
    EquipmentDefinition {
        item_id: "copper_helmet",
        display_name: "Elmo de Cobre",
        slot: EquipmentSlot::Head,
        tier: 1,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            defense: 6,
            damage_reduction_pct: 2,
            resistance_bonus: 20,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 1,
            base_xp: 45,
            base_mastery_xp: 36,
            inputs: &[ItemStackSpec::new("copper_bar", 2)],
        }),
    },
    EquipmentDefinition {
        item_id: "copper_chestplate",
        display_name: "Peitoral de Cobre",
        slot: EquipmentSlot::Chest,
        tier: 1,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            defense: 10,
            damage_reduction_pct: 3,
            resistance_bonus: 35,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 5,
            base_xp: 65,
            base_mastery_xp: 45,
            inputs: &[ItemStackSpec::new("copper_bar", 4)],
        }),
    },
    EquipmentDefinition {
        item_id: "copper_greaves",
        display_name: "Grevas de Cobre",
        slot: EquipmentSlot::Legs,
        tier: 1,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            defense: 8,
            damage_reduction_pct: 2,
            resistance_bonus: 25,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 3,
            base_xp: 55,
            base_mastery_xp: 40,
            inputs: &[ItemStackSpec::new("copper_bar", 3)],
        }),
    },
    EquipmentDefinition {
        item_id: "copper_boots",
        display_name: "Botas de Cobre",
        slot: EquipmentSlot::Boots,
        tier: 1,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            defense: 5,
            resistance_bonus: 15,
            accuracy_bonus: 2,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 1,
            base_xp: 42,
            base_mastery_xp: 34,
            inputs: &[ItemStackSpec::new("copper_bar", 2)],
        }),
    },
    // --- Set Couro (T2-T3, Ranged) ---
    EquipmentDefinition {
        item_id: "leather_hood",
        display_name: "Capuz de Couro",
        slot: EquipmentSlot::Head,
        tier: 2,
        style: Some(CombatStyle::Ranged),
        base_stats: GearStats {
            ranged_attack: 5,
            defense: 7,
            accuracy_bonus: 4,
            crit_chance_pct: 3,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 22,
            base_xp: 105,
            base_mastery_xp: 68,
            inputs: &[
                ItemStackSpec::new("treated_leather", 2),
                ItemStackSpec::new("raw_hide", 1),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "leather_jerkin",
        display_name: "Colete de Couro Tratado",
        slot: EquipmentSlot::Chest,
        tier: 3,
        style: Some(CombatStyle::Ranged),
        base_stats: GearStats {
            ranged_attack: 8,
            defense: 12,
            damage_reduction_pct: 4,
            resistance_bonus: 45,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 28,
            base_xp: 145,
            base_mastery_xp: 88,
            inputs: &[
                ItemStackSpec::new("treated_leather", 3),
                ItemStackSpec::new("marsh_moss", 1),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "leather_trousers",
        display_name: "Calças de Couro",
        slot: EquipmentSlot::Legs,
        tier: 3,
        style: Some(CombatStyle::Ranged),
        base_stats: GearStats {
            ranged_attack: 6,
            defense: 10,
            accuracy_bonus: 4,
            resistance_bonus: 35,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 25,
            base_xp: 125,
            base_mastery_xp: 78,
            inputs: &[
                ItemStackSpec::new("treated_leather", 2),
                ItemStackSpec::new("raw_hide", 2),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "leather_boots",
        display_name: "Botas de Couro",
        slot: EquipmentSlot::Boots,
        tier: 2,
        style: Some(CombatStyle::Ranged),
        base_stats: GearStats {
            defense: 7,
            accuracy_bonus: 6,
            crit_chance_pct: 3,
            resistance_bonus: 20,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 20,
            base_xp: 95,
            base_mastery_xp: 62,
            inputs: &[ItemStackSpec::new("treated_leather", 2)],
        }),
    },
    // --- Set Aço (T4, Melee) ---
    EquipmentDefinition {
        item_id: "steel_helmet",
        display_name: "Elmo de Aço",
        slot: EquipmentSlot::Head,
        tier: 4,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            defense: 16,
            damage_reduction_pct: 5,
            resistance_bonus: 60,
            vitality_bonus: 15,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 50,
            base_xp: 220,
            base_mastery_xp: 120,
            inputs: &[
                ItemStackSpec::new("steel_bar", 2),
                ItemStackSpec::new("treated_leather", 1),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "steel_chestplate",
        display_name: "Peitoral de Aço",
        slot: EquipmentSlot::Chest,
        tier: 4,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            defense: 26,
            damage_reduction_pct: 8,
            resistance_bonus: 100,
            vitality_bonus: 30,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 55,
            base_xp: 310,
            base_mastery_xp: 165,
            inputs: &[
                ItemStackSpec::new("steel_bar", 4),
                ItemStackSpec::new("thick_pelt", 1),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "steel_greaves",
        display_name: "Grevas de Aço",
        slot: EquipmentSlot::Legs,
        tier: 4,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            defense: 20,
            damage_reduction_pct: 6,
            resistance_bonus: 80,
            vitality_bonus: 20,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 52,
            base_xp: 260,
            base_mastery_xp: 140,
            inputs: &[
                ItemStackSpec::new("steel_bar", 3),
                ItemStackSpec::new("treated_leather", 1),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "steel_boots",
        display_name: "Botas de Aço",
        slot: EquipmentSlot::Boots,
        tier: 4,
        style: Some(CombatStyle::Melee),
        base_stats: GearStats {
            defense: 14,
            damage_reduction_pct: 4,
            resistance_bonus: 50,
            accuracy_bonus: 3,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 50,
            base_xp: 210,
            base_mastery_xp: 115,
            inputs: &[
                ItemStackSpec::new("steel_bar", 2),
                ItemStackSpec::new("thick_pelt", 1),
            ],
        }),
    },
    // --- Set Etéreo (T5, Ether) ---
    EquipmentDefinition {
        item_id: "ethereal_circlet",
        display_name: "Diadema Etéreo",
        slot: EquipmentSlot::Head,
        tier: 5,
        style: Some(CombatStyle::Ether),
        base_stats: GearStats {
            ether_attack: 16,
            defense: 16,
            damage_reduction_pct: 5,
            ether_bonus: 45,
            ether_regen_bonus: 2,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 75,
            base_xp: 420,
            base_mastery_xp: 200,
            inputs: &[
                ItemStackSpec::new("ethereal_ingot", 2),
                ItemStackSpec::new("ether_blossom", 2),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "ethereal_robe",
        display_name: "Manto Etéreo",
        slot: EquipmentSlot::Chest,
        tier: 5,
        style: Some(CombatStyle::Ether),
        base_stats: GearStats {
            ether_attack: 22,
            defense: 24,
            damage_reduction_pct: 8,
            resistance_bonus: 95,
            ether_bonus: 70,
            ether_regen_bonus: 3,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 80,
            base_xp: 520,
            base_mastery_xp: 240,
            inputs: &[
                ItemStackSpec::new("ethereal_ingot", 2),
                ItemStackSpec::new("ether_sinew", 2),
                ItemStackSpec::new("ether_dust", 3),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "ethereal_leggings",
        display_name: "Perneiras Etéreas",
        slot: EquipmentSlot::Legs,
        tier: 5,
        style: Some(CombatStyle::Ether),
        base_stats: GearStats {
            ether_attack: 18,
            defense: 20,
            damage_reduction_pct: 6,
            resistance_bonus: 75,
            ether_bonus: 50,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 78,
            base_xp: 460,
            base_mastery_xp: 215,
            inputs: &[
                ItemStackSpec::new("ethereal_ingot", 2),
                ItemStackSpec::new("ether_sinew", 1),
                ItemStackSpec::new("stardust", 3),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "ethereal_boots",
        display_name: "Botas Etéreas",
        slot: EquipmentSlot::Boots,
        tier: 5,
        style: Some(CombatStyle::Ether),
        base_stats: GearStats {
            ether_attack: 12,
            defense: 15,
            accuracy_bonus: 8,
            crit_chance_pct: 5,
            ether_bonus: 35,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 75,
            base_xp: 400,
            base_mastery_xp: 190,
            inputs: &[
                ItemStackSpec::new("ethereal_ingot", 1),
                ItemStackSpec::new("ether_sinew", 2),
                ItemStackSpec::new("ether_dust", 2),
            ],
        }),
    },
    // --- Ring (4) ---
    EquipmentDefinition {
        item_id: "copper_ring",
        display_name: "Anel de Cobre",
        slot: EquipmentSlot::Ring,
        tier: 1,
        style: None,
        base_stats: GearStats {
            physical_attack: 3,
            ranged_attack: 3,
            resistance_bonus: 20,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 10,
            base_xp: 55,
            base_mastery_xp: 42,
            inputs: &[ItemStackSpec::new("copper_bar", 2)],
        }),
    },
    EquipmentDefinition {
        item_id: "silver_ring",
        display_name: "Anel de Prata",
        slot: EquipmentSlot::Ring,
        tier: 3,
        style: None,
        base_stats: GearStats {
            ether_attack: 8,
            accuracy_bonus: 6,
            ether_bonus: 25,
            ether_regen_bonus: 1,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 40,
            base_xp: 165,
            base_mastery_xp: 98,
            inputs: &[
                ItemStackSpec::new("silver_bar", 2),
                ItemStackSpec::new("stardust", 1),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "gold_signet",
        display_name: "Sinete de Ouro",
        slot: EquipmentSlot::Ring,
        tier: 4,
        style: None,
        base_stats: GearStats {
            physical_attack: 12,
            ranged_attack: 12,
            crit_chance_pct: 6,
            accuracy_bonus: 6,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::Smithing,
            required_level: 65,
            base_xp: 340,
            base_mastery_xp: 175,
            inputs: &[
                ItemStackSpec::new("gold_bar", 2),
                ItemStackSpec::new("stardust", 2),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "ethereal_band",
        display_name: "Aliança Etérea",
        slot: EquipmentSlot::Ring,
        tier: 5,
        style: Some(CombatStyle::Ether),
        base_stats: GearStats {
            physical_attack: 14,
            ranged_attack: 14,
            ether_attack: 18,
            crit_chance_pct: 8,
            ether_bonus: 40,
            ether_regen_bonus: 3,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 80,
            base_xp: 490,
            base_mastery_xp: 225,
            inputs: &[
                ItemStackSpec::new("ethereal_ingot", 1),
                ItemStackSpec::new("gold_bar", 1),
                ItemStackSpec::new("ether_dust", 3),
            ],
        }),
    },
    // --- Amulet (4) ---
    EquipmentDefinition {
        item_id: "bone_amulet",
        display_name: "Amuleto de Osso",
        slot: EquipmentSlot::Amulet,
        tier: 1,
        style: None,
        base_stats: GearStats {
            resistance_bonus: 30,
            vitality_bonus: 15,
            defense: 3,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 10,
            base_xp: 58,
            base_mastery_xp: 44,
            inputs: &[
                ItemStackSpec::new("bone", 3),
                ItemStackSpec::new("raw_hide", 1),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "sunleaf_talisman",
        display_name: "Talismã de Folha Solar",
        slot: EquipmentSlot::Amulet,
        tier: 2,
        style: None,
        base_stats: GearStats {
            resistance_bonus: 55,
            vitality_bonus: 25,
            ether_regen_bonus: 2,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 25,
            base_xp: 120,
            base_mastery_xp: 75,
            inputs: &[
                ItemStackSpec::new("sunleaf_herb", 3),
                ItemStackSpec::new("bronze_bar", 1),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "frost_pendant",
        display_name: "Pingente Glacial",
        slot: EquipmentSlot::Amulet,
        tier: 4,
        style: None,
        base_stats: GearStats {
            defense: 10,
            damage_reduction_pct: 5,
            resistance_bonus: 90,
            vitality_bonus: 35,
            ether_bonus: 30,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 55,
            base_xp: 300,
            base_mastery_xp: 155,
            inputs: &[
                ItemStackSpec::new("frost_lotus", 2),
                ItemStackSpec::new("silver_bar", 2),
                ItemStackSpec::new("stardust", 2),
            ],
        }),
    },
    EquipmentDefinition {
        item_id: "astral_amulet",
        display_name: "Amuleto Astral",
        slot: EquipmentSlot::Amulet,
        tier: 5,
        style: Some(CombatStyle::Ether),
        base_stats: GearStats {
            defense: 12,
            damage_reduction_pct: 6,
            resistance_bonus: 120,
            vitality_bonus: 45,
            ether_bonus: 55,
            ether_regen_bonus: 4,
            ..GearStats::ZERO
        },
        recipe: Some(EquipmentRecipe {
            profession: ProfessionKind::AlchemyCrafting,
            required_level: 78,
            base_xp: 480,
            base_mastery_xp: 220,
            inputs: &[
                ItemStackSpec::new("ethereal_ingot", 1),
                ItemStackSpec::new("ether_blossom", 2),
                ItemStackSpec::new("stardust", 4),
            ],
        }),
    },
    // --- Slayer Environmental Protection (4) ---
    EquipmentDefinition {
        item_id: "slayer_miasma_mask",
        display_name: "Máscara Anti-Miasma",
        slot: EquipmentSlot::Head,
        tier: 2,
        style: None,
        base_stats: GearStats {
            defense: 12,
            damage_reduction_pct: 3,
            resistance_bonus: 45,
            ..GearStats::ZERO
        },
        recipe: None,
    },
    EquipmentDefinition {
        item_id: "slayer_desert_veil",
        display_name: "Véu do Deserto",
        slot: EquipmentSlot::Amulet,
        tier: 3,
        style: None,
        base_stats: GearStats {
            defense: 10,
            resistance_bonus: 60,
            ether_bonus: 25,
            ether_regen_bonus: 2,
            ..GearStats::ZERO
        },
        recipe: None,
    },
    EquipmentDefinition {
        item_id: "slayer_frost_cloak",
        display_name: "Manto Contra-Gelo",
        slot: EquipmentSlot::Chest,
        tier: 4,
        style: None,
        base_stats: GearStats {
            defense: 22,
            damage_reduction_pct: 6,
            resistance_bonus: 105,
            vitality_bonus: 30,
            ..GearStats::ZERO
        },
        recipe: None,
    },
    EquipmentDefinition {
        item_id: "slayer_ether_lantern",
        display_name: "Lanterna Etérea",
        slot: EquipmentSlot::OffHand,
        tier: 5,
        style: Some(CombatStyle::Ether),
        base_stats: GearStats {
            ether_attack: 18,
            defense: 16,
            ether_bonus: 55,
            accuracy_bonus: 8,
            ether_regen_bonus: 4,
            ..GearStats::ZERO
        },
        recipe: None,
    },
];

pub fn get_equipment(item_id: &str) -> Option<&'static EquipmentDefinition> {
    ALL_EQUIPMENT.iter().find(|e| e.item_id == item_id)
}

pub fn find_equipment(query: &str) -> Option<&'static EquipmentDefinition> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(exact) = get_equipment(trimmed) {
        return Some(exact);
    }
    let norm = clear_string(trimmed);
    ALL_EQUIPMENT
        .iter()
        .find(|e| clear_string(e.item_id) == norm || clear_string(e.display_name) == norm)
        .or_else(|| {
            ALL_EQUIPMENT.iter().find(|e| {
                clear_string(e.display_name).contains(&norm)
                    || clear_string(e.item_id).contains(&norm)
            })
        })
}

pub fn equipment_for_slot(slot: EquipmentSlot) -> Vec<&'static EquipmentDefinition> {
    ALL_EQUIPMENT.iter().filter(|e| e.slot == slot).collect()
}

pub fn forgeable_equipment(
    slot_filter: Option<EquipmentSlot>,
) -> Vec<&'static EquipmentDefinition> {
    ALL_EQUIPMENT
        .iter()
        .filter(|e| e.recipe.is_some() && slot_filter.is_none_or(|s| e.slot == s))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefineCost {
    pub orbs: i64,
    pub materials: &'static [ItemStackSpec],
}

pub const fn refine_cost(tier: u8, target_level: u8) -> Option<RefineCost> {
    if target_level == 0 || target_level > MAX_REFINE_LEVEL {
        return None;
    }
    let clamped_tier = if tier <= 1 {
        1
    } else if tier >= 5 {
        5
    } else {
        tier
    };

    let orbs: i64 = match (clamped_tier, target_level) {
        (1, 1) => 60,
        (1, 2) => 120,
        (1, 3) => 220,
        (1, 4) => 360,
        (1, 5) => 550,
        (2, 1) => 120,
        (2, 2) => 240,
        (2, 3) => 420,
        (2, 4) => 680,
        (2, 5) => 1000,
        (3, 1) => 250,
        (3, 2) => 480,
        (3, 3) => 800,
        (3, 4) => 1250,
        (3, 5) => 1850,
        (4, 1) => 450,
        (4, 2) => 850,
        (4, 3) => 1400,
        (4, 4) => 2100,
        (4, 5) => 3000,
        (5, 1) => 800,
        (5, 2) => 1500,
        (5, 3) => 2400,
        (5, 4) => 3600,
        (5, 5) => 5200,
        _ => return None,
    };

    const T1_L1: &[ItemStackSpec] = &[ItemStackSpec::new("copper_bar", 1)];
    const T1_L2: &[ItemStackSpec] = &[ItemStackSpec::new("copper_bar", 2)];
    const T1_L3: &[ItemStackSpec] = &[ItemStackSpec::new("copper_bar", 3)];
    const T1_L4: &[ItemStackSpec] = &[
        ItemStackSpec::new("copper_bar", 3),
        ItemStackSpec::new("stardust", 1),
    ];
    const T1_L5: &[ItemStackSpec] = &[
        ItemStackSpec::new("copper_bar", 4),
        ItemStackSpec::new("stardust", 2),
        ItemStackSpec::new("ether_dust", 1),
    ];

    const T2_L1: &[ItemStackSpec] = &[ItemStackSpec::new("bronze_bar", 1)];
    const T2_L2: &[ItemStackSpec] = &[ItemStackSpec::new("bronze_bar", 2)];
    const T2_L3: &[ItemStackSpec] = &[ItemStackSpec::new("bronze_bar", 3)];
    const T2_L4: &[ItemStackSpec] = &[
        ItemStackSpec::new("bronze_bar", 3),
        ItemStackSpec::new("stardust", 2),
    ];
    const T2_L5: &[ItemStackSpec] = &[
        ItemStackSpec::new("bronze_bar", 4),
        ItemStackSpec::new("stardust", 2),
        ItemStackSpec::new("ether_dust", 1),
    ];

    const T3_L1: &[ItemStackSpec] = &[ItemStackSpec::new("iron_bar", 1)];
    const T3_L2: &[ItemStackSpec] = &[ItemStackSpec::new("iron_bar", 2)];
    const T3_L3: &[ItemStackSpec] = &[ItemStackSpec::new("iron_bar", 3)];
    const T3_L4: &[ItemStackSpec] = &[
        ItemStackSpec::new("iron_bar", 3),
        ItemStackSpec::new("stardust", 2),
    ];
    const T3_L5: &[ItemStackSpec] = &[
        ItemStackSpec::new("iron_bar", 4),
        ItemStackSpec::new("stardust", 3),
        ItemStackSpec::new("ether_dust", 2),
    ];

    const T4_L1: &[ItemStackSpec] = &[ItemStackSpec::new("steel_bar", 1)];
    const T4_L2: &[ItemStackSpec] = &[ItemStackSpec::new("steel_bar", 2)];
    const T4_L3: &[ItemStackSpec] = &[ItemStackSpec::new("steel_bar", 3)];
    const T4_L4: &[ItemStackSpec] = &[
        ItemStackSpec::new("steel_bar", 3),
        ItemStackSpec::new("stardust", 3),
    ];
    const T4_L5: &[ItemStackSpec] = &[
        ItemStackSpec::new("steel_bar", 4),
        ItemStackSpec::new("stardust", 3),
        ItemStackSpec::new("ether_dust", 2),
    ];

    const T5_L1: &[ItemStackSpec] = &[ItemStackSpec::new("ethereal_ingot", 1)];
    const T5_L2: &[ItemStackSpec] = &[ItemStackSpec::new("ethereal_ingot", 2)];
    const T5_L3: &[ItemStackSpec] = &[
        ItemStackSpec::new("ethereal_ingot", 2),
        ItemStackSpec::new("stardust", 2),
    ];
    const T5_L4: &[ItemStackSpec] = &[
        ItemStackSpec::new("ethereal_ingot", 3),
        ItemStackSpec::new("stardust", 3),
        ItemStackSpec::new("ether_dust", 1),
    ];
    const T5_L5: &[ItemStackSpec] = &[
        ItemStackSpec::new("ethereal_ingot", 4),
        ItemStackSpec::new("stardust", 4),
        ItemStackSpec::new("ether_dust", 3),
    ];

    let materials: &'static [ItemStackSpec] = match (clamped_tier, target_level) {
        (1, 1) => T1_L1,
        (1, 2) => T1_L2,
        (1, 3) => T1_L3,
        (1, 4) => T1_L4,
        (1, 5) => T1_L5,
        (2, 1) => T2_L1,
        (2, 2) => T2_L2,
        (2, 3) => T2_L3,
        (2, 4) => T2_L4,
        (2, 5) => T2_L5,
        (3, 1) => T3_L1,
        (3, 2) => T3_L2,
        (3, 3) => T3_L3,
        (3, 4) => T3_L4,
        (3, 5) => T3_L5,
        (4, 1) => T4_L1,
        (4, 2) => T4_L2,
        (4, 3) => T4_L3,
        (4, 4) => T4_L4,
        (4, 5) => T4_L5,
        (5, 1) => T5_L1,
        (5, 2) => T5_L2,
        (5, 3) => T5_L3,
        (5, 4) => T5_L4,
        (5, 5) => T5_L5,
        _ => return None,
    };

    Some(RefineCost { orbs, materials })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquippedGear {
    pub item_id: String,
    #[serde(default)]
    pub refine_level: u8,
    #[serde(default)]
    pub enchantment: Option<EnchantmentKind>,
}

impl EquippedGear {
    pub fn new_base(item_id: impl Into<String>) -> Self {
        Self {
            item_id: item_id.into(),
            refine_level: 0,
            enchantment: None,
        }
    }

    pub const fn is_upgraded(&self) -> bool {
        self.refine_level > 0 || self.enchantment.is_some()
    }

    pub fn definition(&self) -> Option<&'static EquipmentDefinition> {
        get_equipment(&self.item_id)
    }

    pub fn effective_stats(&self) -> GearStats {
        let base = self
            .definition()
            .map(|d| d.base_stats)
            .unwrap_or(GearStats::ZERO);
        let refined = base.scale_by_refine(self.refine_level);
        match self.enchantment {
            Some(ench) => refined.add(ench.bonus_stats()),
            None => refined,
        }
    }

    pub fn display_label(&self) -> String {
        let name = self
            .definition()
            .map(|d| d.display_name)
            .unwrap_or(&self.item_id);
        let refine_suffix = if self.refine_level > 0 {
            format!(" +{}", self.refine_level)
        } else {
            String::new()
        };
        let enchant_suffix = match self.enchantment {
            Some(e) => format!(" [{} {}]", e.emoji(), e.display_name()),
            None => String::new(),
        };
        format!("{name}{refine_suffix}{enchant_suffix}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EquippedItem {
    Standard(EquippedGear),
    Relic(RelicInstance),
}

impl EquippedItem {
    pub fn slot(&self) -> Option<EquipmentSlot> {
        match self {
            Self::Standard(gear) => gear.definition().map(|d| d.slot),
            Self::Relic(relic) => Some(relic.slot),
        }
    }

    pub fn effective_stats(&self) -> GearStats {
        match self {
            Self::Standard(gear) => gear.effective_stats(),
            Self::Relic(relic) => relic.stats,
        }
    }

    pub fn display_label(&self) -> String {
        match self {
            Self::Standard(gear) => gear.display_label(),
            Self::Relic(relic) => format!("🌟 {} ({})", relic.display_name, relic.rarity),
        }
    }

    pub const fn relic_passive(&self) -> Option<RelicPassive> {
        match self {
            Self::Standard(_) => None,
            Self::Relic(relic) => relic.passive,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EquipmentLoadout {
    #[serde(default)]
    pub main_hand: Option<EquippedItem>,
    #[serde(default)]
    pub off_hand: Option<EquippedItem>,
    #[serde(default)]
    pub head: Option<EquippedItem>,
    #[serde(default)]
    pub chest: Option<EquippedItem>,
    #[serde(default)]
    pub legs: Option<EquippedItem>,
    #[serde(default)]
    pub boots: Option<EquippedItem>,
    #[serde(default)]
    pub ring: Option<EquippedItem>,
    #[serde(default)]
    pub amulet: Option<EquippedItem>,
}

impl EquipmentLoadout {
    pub fn slot(&self, slot: EquipmentSlot) -> Option<&EquippedItem> {
        match slot {
            EquipmentSlot::MainHand => self.main_hand.as_ref(),
            EquipmentSlot::OffHand => self.off_hand.as_ref(),
            EquipmentSlot::Head => self.head.as_ref(),
            EquipmentSlot::Chest => self.chest.as_ref(),
            EquipmentSlot::Legs => self.legs.as_ref(),
            EquipmentSlot::Boots => self.boots.as_ref(),
            EquipmentSlot::Ring => self.ring.as_ref(),
            EquipmentSlot::Amulet => self.amulet.as_ref(),
        }
    }

    pub fn slot_mut(&mut self, slot: EquipmentSlot) -> &mut Option<EquippedItem> {
        match slot {
            EquipmentSlot::MainHand => &mut self.main_hand,
            EquipmentSlot::OffHand => &mut self.off_hand,
            EquipmentSlot::Head => &mut self.head,
            EquipmentSlot::Chest => &mut self.chest,
            EquipmentSlot::Legs => &mut self.legs,
            EquipmentSlot::Boots => &mut self.boots,
            EquipmentSlot::Ring => &mut self.ring,
            EquipmentSlot::Amulet => &mut self.amulet,
        }
    }

    pub fn equipped_count(&self) -> usize {
        EquipmentSlot::ALL
            .iter()
            .filter(|slot| self.slot(**slot).is_some())
            .count()
    }

    pub fn total_stats(&self) -> GearStats {
        let mut total = GearStats::ZERO;
        for slot in EquipmentSlot::ALL {
            if let Some(item) = self.slot(slot) {
                total = total.add(item.effective_stats());
            }
        }
        total.clamped_totals()
    }

    pub fn active_combat_style(&self) -> CombatStyle {
        if let Some(main) = &self.main_hand {
            match main {
                EquippedItem::Standard(g) => {
                    if let Some(style) = g.definition().and_then(|d| d.style) {
                        return style;
                    }
                }
                EquippedItem::Relic(r) => {
                    let s = r.stats;
                    if s.ether_attack >= s.physical_attack && s.ether_attack >= s.ranged_attack {
                        return CombatStyle::Ether;
                    } else if s.ranged_attack > s.physical_attack {
                        return CombatStyle::Ranged;
                    }
                    return CombatStyle::Melee;
                }
            }
        }

        if let Some(EquippedItem::Standard(g)) = &self.off_hand {
            if let Some(style) = g.definition().and_then(|d| d.style) {
                return style;
            }
        }

        let mut melee_votes = 0usize;
        let mut ranged_votes = 0usize;
        let mut ether_votes = 0usize;
        for slot in [
            EquipmentSlot::Head,
            EquipmentSlot::Chest,
            EquipmentSlot::Legs,
            EquipmentSlot::Boots,
            EquipmentSlot::Ring,
            EquipmentSlot::Amulet,
        ] {
            if let Some(EquippedItem::Standard(g)) = self.slot(slot) {
                match g.definition().and_then(|d| d.style) {
                    Some(CombatStyle::Melee) => melee_votes += 1,
                    Some(CombatStyle::Ranged) => ranged_votes += 1,
                    Some(CombatStyle::Ether) => ether_votes += 1,
                    None => {}
                }
            }
        }

        if ether_votes > melee_votes && ether_votes >= ranged_votes {
            CombatStyle::Ether
        } else if ranged_votes > melee_votes && ranged_votes > ether_votes {
            CombatStyle::Ranged
        } else {
            CombatStyle::Melee
        }
    }

    pub fn active_relic_passives(&self) -> Vec<RelicPassive> {
        EquipmentSlot::ALL
            .iter()
            .filter_map(|slot| self.slot(*slot).and_then(|item| item.relic_passive()))
            .collect()
    }

    pub fn anomaly_protections(&self) -> Vec<crate::combat_v2::BattleAnomaly> {
        let mut out = Vec::new();
        for slot in EquipmentSlot::ALL {
            if let Some(EquippedItem::Standard(gear)) = self.slot(slot) {
                if let Some(anomaly) =
                    crate::combat_v2::BattleAnomaly::anomaly_for_protection_item(&gear.item_id)
                {
                    if !out.contains(&anomaly) {
                        out.push(anomaly);
                    }
                }
            }
        }
        out
    }

    pub fn protects_against(&self, anomaly: crate::combat_v2::BattleAnomaly) -> bool {
        self.anomaly_protections().contains(&anomaly)
    }

    pub fn preview_equip_delta(
        &self,
        slot: EquipmentSlot,
        candidate: &EquippedItem,
    ) -> EquipmentDelta {
        let before = self.total_stats();
        let mut simulated = self.clone();
        *simulated.slot_mut(slot) = Some(candidate.clone());
        let after = simulated.total_stats();
        EquipmentDelta::compute(before, after)
    }

    pub fn preview_unequip_delta(&self, slot: EquipmentSlot) -> EquipmentDelta {
        let before = self.total_stats();
        let mut simulated = self.clone();
        *simulated.slot_mut(slot) = None;
        let after = simulated.total_stats();
        EquipmentDelta::compute(before, after)
    }

    pub fn equip(
        &mut self,
        slot: EquipmentSlot,
        item: EquippedItem,
    ) -> (Option<EquippedItem>, EquipmentDelta) {
        let before = self.total_stats();
        let previous = self.slot_mut(slot).replace(item);
        let after = self.total_stats();
        (previous, EquipmentDelta::compute(before, after))
    }

    pub fn unequip(&mut self, slot: EquipmentSlot) -> Option<(EquippedItem, EquipmentDelta)> {
        let before = self.total_stats();
        let removed = self.slot_mut(slot).take()?;
        let after = self.total_stats();
        Some((removed, EquipmentDelta::compute(before, after)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EquipmentError {
    NotFound(String),
    NotForgeable(String),
    SlotEmpty(EquipmentSlot),
    AlreadyMaxRefine(u8),
    CannotRefineRelic,
    CannotEnchantRelic,
    InvalidSlot(String),
    InvalidEnchantment(String),
    LevelTooLow {
        profession: ProfessionKind,
        required: u32,
        current: u32,
    },
    InsufficientOrbs {
        required: i64,
        available: i64,
    },
    InsufficientMaterials {
        item_id: String,
        required: usize,
        available: usize,
    },
}

impl Display for EquipmentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound(q) => write!(f, "Equipamento `{q}` não encontrado."),
            Self::NotForgeable(name) => write!(f, "**{name}** não possui receita de forja."),
            Self::SlotEmpty(slot) => write!(f, "O slot **{}** está vazio.", slot.display_name()),
            Self::AlreadyMaxRefine(max) => write!(f, "Este item já está no refino máximo (+{max})."),
            Self::CannotRefineRelic => write!(f, "Relíquias possuem poder fixo e não podem ser refinadas."),
            Self::CannotEnchantRelic => write!(f, "Relíquias já possuem passivo próprio e não podem ser encantadas."),
            Self::InvalidSlot(q) => write!(f, "Slot de equipamento inválido: `{q}`."),
            Self::InvalidEnchantment(q) => write!(f, "Encantamento não encontrado: `{q}`."),
            Self::LevelTooLow {
                profession,
                required,
                current,
            } => write!(
                f,
                "Nível insuficiente em **{}** (necessário `{required}`, atual `{current}`).",
                profession.display_name()
            ),
            Self::InsufficientOrbs { required, available } => {
                write!(f, "Orbs insuficientes (necessário `{required} ◎`, disponível `{available} ◎`).")
            }
            Self::InsufficientMaterials {
                item_id,
                required,
                available,
            } => write!(
                f,
                "Material insuficiente (`{item_id}`): necessário `{required}x`, você possui `{available}x`."
            ),
        }
    }
}

impl std::error::Error for EquipmentError {}

fn check_costs(
    orbs_cost: i64,
    materials: &[ItemStackSpec],
    available_orbs: i64,
    stock: &BTreeMap<String, usize>,
) -> Result<(), EquipmentError> {
    if available_orbs < orbs_cost {
        return Err(EquipmentError::InsufficientOrbs {
            required: orbs_cost,
            available: available_orbs,
        });
    }
    for req in materials {
        let have = stock.get(req.item_id).copied().unwrap_or(0);
        if have < req.quantity {
            return Err(EquipmentError::InsufficientMaterials {
                item_id: req.item_id.to_string(),
                required: req.quantity,
                available: have,
            });
        }
    }
    Ok(())
}

pub fn refine_loadout_slot(
    loadout: &mut EquipmentLoadout,
    slot: EquipmentSlot,
    available_orbs: i64,
    stock: &BTreeMap<String, usize>,
) -> Result<(u8, RefineCost, EquipmentDelta), EquipmentError> {
    let tier = match loadout.slot(slot) {
        None => return Err(EquipmentError::SlotEmpty(slot)),
        Some(EquippedItem::Relic(_)) => return Err(EquipmentError::CannotRefineRelic),
        Some(EquippedItem::Standard(gear)) => {
            if gear.refine_level >= MAX_REFINE_LEVEL {
                return Err(EquipmentError::AlreadyMaxRefine(MAX_REFINE_LEVEL));
            }
            gear.definition().map(|d| d.tier).unwrap_or(1)
        }
    };

    let current_level = match loadout.slot(slot) {
        Some(EquippedItem::Standard(gear)) => gear.refine_level,
        _ => unreachable!(),
    };
    let next_level = current_level + 1;
    let cost =
        refine_cost(tier, next_level).ok_or(EquipmentError::AlreadyMaxRefine(MAX_REFINE_LEVEL))?;
    check_costs(cost.orbs, cost.materials, available_orbs, stock)?;

    let before = loadout.total_stats();
    if let Some(EquippedItem::Standard(gear)) = loadout.slot_mut(slot) {
        gear.refine_level = next_level;
    }
    let after = loadout.total_stats();
    Ok((next_level, cost, EquipmentDelta::compute(before, after)))
}

pub fn enchant_loadout_slot(
    loadout: &mut EquipmentLoadout,
    slot: EquipmentSlot,
    enchantment: EnchantmentKind,
    available_orbs: i64,
    stock: &BTreeMap<String, usize>,
) -> Result<(Option<EnchantmentKind>, EnchantCost, EquipmentDelta), EquipmentError> {
    match loadout.slot(slot) {
        None => return Err(EquipmentError::SlotEmpty(slot)),
        Some(EquippedItem::Relic(_)) => return Err(EquipmentError::CannotEnchantRelic),
        Some(EquippedItem::Standard(_)) => {}
    }

    let cost = enchantment.cost();
    check_costs(cost.orbs, cost.materials, available_orbs, stock)?;

    let before = loadout.total_stats();
    let previous = match loadout.slot_mut(slot) {
        Some(EquippedItem::Standard(gear)) => gear.enchantment.replace(enchantment),
        _ => unreachable!(),
    };
    let after = loadout.total_stats();
    Ok((previous, cost, EquipmentDelta::compute(before, after)))
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn test_all_equipment_unique_ids_and_covers_all_8_slots() {
        assert_eq!(ALL_EQUIPMENT.len(), 50);
        let mut ids = HashSet::new();
        let mut covered_slots = HashSet::new();
        for def in ALL_EQUIPMENT {
            assert!(
                ids.insert(def.item_id),
                "Duplicate equipment id: {}",
                def.item_id
            );
            assert!(def.tier >= 1 && def.tier <= 5);
            assert!(
                !def.base_stats.is_zero(),
                "Gear {} has zero stats",
                def.item_id
            );
            covered_slots.insert(def.slot);
        }
        assert_eq!(covered_slots.len(), EquipmentSlot::ALL.len());
    }

    #[test]
    fn test_slot_and_enchantment_flexible_aliases() {
        assert_eq!(
            EquipmentSlot::from_str_flexible("Mão Principal"),
            Some(EquipmentSlot::MainHand)
        );
        assert_eq!(
            EquipmentSlot::from_str_flexible("arma"),
            Some(EquipmentSlot::MainHand)
        );
        assert_eq!(
            EquipmentSlot::from_str_flexible("escudo"),
            Some(EquipmentSlot::OffHand)
        );
        assert_eq!(
            EquipmentSlot::from_str_flexible("Cabeça"),
            Some(EquipmentSlot::Head)
        );
        assert_eq!(
            EquipmentSlot::from_str_flexible("Peitoral"),
            Some(EquipmentSlot::Chest)
        );
        assert_eq!(
            EquipmentSlot::from_str_flexible("Calças"),
            Some(EquipmentSlot::Legs)
        );
        assert_eq!(
            EquipmentSlot::from_str_flexible("Botas"),
            Some(EquipmentSlot::Boots)
        );
        assert_eq!(
            EquipmentSlot::from_str_flexible("Anel"),
            Some(EquipmentSlot::Ring)
        );
        assert_eq!(
            EquipmentSlot::from_str_flexible("Amuleto"),
            Some(EquipmentSlot::Amulet)
        );
        assert_eq!(EquipmentSlot::from_str_flexible("invalido"), None);

        assert_eq!(
            EnchantmentKind::from_str_flexible("Olho de Águia"),
            Some(EnchantmentKind::EagleEye)
        );
        assert_eq!(
            EnchantmentKind::from_str_flexible("feroz"),
            Some(EnchantmentKind::Fierce)
        );
        assert_eq!(
            EnchantmentKind::from_str_flexible("arcano"),
            Some(EnchantmentKind::Arcane)
        );
        assert_eq!(
            EnchantmentKind::from_str_flexible("Fortificado"),
            Some(EnchantmentKind::Fortified)
        );
        assert_eq!(
            EnchantmentKind::from_str_flexible("vital"),
            Some(EnchantmentKind::Vital)
        );
        assert_eq!(
            EnchantmentKind::from_str_flexible("astral"),
            Some(EnchantmentKind::Astral)
        );
    }

    #[test]
    fn test_refine_scaling_is_strictly_monotonic_through_plus_5() {
        let base = get_equipment("steel_chestplate").unwrap().base_stats;
        let mut prev_score = base.combat_power_score();
        let mut prev_def = base.defense;
        let mut prev_dr = base.damage_reduction_pct;

        for lv in 1..=MAX_REFINE_LEVEL {
            let scaled = base.scale_by_refine(lv);
            assert!(
                scaled.defense > prev_def,
                "+{lv} defense must exceed previous"
            );
            assert!(
                scaled.combat_power_score() > prev_score,
                "+{lv} combat score must increase"
            );
            if lv == 3 || lv == 5 {
                assert!(scaled.damage_reduction_pct > prev_dr);
            }
            prev_score = scaled.combat_power_score();
            prev_def = scaled.defense;
            prev_dr = scaled.damage_reduction_pct;
        }
    }

    #[test]
    fn test_refine_costs_defined_for_all_tiers_and_levels() {
        for tier in 1..=5 {
            let mut prev_orbs = 0;
            for lv in 1..=MAX_REFINE_LEVEL {
                let cost = refine_cost(tier, lv).expect("Refine cost must exist");
                assert!(cost.orbs > prev_orbs);
                assert!(!cost.materials.is_empty());
                prev_orbs = cost.orbs;
            }
        }
        assert!(refine_cost(1, 0).is_none());
        assert!(refine_cost(1, 6).is_none());
    }

    #[test]
    fn test_loadout_equip_swap_delta_and_active_style() {
        let mut loadout = EquipmentLoadout::default();
        let sword = EquippedItem::Standard(EquippedGear::new_base("bronze_sword"));
        let (prev, delta_eq) = loadout.equip(EquipmentSlot::MainHand, sword);
        assert!(prev.is_none());
        assert_eq!(delta_eq.diff().physical_attack, 16);
        assert_eq!(loadout.active_combat_style(), CombatStyle::Melee);

        let bow = EquippedItem::Standard(EquippedGear::new_base("oak_shortbow"));
        let preview = loadout.preview_equip_delta(EquipmentSlot::MainHand, &bow);
        assert_eq!(preview.diff().physical_attack, -16);
        assert_eq!(preview.diff().ranged_attack, 15);
        assert_eq!(preview.diff().accuracy_bonus, 4);

        let (swapped, delta_swap) = loadout.equip(EquipmentSlot::MainHand, bow);
        assert!(swapped.is_some());
        assert_eq!(delta_swap, preview);
        assert_eq!(loadout.active_combat_style(), CombatStyle::Ranged);
    }

    #[test]
    fn test_totals_clamp_damage_reduction_and_crit_at_50_pct() {
        let mut loadout = EquipmentLoadout::default();
        // Equip maxed T5 defensive + relic stack exceeding 50% crit / DR if unchecked
        let mut helm = EquippedGear::new_base("ethereal_circlet");
        helm.refine_level = 5;
        helm.enchantment = Some(EnchantmentKind::Fierce);
        loadout.equip(EquipmentSlot::Head, EquippedItem::Standard(helm));

        let mut shield = EquippedGear::new_base("ethereal_aegis");
        shield.refine_level = 5;
        shield.enchantment = Some(EnchantmentKind::Fortified);
        loadout.equip(EquipmentSlot::OffHand, EquippedItem::Standard(shield));

        let relic_chest = create_boss_relic("microlord_diabolius", "rel_1".into()).unwrap();
        let relic_legs = create_boss_relic("macrolord_vastorrant", "rel_2".into()).unwrap();
        let relic_ring = create_boss_relic("agorath", "rel_3".into()).unwrap();
        loadout.equip(EquipmentSlot::Chest, EquippedItem::Relic(relic_chest));
        loadout.equip(EquipmentSlot::Legs, EquippedItem::Relic(relic_legs));
        loadout.equip(EquipmentSlot::Ring, EquippedItem::Relic(relic_ring));

        let totals = loadout.total_stats();
        assert!(totals.damage_reduction_pct <= MAX_DAMAGE_REDUCTION_PCT);
        assert!(totals.crit_chance_pct <= MAX_CRIT_CHANCE_PCT);
    }

    #[test]
    fn test_boss_relics_cover_all_8_bosses_and_reject_refine_or_enchant() {
        let boss_keys = [
            "garhyan",
            "agorath",
            "orsinium",
            "ethria",
            "microlord_diabolius",
            "macrolord_vastorrant",
            "amelia_echo",
            "yiuricat",
        ];
        assert_eq!(ALL_RELIC_TEMPLATES.len(), 8);
        let mut loadout = EquipmentLoadout::default();

        for (i, key) in boss_keys.iter().enumerate() {
            let relic = create_boss_relic(key, format!("id_{i}")).expect("Missing boss relic");
            assert!(relic.passive.is_some());
            assert!(!relic.stats.is_zero());
            loadout.equip(relic.slot, EquippedItem::Relic(relic.clone()));

            let err_ref = refine_loadout_slot(&mut loadout, relic.slot, 999_999, &BTreeMap::new())
                .unwrap_err();
            assert_eq!(err_ref, EquipmentError::CannotRefineRelic);

            let err_ench = enchant_loadout_slot(
                &mut loadout,
                relic.slot,
                EnchantmentKind::Arcane,
                999_999,
                &BTreeMap::new(),
            )
            .unwrap_err();
            assert_eq!(err_ench, EquipmentError::CannotEnchantRelic);
        }

        assert_eq!(loadout.active_relic_passives().len(), 6);
        let amelia = create_boss_relic("amelia_echo", "amelia_1".into()).unwrap();
        assert_eq!(amelia.display_name, "Coroa Partida de Amelia");
        assert_eq!(amelia.slot, EquipmentSlot::Head);
        assert_eq!(amelia.rarity, RelicRarity::Mythic);

        let yiuricat = create_boss_relic("yiuricat", "yiuricat_1".into()).unwrap();
        assert_eq!(yiuricat.display_name, "Manto da Abnegação");
        assert_eq!(yiuricat.slot, EquipmentSlot::Chest);
        assert_eq!(yiuricat.rarity, RelicRarity::Mythic);
    }

    #[test]
    fn test_refine_and_enchant_loadout_slot_success_and_error_guards() {
        let mut loadout = EquipmentLoadout::default();
        let gear = EquippedGear::new_base("copper_helmet");
        loadout.equip(EquipmentSlot::Head, EquippedItem::Standard(gear));

        let mut stock = BTreeMap::new();
        // Fails when missing copper_bar
        assert!(matches!(
            refine_loadout_slot(&mut loadout, EquipmentSlot::Head, 1000, &stock),
            Err(EquipmentError::InsufficientMaterials { .. })
        ));

        stock.insert("copper_bar".into(), 10);
        stock.insert("iron_bar".into(), 5);
        stock.insert("stardust".into(), 5);

        let (new_lv, cost, delta_r) =
            refine_loadout_slot(&mut loadout, EquipmentSlot::Head, 1000, &stock).unwrap();
        assert_eq!(new_lv, 1);
        assert_eq!(cost.orbs, 60);
        assert!(delta_r.diff().defense >= 1);

        let (prev_ench, ench_cost, delta_e) = enchant_loadout_slot(
            &mut loadout,
            EquipmentSlot::Head,
            EnchantmentKind::Fortified,
            1000,
            &stock,
        )
        .unwrap();
        assert!(prev_ench.is_none());
        assert_eq!(ench_cost.orbs, 350);
        assert_eq!(delta_e.diff().defense, 10);
        assert_eq!(delta_e.diff().damage_reduction_pct, 3);
    }

    #[test]
    fn test_legacy_weapons_preserve_definition_and_slot() {
        for id in [
            "stick",
            "knife",
            "umbrella",
            "bat",
            "spear",
            "scorpion_fang",
            "katana",
            "ethria_katana",
        ] {
            let def = get_equipment(id).expect("Legacy weapon missing from ALL_EQUIPMENT");
            assert_eq!(def.slot, EquipmentSlot::MainHand);
            assert!(def.recipe.is_none());
        }
    }

    #[test]
    fn test_delta_format_lines_includes_signed_changes() {
        let before = GearStats {
            defense: 10,
            physical_attack: 12,
            ..GearStats::ZERO
        };
        let after = GearStats {
            defense: 18,
            physical_attack: 0,
            ether_attack: 20,
            ..GearStats::ZERO
        };
        let delta = EquipmentDelta::compute(before, after);
        let lines = delta.format_lines();
        assert!(lines.iter().any(|l| l == "-12 ATK Físico"));
        assert!(lines.iter().any(|l| l == "+20 ATK Éter"));
        assert!(lines.iter().any(|l| l == "+8 DEF"));
    }

    #[test]
    fn test_slayer_protection_gear_grants_anomaly_protections() {
        use crate::combat_v2::BattleAnomaly;

        let mut loadout = EquipmentLoadout::default();
        assert!(loadout.anomaly_protections().is_empty());

        loadout.equip(
            EquipmentSlot::Head,
            EquippedItem::Standard(EquippedGear::new_base("slayer_miasma_mask")),
        );
        loadout.equip(
            EquipmentSlot::Amulet,
            EquippedItem::Standard(EquippedGear::new_base("slayer_desert_veil")),
        );
        loadout.equip(
            EquipmentSlot::Chest,
            EquippedItem::Standard(EquippedGear::new_base("slayer_frost_cloak")),
        );
        loadout.equip(
            EquipmentSlot::OffHand,
            EquippedItem::Standard(EquippedGear::new_base("slayer_ether_lantern")),
        );

        let protections = loadout.anomaly_protections();
        assert_eq!(protections.len(), 4);
        assert!(loadout.protects_against(BattleAnomaly::ToxicMiasma));
        assert!(loadout.protects_against(BattleAnomaly::ScorchingHeat));
        assert!(loadout.protects_against(BattleAnomaly::FrostbiteAura));
        assert!(loadout.protects_against(BattleAnomaly::EtherealInstability));
    }
}
