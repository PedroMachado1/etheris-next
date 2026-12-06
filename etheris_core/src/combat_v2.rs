use std::fmt::Display;

use chrono::{DateTime, Utc};
use etheris_common::{clear_string, Attribute};
use serde::{Deserialize, Serialize};

use crate::{account::AccountState, equipment::CombatStyle, professions::level_for_xp};

pub const MAX_ACTIVE_BLESSINGS: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TriangleRelation {
    Advantage,
    Neutral,
    Disadvantage,
}

impl TriangleRelation {
    pub const fn damage_multiplier(self) -> f64 {
        match self {
            Self::Advantage => 1.20,
            Self::Neutral => 1.00,
            Self::Disadvantage => 0.85,
        }
    }

    pub const fn accuracy_multiplier(self) -> f64 {
        match self {
            Self::Advantage => 1.20,
            Self::Neutral => 1.00,
            Self::Disadvantage => 0.85,
        }
    }

    pub const fn display_label(self) -> &'static str {
        match self {
            Self::Advantage => "Vantagem (+20%)",
            Self::Neutral => "Neutro",
            Self::Disadvantage => "Desvantagem (-15%)",
        }
    }
}

impl Display for TriangleRelation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_label())
    }
}

impl CombatStyle {
    pub const ALL: [CombatStyle; 3] = [Self::Melee, Self::Ranged, Self::Ether];

    pub const fn triangle_against(self, defender: CombatStyle) -> TriangleRelation {
        match (self, defender) {
            (Self::Melee, Self::Ranged)
            | (Self::Ranged, Self::Ether)
            | (Self::Ether, Self::Melee) => TriangleRelation::Advantage,
            (Self::Ranged, Self::Melee)
            | (Self::Ether, Self::Ranged)
            | (Self::Melee, Self::Ether) => TriangleRelation::Disadvantage,
            _ => TriangleRelation::Neutral,
        }
    }

    pub fn from_str_flexible(input: &str) -> Option<Self> {
        let norm = clear_string(input.trim());
        match norm.as_str() {
            "melee" | "corpo" | "corpo a corpo" | "corpo-a-corpo" | "fisico" | "espada" => {
                Some(Self::Melee)
            }
            "ranged" | "distancia" | "arco" | "longo alcance" => Some(Self::Ranged),
            "ether" | "eter" | "magia" | "arcano" | "cajado" => Some(Self::Ether),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CharacterCombatStyles {
    #[serde(default)]
    pub melee_xp: u64,
    #[serde(default)]
    pub ranged_xp: u64,
    #[serde(default)]
    pub ether_xp: u64,
}

impl CharacterCombatStyles {
    pub const fn xp(&self, style: CombatStyle) -> u64 {
        match style {
            CombatStyle::Melee => self.melee_xp,
            CombatStyle::Ranged => self.ranged_xp,
            CombatStyle::Ether => self.ether_xp,
        }
    }

    pub fn level(&self, style: CombatStyle) -> u32 {
        level_for_xp(self.xp(style))
    }

    pub fn add_xp(&mut self, style: CombatStyle, amount: u64) -> (u32, u32) {
        let before = self.level(style);
        let field = match style {
            CombatStyle::Melee => &mut self.melee_xp,
            CombatStyle::Ranged => &mut self.ranged_xp,
            CombatStyle::Ether => &mut self.ether_xp,
        };
        *field = field.saturating_add(amount);
        let after = self.level(style);
        (before, after)
    }

    pub fn style_damage_multiplier(level: u32) -> f64 {
        1.0 + (level.saturating_sub(1) as f64) * 0.005
    }

    pub fn style_accuracy_bonus(level: u32) -> i32 {
        ((level.saturating_sub(1)) / 5) as i32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarrierAbsorptionResult {
    pub absorbed: i32,
    pub remaining_damage: i32,
    pub broke_barrier: bool,
}

pub fn apply_barrier_absorption(
    barrier: &mut Attribute,
    incoming_damage: i32,
    has_barrier_breaker: bool,
) -> BarrierAbsorptionResult {
    if barrier.value <= 0 || incoming_damage <= 0 {
        return BarrierAbsorptionResult {
            absorbed: 0,
            remaining_damage: incoming_damage.max(0),
            broke_barrier: false,
        };
    }

    if has_barrier_breaker {
        let effective = ((incoming_damage as f64) * 1.5).round() as i32;
        if effective <= barrier.value {
            barrier.value -= effective;
            return BarrierAbsorptionResult {
                absorbed: effective,
                remaining_damage: 0,
                broke_barrier: barrier.value == 0,
            };
        }
        let absorbed = barrier.value;
        barrier.value = 0;
        let raw_used = ((absorbed as f64) / 1.5).ceil() as i32;
        let remaining_damage = (incoming_damage - raw_used).max(0);
        BarrierAbsorptionResult {
            absorbed,
            remaining_damage,
            broke_barrier: true,
        }
    } else {
        let absorbed = incoming_damage.min(barrier.value);
        barrier.value -= absorbed;
        let remaining_damage = incoming_damage - absorbed;
        BarrierAbsorptionResult {
            absorbed,
            remaining_damage,
            broke_barrier: barrier.value == 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum BattleAnomaly {
    OverloadedArena,
    FrostbiteAura,
    ToxicMiasma,
    ScorchingHeat,
    RegenerativeCarapace,
    EtherealInstability,
}

impl BattleAnomaly {
    pub const ALL: [Self; 6] = [
        Self::OverloadedArena,
        Self::FrostbiteAura,
        Self::ToxicMiasma,
        Self::ScorchingHeat,
        Self::RegenerativeCarapace,
        Self::EtherealInstability,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::OverloadedArena => "overloaded_arena",
            Self::FrostbiteAura => "frostbite_aura",
            Self::ToxicMiasma => "toxic_miasma",
            Self::ScorchingHeat => "scorching_heat",
            Self::RegenerativeCarapace => "regenerative_carapace",
            Self::EtherealInstability => "ethereal_instability",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::OverloadedArena => "Arena Sobrecarregada",
            Self::FrostbiteAura => "Aura Glacial",
            Self::ToxicMiasma => "Miasma Tóxico",
            Self::ScorchingHeat => "Calor Escaldante",
            Self::RegenerativeCarapace => "Carapaça Regenerativa",
            Self::EtherealInstability => "Instabilidade Etérea",
        }
    }

    pub const fn emoji(self) -> &'static str {
        match self {
            Self::OverloadedArena => "⚡",
            Self::FrostbiteAura => "❄️",
            Self::ToxicMiasma => "☠️",
            Self::ScorchingHeat => "🔥",
            Self::RegenerativeCarapace => "🛡️",
            Self::EtherealInstability => "🌀",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::OverloadedArena => {
                "+8% sobrecarga de éter/ciclo; ataques de Éter causam +15% de dano."
            }
            Self::FrostbiteAura => {
                "Causa 5% da Resistência máx. e +15% Gelo/ciclo (protegido por Manto Contra-Gelo)."
            }
            Self::ToxicMiasma => {
                "Aplica +15% Veneno/ciclo nos alvos sem proteção (Máscara Anti-Miasma)."
            }
            Self::ScorchingHeat => {
                "Aplica +15% Queimando e drena 15% Éter/ciclo (protegido por Véu do Deserto)."
            }
            Self::RegenerativeCarapace => {
                "Inimigos regeneram 10% da Barreira/ciclo (ou 5% Resistência sem Barreira)."
            }
            Self::EtherealInstability => {
                "Drena 8% do Éter máx./ciclo (Lanterna Etérea protege) e concede +10% Crítico global."
            }
        }
    }

    pub const fn protection_item_id(self) -> Option<&'static str> {
        match self {
            Self::FrostbiteAura => Some("slayer_frost_cloak"),
            Self::ToxicMiasma => Some("slayer_miasma_mask"),
            Self::ScorchingHeat => Some("slayer_desert_veil"),
            Self::EtherealInstability => Some("slayer_ether_lantern"),
            Self::OverloadedArena | Self::RegenerativeCarapace => None,
        }
    }

    pub fn anomaly_for_protection_item(item_id: &str) -> Option<Self> {
        match item_id {
            "slayer_frost_cloak" => Some(Self::FrostbiteAura),
            "slayer_miasma_mask" => Some(Self::ToxicMiasma),
            "slayer_desert_veil" => Some(Self::ScorchingHeat),
            "slayer_ether_lantern" => Some(Self::EtherealInstability),
            _ => None,
        }
    }
}

impl Display for BattleAnomaly {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.emoji(), self.display_name())
    }
}

pub fn default_anomalies_for_boss(boss_key: &str) -> &'static [BattleAnomaly] {
    match boss_key {
        "garhyan" => &[BattleAnomaly::ToxicMiasma],
        "agorath" => &[BattleAnomaly::OverloadedArena],
        "orsinium" => &[
            BattleAnomaly::ScorchingHeat,
            BattleAnomaly::RegenerativeCarapace,
        ],
        "ethria" => &[
            BattleAnomaly::EtherealInstability,
            BattleAnomaly::OverloadedArena,
        ],
        "microlord_diabolius" => &[
            BattleAnomaly::FrostbiteAura,
            BattleAnomaly::EtherealInstability,
        ],
        "macrolord_vastorrant" => &[
            BattleAnomaly::OverloadedArena,
            BattleAnomaly::RegenerativeCarapace,
            BattleAnomaly::EtherealInstability,
        ],
        "amelia_echo" => &[
            BattleAnomaly::OverloadedArena,
            BattleAnomaly::RegenerativeCarapace,
        ],
        "yiuricat" => &[
            BattleAnomaly::EtherealInstability,
            BattleAnomaly::FrostbiteAura,
            BattleAnomaly::OverloadedArena,
        ],
        _ => &[],
    }
}

pub fn default_barrier_for_boss(boss_key: &str) -> i32 {
    match boss_key {
        "garhyan" => 160,
        "agorath" => 280,
        "orsinium" => 450,
        "ethria" => 550,
        "microlord_diabolius" => 650,
        "macrolord_vastorrant" => 1050,
        "amelia_echo" => 1400,
        "yiuricat" => 1850,
        _ => 0,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EtherBlessingKind {
    Fury,
    Precision,
    ArcaneSurge,
    IronAegis,
    BarrierBreaker,
    VitalPulse,
}

impl EtherBlessingKind {
    pub const ALL: [Self; 6] = [
        Self::Fury,
        Self::Precision,
        Self::ArcaneSurge,
        Self::IronAegis,
        Self::BarrierBreaker,
        Self::VitalPulse,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Fury => "fury",
            Self::Precision => "precision",
            Self::ArcaneSurge => "arcane_surge",
            Self::IronAegis => "iron_aegis",
            Self::BarrierBreaker => "barrier_breaker",
            Self::VitalPulse => "vital_pulse",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Fury => "Fúria Etérea",
            Self::Precision => "Olhar Aguçado",
            Self::ArcaneSurge => "Maré Arcana",
            Self::IronAegis => "Égide Férrea",
            Self::BarrierBreaker => "Quebra-Barreira",
            Self::VitalPulse => "Pulso Vital",
        }
    }

    pub const fn emoji(self) -> &'static str {
        match self {
            Self::Fury => "🔥",
            Self::Precision => "🎯",
            Self::ArcaneSurge => "🔮",
            Self::IronAegis => "🛡️",
            Self::BarrierBreaker => "💥",
            Self::VitalPulse => "💓",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Fury => "+15% dano em ataques físicos e à distância",
            Self::Precision => "+12 Precisão e +8% chance Crítica",
            Self::ArcaneSurge => "+18% dano de Éter/elemental e -25% sobrecarga",
            Self::IronAegis => "+12 DEF e +12% Redução de Dano recebida",
            Self::BarrierBreaker => "+50% dano contra Barreiras e +10% dano ofensivo",
            Self::VitalPulse => "Regenera 5% da Resistência máx. (mín. 10) por turno ativo",
        }
    }

    pub const fn ether_per_turn(self) -> i32 {
        match self {
            Self::Fury => 4,
            Self::Precision => 3,
            Self::ArcaneSurge => 5,
            Self::IronAegis => 4,
            Self::BarrierBreaker => 5,
            Self::VitalPulse => 4,
        }
    }

    pub fn from_str_flexible(input: &str) -> Option<Self> {
        let norm = clear_string(input.trim());
        match norm.as_str() {
            "fury" | "furia" | "furia eterea" => Some(Self::Fury),
            "precision" | "precisao" | "olhar agucado" | "olhar" => Some(Self::Precision),
            "arcane_surge" | "arcanesurge" | "mare arcana" | "arcana" | "arcano" => {
                Some(Self::ArcaneSurge)
            }
            "iron_aegis" | "ironaegis" | "egide ferrea" | "egide" | "ferrea" => {
                Some(Self::IronAegis)
            }
            "barrier_breaker" | "barrierbreaker" | "quebra barreira" | "quebra-barreira"
            | "barreira" => Some(Self::BarrierBreaker),
            "vital_pulse" | "vitalpulse" | "pulso vital" | "pulso" | "vital" => {
                Some(Self::VitalPulse)
            }
            _ => None,
        }
    }
}

impl Display for EtherBlessingKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlessingError {
    MaxActiveReached(usize),
}

impl Display for BlessingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MaxActiveReached(max) => write!(
                f,
                "Limite de **{max} Bênçãos de Éter** simultâneas atingido! Desative uma antes de ativar outra."
            ),
        }
    }
}

impl std::error::Error for BlessingError {}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ActiveBlessings {
    #[serde(default)]
    pub active: Vec<EtherBlessingKind>,
}

impl ActiveBlessings {
    pub fn contains(&self, kind: EtherBlessingKind) -> bool {
        self.active.contains(&kind)
    }

    pub fn is_empty(&self) -> bool {
        self.active.is_empty()
    }

    pub fn toggle(&mut self, kind: EtherBlessingKind) -> Result<bool, BlessingError> {
        if let Some(pos) = self.active.iter().position(|b| *b == kind) {
            self.active.remove(pos);
            return Ok(false);
        }
        if self.active.len() >= MAX_ACTIVE_BLESSINGS {
            return Err(BlessingError::MaxActiveReached(MAX_ACTIVE_BLESSINGS));
        }
        self.active.push(kind);
        Ok(true)
    }

    pub fn clear(&mut self) {
        self.active.clear();
    }

    pub fn total_ether_per_turn(&self) -> i32 {
        self.active.iter().map(|b| b.ether_per_turn()).sum()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BestiaryVictoryReport {
    pub newly_unlocked_autofarm: bool,
    pub total_kills: u64,
    pub new_discovered_drops: Vec<String>,
}

pub fn record_bestiary_victory(
    account: &mut AccountState,
    target_key: &str,
    now: DateTime<Utc>,
    dropped_item_ids: &[String],
    unlock_autofarm: bool,
) -> BestiaryVictoryReport {
    let entry = account.bestiary.entry(target_key.to_string()).or_default();

    entry.kills = entry.kills.saturating_add(1);
    if entry.first_defeated_at.is_none() {
        entry.first_defeated_at = Some(now);
    }

    let mut newly_unlocked_autofarm = false;
    if unlock_autofarm && !entry.auto_farm_unlocked {
        entry.auto_farm_unlocked = true;
        newly_unlocked_autofarm = true;
    }

    let mut new_discovered_drops = Vec::new();
    for item_id in dropped_item_ids {
        if !entry.discovered_drops.iter().any(|d| d == item_id) {
            entry.discovered_drops.push(item_id.clone());
            new_discovered_drops.push(item_id.clone());
        }
    }

    BestiaryVictoryReport {
        newly_unlocked_autofarm,
        total_kills: entry.kills,
        new_discovered_drops,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_combat_triangle_all_nine_pairs_and_multipliers() {
        assert_eq!(
            CombatStyle::Melee.triangle_against(CombatStyle::Ranged),
            TriangleRelation::Advantage
        );
        assert_eq!(
            CombatStyle::Ranged.triangle_against(CombatStyle::Ether),
            TriangleRelation::Advantage
        );
        assert_eq!(
            CombatStyle::Ether.triangle_against(CombatStyle::Melee),
            TriangleRelation::Advantage
        );

        assert_eq!(
            CombatStyle::Ranged.triangle_against(CombatStyle::Melee),
            TriangleRelation::Disadvantage
        );
        assert_eq!(
            CombatStyle::Ether.triangle_against(CombatStyle::Ranged),
            TriangleRelation::Disadvantage
        );
        assert_eq!(
            CombatStyle::Melee.triangle_against(CombatStyle::Ether),
            TriangleRelation::Disadvantage
        );

        for style in CombatStyle::ALL {
            assert_eq!(style.triangle_against(style), TriangleRelation::Neutral);
        }

        assert!((TriangleRelation::Advantage.damage_multiplier() - 1.20).abs() < 1e-6);
        assert!((TriangleRelation::Disadvantage.damage_multiplier() - 0.85).abs() < 1e-6);
        assert!((TriangleRelation::Neutral.damage_multiplier() - 1.00).abs() < 1e-6);
        assert!((TriangleRelation::Advantage.accuracy_multiplier() - 1.20).abs() < 1e-6);
        assert!((TriangleRelation::Disadvantage.accuracy_multiplier() - 0.85).abs() < 1e-6);
    }

    #[test]
    fn test_character_combat_styles_independent_progression() {
        let mut styles = CharacterCombatStyles::default();
        assert_eq!(styles.level(CombatStyle::Melee), 1);
        assert_eq!(styles.level(CombatStyle::Ranged), 1);
        assert_eq!(styles.level(CombatStyle::Ether), 1);

        let (b, a) = styles.add_xp(CombatStyle::Ranged, 1_500);
        assert_eq!(b, 1);
        assert!(a > 1);
        assert_eq!(styles.level(CombatStyle::Melee), 1);
        assert_eq!(styles.level(CombatStyle::Ether), 1);

        assert!(CharacterCombatStyles::style_damage_multiplier(a) > 1.0);
        assert!(CharacterCombatStyles::style_accuracy_bonus(11) == 2);
    }

    #[test]
    fn test_barrier_absorption_with_and_without_barrier_breaker() {
        let mut b1 = Attribute::new(100, 100);
        let r1 = apply_barrier_absorption(&mut b1, 40, false);
        assert_eq!(r1.absorbed, 40);
        assert_eq!(r1.remaining_damage, 0);
        assert!(!r1.broke_barrier);
        assert_eq!(b1.value, 60);

        let r2 = apply_barrier_absorption(&mut b1, 90, false);
        assert_eq!(r2.absorbed, 60);
        assert_eq!(r2.remaining_damage, 30);
        assert!(r2.broke_barrier);
        assert_eq!(b1.value, 0);

        // BarrierBreaker hits barrier for 1.5x
        let mut b2 = Attribute::new(120, 120);
        let r3 = apply_barrier_absorption(&mut b2, 50, true);
        assert_eq!(r3.absorbed, 75);
        assert_eq!(r3.remaining_damage, 0);
        assert!(!r3.broke_barrier);
        assert_eq!(b2.value, 45);

        let r4 = apply_barrier_absorption(&mut b2, 50, true);
        assert_eq!(r4.absorbed, 45);
        assert_eq!(r4.remaining_damage, 20); // ceil(45 / 1.5) = 30 consumed => 50 - 30 = 20 overflow
        assert!(r4.broke_barrier);
        assert_eq!(b2.value, 0);
    }

    #[test]
    fn test_blessings_toggle_limit_of_two() {
        let mut blessings = ActiveBlessings::default();
        assert_eq!(blessings.toggle(EtherBlessingKind::Fury), Ok(true));
        assert_eq!(blessings.toggle(EtherBlessingKind::IronAegis), Ok(true));
        assert_eq!(
            blessings.toggle(EtherBlessingKind::Precision),
            Err(BlessingError::MaxActiveReached(2))
        );
        assert_eq!(blessings.total_ether_per_turn(), 8);

        assert_eq!(blessings.toggle(EtherBlessingKind::Fury), Ok(false));
        assert_eq!(blessings.toggle(EtherBlessingKind::Precision), Ok(true));
        assert_eq!(blessings.total_ether_per_turn(), 7);

        blessings.clear();
        assert!(blessings.is_empty());
    }

    #[test]
    fn test_record_bestiary_victory_unlocks_autofarm_and_deduplicates_drops() {
        let mut acc = AccountState::new("u1".into());
        let now = Utc::now();

        let rep1 = record_bestiary_victory(
            &mut acc,
            "giant_rat",
            now,
            &["paper".into(), "cheese".into()],
            true,
        );
        assert!(rep1.newly_unlocked_autofarm);
        assert_eq!(rep1.total_kills, 1);
        assert_eq!(rep1.new_discovered_drops.len(), 2);

        let rep2 = record_bestiary_victory(&mut acc, "giant_rat", now, &["paper".into()], true);
        assert!(!rep2.newly_unlocked_autofarm);
        assert_eq!(rep2.total_kills, 2);
        assert!(rep2.new_discovered_drops.is_empty());
        assert_eq!(acc.bestiary["giant_rat"].discovered_drops.len(), 2);
    }

    #[test]
    fn test_endgame_boss_anomalies_and_barriers() {
        assert!(!default_anomalies_for_boss("amelia_echo").is_empty());
        assert!(!default_anomalies_for_boss("yiuricat").is_empty());
        assert_eq!(default_barrier_for_boss("amelia_echo"), 1400);
        assert_eq!(default_barrier_for_boss("yiuricat"), 1850);
    }
}
