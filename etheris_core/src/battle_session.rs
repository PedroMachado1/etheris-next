use std::fmt::Display;

use etheris_common::Attribute;
use serde::{Deserialize, Serialize};

use crate::{
    combat_v2::{apply_barrier_absorption, BattleAnomaly, EtherBlessingKind},
    equipment::{CombatStyle, RelicPassive},
    party::{
        compute_formation_modifiers, detect_party_combo, PartyComboKind, PartyMemberOrigin,
        PartyMemberState, PartyMemberStatus, PartyRow,
    },
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BattleSessionKind {
    WildEncounter,
    DungeonWave {
        dungeon_id: String,
        wave_index: usize,
        total_waves: usize,
    },
    BossFight {
        boss_key: String,
    },
    PvpDuel {
        opponent_user_id: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CombatLogKind {
    Damage,
    Heal,
    Status,
    Combo,
    Xp,
    Loot,
    Quest,
    Dialogue,
    System,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CombatLogLine {
    pub turn: u32,
    pub kind: CombatLogKind,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CombatStatusKind {
    Burn,
    Poison,
    Bleed,
    Freeze,
    Stun,
    Paralyze,
}

impl CombatStatusKind {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Burn => "Queimadura",
            Self::Poison => "Veneno",
            Self::Bleed => "Sangramento",
            Self::Freeze => "Gelo",
            Self::Stun => "Atordoamento",
            Self::Paralyze => "Paralisia",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusEffectInstance {
    pub kind: CombatStatusKind,
    pub potency: i32,
    pub remaining_turns: u8,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum ComposureState {
    #[default]
    Standing,
    OnGround,
    OnAir(u8),
}

impl ComposureState {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Standing => "De Pé",
            Self::OnGround => "Derrubado",
            Self::OnAir(_) => "No Ar",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EnemyIntentKind {
    HeavyStrike,
    EtherBlast,
    DefendBarrier,
    ApplyStatus,
    Execute,
}

impl EnemyIntentKind {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::HeavyStrike => "Golpe Pesado",
            Self::EtherBlast => "Descarga Etérea",
            Self::DefendBarrier => "Erguer Barreira",
            Self::ApplyStatus => "Aplicar Aflição",
            Self::Execute => "Ataque Executor",
        }
    }

    pub const fn emoji(self) -> &'static str {
        match self {
            Self::HeavyStrike => "⚔️",
            Self::EtherBlast => "🔮",
            Self::DefendBarrier => "🛡️",
            Self::ApplyStatus => "☠️",
            Self::Execute => "💀",
        }
    }
}

impl Display for EnemyIntentKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.emoji(), self.display_name())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleFighterSnapshot {
    pub id: String,
    pub name: String,
    pub is_ally: bool,
    pub slot: u8,
    #[serde(default)]
    pub origin: Option<PartyMemberOrigin>,
    #[serde(default)]
    pub row: PartyRow,
    #[serde(default)]
    pub style: CombatStyle,
    pub resistance: Attribute,
    pub vitality: Attribute,
    pub ether: Attribute,
    #[serde(default)]
    pub barrier: Attribute,
    #[serde(default)]
    pub overload: i32,
    #[serde(default = "default_balance")]
    pub balance: i32,
    #[serde(default)]
    pub composure: ComposureState,
    pub attack_power: i32,
    pub defense: i32,
    #[serde(default)]
    pub damage_reduction_pct: i32,
    #[serde(default)]
    pub crit_chance_pct: i32,
    #[serde(default)]
    pub accuracy_bonus: i32,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub blessings: Vec<EtherBlessingKind>,
    #[serde(default)]
    pub anomaly_protections: Vec<BattleAnomaly>,
    #[serde(default)]
    pub relic_passives: Vec<RelicPassive>,
    #[serde(default)]
    pub statuses: Vec<StatusEffectInstance>,
    #[serde(default)]
    pub guarding: bool,
    #[serde(default)]
    pub intent_hint: Option<EnemyIntentKind>,
    #[serde(default)]
    pub sprite_key: String,
    #[serde(default)]
    pub status: PartyMemberStatus,
}

const fn default_balance() -> i32 {
    100
}

impl BattleFighterSnapshot {
    pub fn is_hero(&self) -> bool {
        self.is_ally && matches!(self.origin, Some(PartyMemberOrigin::Hero))
    }

    pub fn is_alive_and_ready(&self) -> bool {
        self.status == PartyMemberStatus::Ready && self.vitality.value > 0
    }

    pub fn from_party_member(member: &PartyMemberState, sprite_key: String) -> Self {
        Self {
            id: member.id.clone(),
            name: member.name.clone(),
            is_ally: true,
            slot: member.slot,
            origin: Some(member.origin.clone()),
            row: member.row,
            style: member.style,
            resistance: member.resistance,
            vitality: member.vitality,
            ether: member.ether,
            barrier: Attribute::new(0, 0),
            overload: 0,
            balance: 100,
            composure: ComposureState::Standing,
            attack_power: member.attack_power,
            defense: member.defense,
            damage_reduction_pct: 0,
            crit_chance_pct: 6,
            accuracy_bonus: 4,
            skills: member.skills.clone(),
            blessings: Vec::new(),
            anomaly_protections: Vec::new(),
            relic_passives: Vec::new(),
            statuses: Vec::new(),
            guarding: false,
            intent_hint: None,
            sprite_key,
            status: member.status,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_enemy(
        id: impl Into<String>,
        name: impl Into<String>,
        slot: u8,
        row: PartyRow,
        style: CombatStyle,
        resistance: i32,
        vitality: i32,
        ether: i32,
        barrier: i32,
        attack_power: i32,
        defense: i32,
        skills: Vec<String>,
        sprite_key: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            is_ally: false,
            slot,
            origin: None,
            row,
            style,
            resistance: Attribute::new(resistance, resistance),
            vitality: Attribute::new(vitality, vitality),
            ether: Attribute::new(ether, ether),
            barrier: Attribute::new(barrier, barrier),
            overload: 0,
            balance: 100,
            composure: ComposureState::Standing,
            attack_power,
            defense,
            damage_reduction_pct: 0,
            crit_chance_pct: 5,
            accuracy_bonus: 2,
            skills,
            blessings: Vec::new(),
            anomaly_protections: Vec::new(),
            relic_passives: Vec::new(),
            statuses: Vec::new(),
            guarding: false,
            intent_hint: Some(EnemyIntentKind::HeavyStrike),
            sprite_key: sprite_key.into(),
            status: PartyMemberStatus::Ready,
        }
    }

    fn to_party_member_summary(&self) -> PartyMemberState {
        PartyMemberState {
            slot: self.slot,
            id: self.id.clone(),
            name: self.name.clone(),
            origin: self.origin.clone().unwrap_or(PartyMemberOrigin::Hero),
            row: self.row,
            status: self.status,
            style: self.style,
            level: 1,
            resistance: self.resistance,
            vitality: self.vitality,
            ether: self.ether,
            attack_power: self.attack_power,
            defense: self.defense,
            skills: self.skills.clone(),
            portrait_key: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BattleSessionStatus {
    Ongoing,
    AwaitingRiskLifeChoice,
    Victory,
    DefeatHeroPermadeath,
    Fled,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BattleRewardSummary {
    pub orbs: i64,
    pub xp: u32,
    #[serde(default)]
    pub items: Vec<(String, usize)>,
    #[serde(default)]
    pub boss_defeated: Option<String>,
    #[serde(default)]
    pub enemy_ids_defeated: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BattleTurnAction {
    BasicAttack {
        actor_id: String,
        target_id: String,
    },
    UseSkill {
        actor_id: String,
        skill_id: String,
        target_id: String,
    },
    Guard {
        actor_id: String,
    },
    UseItem {
        actor_id: String,
        item_id: String,
        target_id: String,
    },
    SwapRow {
        actor_id: String,
    },
    ToggleBlessing {
        actor_id: String,
        blessing: EtherBlessingKind,
    },
    AcceptRiskLife,
    RefuseRiskLifeFlee,
    Flee,
}

pub const DEFAULT_BSON_SAFE_SEED: u64 = 0x1E37_79B9_7F4A_7C15;

pub const fn normalize_battle_seed(seed: u64) -> u64 {
    let masked = seed & (i64::MAX as u64);
    if masked == 0 {
        DEFAULT_BSON_SAFE_SEED
    } else {
        masked
    }
}

fn serialize_bson_safe_seed<S: serde::Serializer>(seed: &u64, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_i64(normalize_battle_seed(*seed) as i64)
}

fn deserialize_bson_safe_seed<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
    struct SeedVisitor;
    impl<'de> serde::de::Visitor<'de> for SeedVisitor {
        type Value = u64;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a 64-bit integer battle seed")
        }

        fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<u64, E> {
            Ok(normalize_battle_seed(v as u64))
        }

        fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<u64, E> {
            Ok(normalize_battle_seed(v))
        }
    }
    d.deserialize_any(SeedVisitor)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveBattleSession {
    pub session_id: String,
    pub kind: BattleSessionKind,
    pub turn: u32,
    pub status: BattleSessionStatus,
    pub has_consequences: bool,
    #[serde(
        serialize_with = "serialize_bson_safe_seed",
        deserialize_with = "deserialize_bson_safe_seed"
    )]
    pub seed: u64,
    #[serde(default)]
    pub anomalies: Vec<BattleAnomaly>,
    pub allies: Vec<BattleFighterSnapshot>,
    pub enemies: Vec<BattleFighterSnapshot>,
    #[serde(default)]
    pub log: Vec<CombatLogLine>,
    #[serde(default)]
    pub last_combo: Option<PartyComboKind>,
    #[serde(default)]
    pub reward_summary: BattleRewardSummary,
    #[serde(default)]
    pub risk_life_used: bool,
    #[serde(default)]
    pub pvp_manual_opponent: bool,
    #[serde(default)]
    pub auto_ally_assist: bool,
}

impl ActiveBattleSession {
    pub fn new(
        session_id: impl Into<String>,
        kind: BattleSessionKind,
        has_consequences: bool,
        seed: u64,
        anomalies: Vec<BattleAnomaly>,
        allies: Vec<BattleFighterSnapshot>,
        enemies: Vec<BattleFighterSnapshot>,
    ) -> Self {
        let pvp_manual_opponent = matches!(kind, BattleSessionKind::PvpDuel { .. });
        let mut session = Self {
            session_id: session_id.into(),
            kind,
            turn: 1,
            status: BattleSessionStatus::Ongoing,
            has_consequences,
            seed: normalize_battle_seed(seed),
            anomalies,
            allies,
            enemies,
            log: Vec::new(),
            last_combo: None,
            reward_summary: BattleRewardSummary::default(),
            risk_life_used: false,
            pvp_manual_opponent,
            auto_ally_assist: !pvp_manual_opponent,
        };
        refresh_enemy_intents(&mut session);
        session
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleTurnResult {
    pub turn_executed: u32,
    pub status: BattleSessionStatus,
    pub new_logs: Vec<CombatLogLine>,
    pub combo_triggered: Option<PartyComboKind>,
    pub hero_died_permadeath: bool,
    pub rewards: Option<BattleRewardSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BattleSessionError {
    BattleAlreadyEnded(BattleSessionStatus),
    AwaitingRiskLifeDecision,
    NotAwaitingRiskLife,
    ActorNotFound(String),
    ActorCannotAct(String),
    TargetNotFound(String),
    InsufficientEther { required: i32, available: i32 },
    SkillNotKnown(String),
    UnknownItem(String),
    MaxBlessingsReached,
}

impl Display for BattleSessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BattleAlreadyEnded(s) => write!(f, "O combate já encerrou ({s:?})."),
            Self::AwaitingRiskLifeDecision => {
                write!(
                    f,
                    "Resistência do Herói zerada! Escolha Arriscar Vida ou Recuar."
                )
            }
            Self::NotAwaitingRiskLife => {
                write!(f, "O combate não está aguardando decisão de Risco de Vida.")
            }
            Self::ActorNotFound(id) => write!(f, "Combatente `{id}` não encontrado."),
            Self::ActorCannotAct(name) => write!(f, "**{name}** não pode agir neste turno."),
            Self::TargetNotFound(id) => write!(f, "Alvo `{id}` inválido ou já abatido."),
            Self::InsufficientEther {
                required,
                available,
            } => write!(
                f,
                "Éter insuficiente (necessário `{required}`, atual `{available}`)."
            ),
            Self::SkillNotKnown(s) => write!(f, "Habilidade `{s}` não disponível."),
            Self::UnknownItem(i) => write!(f, "Consumível `{i}` desconhecido em combate."),
            Self::MaxBlessingsReached => {
                write!(f, "Limite de 2 Bênçãos de Éter simultâneas atingido.")
            }
        }
    }
}

impl std::error::Error for BattleSessionError {}

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64, turn: u32) -> Self {
        let mut s = seed ^ ((turn as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        if s == 0 {
            s = 0xD6E8_FEB8_6659_FD93;
        }
        Self { state: s }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn chance_pct(&mut self, pct: i32) -> bool {
        if pct <= 0 {
            return false;
        }
        if pct >= 100 {
            return true;
        }
        (self.next_u64() % 100) < (pct as u64)
    }
}

struct SkillSpec {
    display_name: &'static str,
    style: CombatStyle,
    ether_cost: i32,
    overload_gain: i32,
    power_mult: f64,
    is_heal: bool,
    is_party_heal: bool,
    applies_status: Option<(CombatStatusKind, i32, u8)>,
    balance_damage: i32,
    barrier_bonus_pct: i32,
    grant_barrier: i32,
}

fn lookup_skill_spec(skill_id: &str, fallback_style: CombatStyle) -> SkillSpec {
    match skill_id {
        "simple_cut" => SkillSpec {
            display_name: "Corte Simples",
            style: CombatStyle::Melee,
            ether_cost: 6,
            overload_gain: 5,
            power_mult: 1.28,
            is_heal: false,
            is_party_heal: false,
            applies_status: Some((CombatStatusKind::Bleed, 8, 2)),
            balance_damage: 12,
            barrier_bonus_pct: 0,
            grant_barrier: 0,
        },
        "charge" => SkillSpec {
            display_name: "Investida",
            style: CombatStyle::Melee,
            ether_cost: 10,
            overload_gain: 8,
            power_mult: 1.45,
            is_heal: false,
            is_party_heal: false,
            applies_status: None,
            balance_damage: 32,
            barrier_bonus_pct: 20,
            grant_barrier: 0,
        },
        "suplex" => SkillSpec {
            display_name: "Suplex",
            style: CombatStyle::Melee,
            ether_cost: 14,
            overload_gain: 10,
            power_mult: 1.60,
            is_heal: false,
            is_party_heal: false,
            applies_status: Some((CombatStatusKind::Stun, 0, 1)),
            balance_damage: 55,
            barrier_bonus_pct: 0,
            grant_barrier: 0,
        },
        "earthquake" => SkillSpec {
            display_name: "Terremoto",
            style: CombatStyle::Melee,
            ether_cost: 18,
            overload_gain: 16,
            power_mult: 1.72,
            is_heal: false,
            is_party_heal: false,
            applies_status: None,
            balance_damage: 45,
            barrier_bonus_pct: 35,
            grant_barrier: 0,
        },
        "thermal_fists" | "fire_punch" => SkillSpec {
            display_name: "Punhos Térmicos",
            style: CombatStyle::Melee,
            ether_cost: 12,
            overload_gain: 12,
            power_mult: 1.48,
            is_heal: false,
            is_party_heal: false,
            applies_status: Some((CombatStatusKind::Burn, 12, 3)),
            balance_damage: 18,
            barrier_bonus_pct: 0,
            grant_barrier: 0,
        },
        "resplendent_punch" | "final_crucifix" => SkillSpec {
            display_name: "Golpe Resplandecente",
            style: CombatStyle::Melee,
            ether_cost: 18,
            overload_gain: 16,
            power_mult: 1.85,
            is_heal: false,
            is_party_heal: false,
            applies_status: None,
            balance_damage: 30,
            barrier_bonus_pct: 25,
            grant_barrier: 0,
        },
        "defensive_jump" | "instinctive_reaction" | "mirror_damage" | "overcoming" => SkillSpec {
            display_name: "Postura Reativa",
            style: CombatStyle::Melee,
            ether_cost: 8,
            overload_gain: 6,
            power_mult: 1.15,
            is_heal: false,
            is_party_heal: false,
            applies_status: None,
            balance_damage: 10,
            barrier_bonus_pct: 0,
            grant_barrier: 45,
        },
        "icy_shot" | "paralyzing_bet" => SkillSpec {
            display_name: "Disparo Glacial",
            style: CombatStyle::Ranged,
            ether_cost: 12,
            overload_gain: 10,
            power_mult: 1.45,
            is_heal: false,
            is_party_heal: false,
            applies_status: Some((CombatStatusKind::Freeze, 8, 2)),
            balance_damage: 18,
            barrier_bonus_pct: 15,
            grant_barrier: 0,
        },
        "tornado_kick" | "cyclone_push" => SkillSpec {
            display_name: "Rajada Ciclônica",
            style: CombatStyle::Ranged,
            ether_cost: 14,
            overload_gain: 12,
            power_mult: 1.52,
            is_heal: false,
            is_party_heal: false,
            applies_status: None,
            balance_damage: 38,
            barrier_bonus_pct: 10,
            grant_barrier: 0,
        },
        "flaming_ball" => SkillSpec {
            display_name: "Esfera Flamejante",
            style: CombatStyle::Ranged,
            ether_cost: 15,
            overload_gain: 14,
            power_mult: 1.62,
            is_heal: false,
            is_party_heal: false,
            applies_status: Some((CombatStatusKind::Burn, 15, 3)),
            balance_damage: 15,
            barrier_bonus_pct: 10,
            grant_barrier: 0,
        },
        "ether_flow" | "water_blessing" | "refresh" => SkillSpec {
            display_name: "Fluxo de Éter",
            style: CombatStyle::Ether,
            ether_cost: 12,
            overload_gain: 8,
            power_mult: 1.10,
            is_heal: true,
            is_party_heal: false,
            applies_status: None,
            balance_damage: 0,
            barrier_bonus_pct: 0,
            grant_barrier: 35,
        },
        "wound_healing" => SkillSpec {
            display_name: "Cura de Ferimentos",
            style: CombatStyle::Ether,
            ether_cost: 16,
            overload_gain: 10,
            power_mult: 1.40,
            is_heal: true,
            is_party_heal: true,
            applies_status: None,
            balance_damage: 0,
            barrier_bonus_pct: 0,
            grant_barrier: 0,
        },
        "icy_breath" | "water_jet" | "poisonous_gas" => SkillSpec {
            display_name: "Pulso Elemental",
            style: CombatStyle::Ether,
            ether_cost: 14,
            overload_gain: 14,
            power_mult: 1.55,
            is_heal: false,
            is_party_heal: false,
            applies_status: Some((CombatStatusKind::Poison, 14, 3)),
            balance_damage: 14,
            barrier_bonus_pct: 20,
            grant_barrier: 0,
        },
        "ether_shadow" | "cursed_blood" | "atomic_hollow" | "yinyang" => SkillSpec {
            display_name: "Vazio Atômico",
            style: CombatStyle::Ether,
            ether_cost: 22,
            overload_gain: 24,
            power_mult: 1.95,
            is_heal: false,
            is_party_heal: false,
            applies_status: Some((CombatStatusKind::Bleed, 14, 2)),
            balance_damage: 25,
            barrier_bonus_pct: 35,
            grant_barrier: 0,
        },
        _ => SkillSpec {
            display_name: "Técnica de Combate",
            style: fallback_style,
            ether_cost: 10,
            overload_gain: 8,
            power_mult: 1.35,
            is_heal: false,
            is_party_heal: false,
            applies_status: None,
            balance_damage: 15,
            barrier_bonus_pct: 10,
            grant_barrier: 0,
        },
    }
}

struct BattleItemSpec {
    display_name: &'static str,
    res_heal: i32,
    vit_heal: i32,
    ether_heal: i32,
    cleanse_statuses: bool,
    party_wide: bool,
    revive_incapacitated: bool,
}

fn lookup_battle_item(item_id: &str) -> Option<BattleItemSpec> {
    match item_id {
        "healing_potion" => Some(BattleItemSpec {
            display_name: "Poção de Resistência",
            res_heal: 110,
            vit_heal: 10,
            ether_heal: 0,
            cleanse_statuses: false,
            party_wide: false,
            revive_incapacitated: false,
        }),
        "vital_tonic" => Some(BattleItemSpec {
            display_name: "Tônico Vital",
            res_heal: 240,
            vit_heal: 35,
            ether_heal: 55,
            cleanse_statuses: false,
            party_wide: false,
            revive_incapacitated: false,
        }),
        "ether_elixir" => Some(BattleItemSpec {
            display_name: "Elixir de Éter",
            res_heal: 0,
            vit_heal: 0,
            ether_heal: 85,
            cleanse_statuses: false,
            party_wide: false,
            revive_incapacitated: false,
        }),
        "ether_feast" => Some(BattleItemSpec {
            display_name: "Banquete Etéreo",
            res_heal: 300,
            vit_heal: 45,
            ether_heal: 90,
            cleanse_statuses: false,
            party_wide: false,
            revive_incapacitated: false,
        }),
        "camp_ration" | "hunter_ration" => Some(BattleItemSpec {
            display_name: "Ração de Campanha",
            res_heal: 160,
            vit_heal: 20,
            ether_heal: 30,
            cleanse_statuses: false,
            party_wide: true,
            revive_incapacitated: false,
        }),
        "cure_tonic" => Some(BattleItemSpec {
            display_name: "Tônico Purificador",
            res_heal: 150,
            vit_heal: 30,
            ether_heal: 20,
            cleanse_statuses: true,
            party_wide: false,
            revive_incapacitated: true,
        }),
        "party_elixir" => Some(BattleItemSpec {
            display_name: "Elixir do Grupo",
            res_heal: 120,
            vit_heal: 20,
            ether_heal: 75,
            cleanse_statuses: false,
            party_wide: true,
            revive_incapacitated: true,
        }),
        "slice_of_bread" | "bread" => Some(BattleItemSpec {
            display_name: "Pão",
            res_heal: 55,
            vit_heal: 0,
            ether_heal: 5,
            cleanse_statuses: false,
            party_wide: false,
            revive_incapacitated: false,
        }),
        _ => None,
    }
}

fn push_log(
    session: &mut ActiveBattleSession,
    new_logs: &mut Vec<CombatLogLine>,
    kind: CombatLogKind,
    text: impl Into<String>,
) {
    let line = CombatLogLine {
        turn: session.turn,
        kind,
        text: text.into(),
    };
    session.log.push(line.clone());
    new_logs.push(line);
}

fn find_fighter_mut<'a>(
    allies: &'a mut [BattleFighterSnapshot],
    enemies: &'a mut [BattleFighterSnapshot],
    id: &str,
) -> Option<&'a mut BattleFighterSnapshot> {
    allies
        .iter_mut()
        .find(|f| f.id == id)
        .or_else(|| enemies.iter_mut().find(|f| f.id == id))
}

struct DamageInput {
    raw_damage: i32,
    attacker_has_barrier_breaker: bool,
    defender_frontline_stands: bool,
    is_melee_attack: bool,
    is_physical_attack: bool,
    balance_damage: i32,
    risk_life_used: bool,
    has_consequences: bool,
}

fn apply_damage_to_target(
    target: &mut BattleFighterSnapshot,
    input: DamageInput,
) -> (i32, i32, bool, bool) {
    let f_mods =
        compute_formation_modifiers(target.row, target.style, input.defender_frontline_stands);

    let mut dmg = input.raw_damage.max(1) as f64;
    let def_mitigation = (target.defense as f64) * 0.35;
    dmg = (dmg - def_mitigation).max(1.0);

    let mut total_dr = target.damage_reduction_pct as f64 / 100.0;
    if input.is_physical_attack {
        total_dr += f_mods.physical_mitigation_bonus;
    }
    if input.is_melee_attack {
        total_dr += f_mods.melee_protection_while_frontline_stands;
    }
    if target.guarding {
        total_dr += 0.40;
    }
    if target.composure == ComposureState::OnGround {
        dmg *= 1.20;
    }
    dmg *= 1.0 - total_dr.clamp(0.0, 0.78);

    let final_incoming = dmg.round().max(1.0) as i32;
    let barrier_res = apply_barrier_absorption(
        &mut target.barrier,
        final_incoming,
        input.attacker_has_barrier_breaker,
    );
    let post_barrier = barrier_res.remaining_damage;

    let res_before = target.resistance.value;
    let res_taken = post_barrier.min(res_before);
    target.resistance.remove(res_taken);
    let overflow_vit = post_barrier - res_taken;
    if overflow_vit > 0 {
        target.vitality.remove(overflow_vit);
    }

    if input.balance_damage > 0 {
        target.balance = (target.balance - input.balance_damage).max(0);
        if target.balance <= 20 && target.composure == ComposureState::Standing {
            target.composure = ComposureState::OnGround;
        }
    }

    let mut triggered_risk_life = false;
    let mut hero_died = false;
    if target.vitality.value <= 0 {
        if target.is_hero() {
            if input.has_consequences {
                target.status = PartyMemberStatus::Dead;
                hero_died = true;
            } else {
                target.status = PartyMemberStatus::Incapacitated;
            }
        } else if target.is_ally {
            target.status = PartyMemberStatus::Incapacitated;
        } else {
            target.status = PartyMemberStatus::Dead;
        }
    } else if target.is_hero() && target.resistance.value == 0 && !input.risk_life_used {
        triggered_risk_life = true;
    }

    (
        post_barrier,
        barrier_res.absorbed,
        triggered_risk_life,
        hero_died,
    )
}

struct StrikeInput<'a> {
    actor_is_ally: bool,
    actor_idx: usize,
    target_is_ally: bool,
    target_idx: usize,
    skill_id: Option<&'a str>,
    combo_dmg_bonus_pct: i32,
    combo_barrier_bonus_pct: i32,
}

fn execute_single_strike(
    session: &mut ActiveBattleSession,
    new_logs: &mut Vec<CombatLogLine>,
    rng: &mut SplitMix64,
    strike: StrikeInput<'_>,
) {
    let StrikeInput {
        actor_is_ally,
        actor_idx,
        target_is_ally,
        target_idx,
        skill_id,
        combo_dmg_bonus_pct,
        combo_barrier_bonus_pct,
    } = strike;
    let actor = if actor_is_ally {
        session.allies[actor_idx].clone()
    } else {
        session.enemies[actor_idx].clone()
    };

    if !actor.is_alive_and_ready() {
        return;
    }

    // Stun / Freeze check
    if actor
        .statuses
        .iter()
        .any(|s| matches!(s.kind, CombatStatusKind::Stun))
    {
        push_log(
            session,
            new_logs,
            CombatLogKind::Status,
            format!("💫 **{}** está atordoado e perde o turno!", actor.name),
        );
        return;
    }

    let skill_spec = skill_id.map(|sid| lookup_skill_spec(sid, actor.style));
    let attack_style = skill_spec.as_ref().map(|s| s.style).unwrap_or(actor.style);
    let attack_name = skill_spec
        .as_ref()
        .map(|s| s.display_name)
        .unwrap_or("Ataque Básico");

    // Healing skill path
    if let Some(spec) = &skill_spec {
        if spec.is_heal {
            let heal_amt = ((actor.attack_power as f64) * spec.power_mult * 1.4).round() as i32;
            let targets: Vec<usize> = if spec.is_party_heal {
                if actor_is_ally {
                    (0..session.allies.len()).collect()
                } else {
                    (0..session.enemies.len()).collect()
                }
            } else {
                vec![target_idx]
            };
            let list = if actor_is_ally {
                &mut session.allies
            } else {
                &mut session.enemies
            };
            for idx in targets {
                if let Some(ally) = list.get_mut(idx) {
                    if ally.status == PartyMemberStatus::Ready {
                        ally.resistance.add(heal_amt);
                        if spec.grant_barrier > 0 {
                            ally.barrier.max = ally.barrier.max.max(spec.grant_barrier);
                            ally.barrier.add(spec.grant_barrier);
                        }
                    }
                }
            }
            push_log(
                session,
                new_logs,
                CombatLogKind::Heal,
                format!(
                    "💚 **{}** usou **{}**, restaurando `{heal_amt}` de Resistência!",
                    actor.name, attack_name
                ),
            );
            return;
        }
    }

    let actor_frontline = if actor_is_ally {
        session
            .allies
            .iter()
            .any(|a| a.is_alive_and_ready() && a.row == PartyRow::Frontline)
    } else {
        session
            .enemies
            .iter()
            .any(|e| e.is_alive_and_ready() && e.row == PartyRow::Frontline)
    };
    let defender_frontline = if target_is_ally {
        session
            .allies
            .iter()
            .any(|a| a.is_alive_and_ready() && a.row == PartyRow::Frontline)
    } else {
        session
            .enemies
            .iter()
            .any(|e| e.is_alive_and_ready() && e.row == PartyRow::Frontline)
    };

    let target_style = if target_is_ally {
        session.allies[target_idx].style
    } else {
        session.enemies[target_idx].style
    };

    let formation = compute_formation_modifiers(actor.row, attack_style, actor_frontline);
    let triangle = attack_style.triangle_against(target_style);

    let mut dmg = actor.attack_power as f64;
    dmg *= skill_spec.as_ref().map(|s| s.power_mult).unwrap_or(1.0);
    dmg *= formation.damage_multiplier;
    dmg *= triangle.damage_multiplier();

    // Blessings bonuses
    if actor.blessings.contains(&EtherBlessingKind::Fury)
        && matches!(attack_style, CombatStyle::Melee | CombatStyle::Ranged)
    {
        dmg *= 1.15;
    }
    if actor.blessings.contains(&EtherBlessingKind::ArcaneSurge)
        && attack_style == CombatStyle::Ether
    {
        dmg *= 1.18;
    }
    let skill_barrier_bonus = skill_spec
        .as_ref()
        .map(|s| s.barrier_bonus_pct)
        .unwrap_or(0);
    let has_barrier_breaker = actor.blessings.contains(&EtherBlessingKind::BarrierBreaker)
        || combo_barrier_bonus_pct > 0
        || skill_barrier_bonus >= 20;
    if actor.blessings.contains(&EtherBlessingKind::BarrierBreaker) {
        dmg *= 1.10;
    }

    // Combo bonus
    if combo_dmg_bonus_pct > 0 {
        dmg *= 1.0 + (combo_dmg_bonus_pct as f64 / 100.0);
    }

    // Execution relic passive
    let target_hp_pct = {
        let t = if target_is_ally {
            &session.allies[target_idx]
        } else {
            &session.enemies[target_idx]
        };
        let total_max = (t.resistance.max + t.vitality.max).max(1) as f64;
        (t.resistance.value + t.vitality.value) as f64 / total_max
    };
    for passive in &actor.relic_passives {
        if let RelicPassive::ExecutionDamagePct(pct) = passive {
            if target_hp_pct <= 0.40 {
                dmg *= 1.0 + (*pct as f64 / 100.0);
            }
        }
    }

    let mut crit_pct = actor.crit_chance_pct;
    if actor.blessings.contains(&EtherBlessingKind::Precision) {
        crit_pct += 8;
    }
    if session
        .anomalies
        .contains(&BattleAnomaly::EtherealInstability)
    {
        crit_pct += 10;
    }
    let is_crit = rng.chance_pct(crit_pct);
    if is_crit {
        dmg *= 1.50;
    }

    let balance_dmg = skill_spec.as_ref().map(|s| s.balance_damage).unwrap_or(8);
    let risk_used = session.risk_life_used;
    let consequences = session.has_consequences;

    let (hp_dmg, barrier_abs, risk_life, hero_died, target_name) = {
        let target = if target_is_ally {
            &mut session.allies[target_idx]
        } else {
            &mut session.enemies[target_idx]
        };
        let (hp_d, bar_a, rl, hd) = apply_damage_to_target(
            target,
            DamageInput {
                raw_damage: dmg.round() as i32,
                attacker_has_barrier_breaker: has_barrier_breaker,
                defender_frontline_stands: defender_frontline,
                is_melee_attack: attack_style == CombatStyle::Melee,
                is_physical_attack: matches!(
                    attack_style,
                    CombatStyle::Melee | CombatStyle::Ranged
                ),
                balance_damage: balance_dmg,
                risk_life_used: risk_used,
                has_consequences: consequences,
            },
        );
        if let Some(spec) = &skill_spec {
            if let Some((status_kind, potency, turns)) = spec.applies_status {
                if target.vitality.value > 0 {
                    target.statuses.push(StatusEffectInstance {
                        kind: status_kind,
                        potency,
                        remaining_turns: turns,
                    });
                }
            }
        }
        for passive in &actor.relic_passives {
            if let RelicPassive::BleedOnHitPct(pct) = passive {
                if target.vitality.value > 0 && rng.chance_pct(*pct as i32) {
                    target.statuses.push(StatusEffectInstance {
                        kind: CombatStatusKind::Bleed,
                        potency: 12,
                        remaining_turns: 2,
                    });
                }
            }
        }
        (hp_d, bar_a, rl, hd, target.name.clone())
    };

    // Lifesteal relic passive
    for passive in &actor.relic_passives {
        if let RelicPassive::LifestealPct(pct) = passive {
            let heal = (hp_dmg * (*pct as i32)) / 100;
            if heal > 0 {
                let a = if actor_is_ally {
                    &mut session.allies[actor_idx]
                } else {
                    &mut session.enemies[actor_idx]
                };
                a.resistance.add(heal);
            }
        }
    }

    // Self barrier from defensive skill
    if let Some(spec) = &skill_spec {
        if spec.grant_barrier > 0 {
            let a = if actor_is_ally {
                &mut session.allies[actor_idx]
            } else {
                &mut session.enemies[actor_idx]
            };
            a.barrier.max = a.barrier.max.max(spec.grant_barrier);
            a.barrier.add(spec.grant_barrier);
        }
    }

    let crit_tag = if is_crit { " (CRÍTICO!)" } else { "" };
    let barrier_tag = if barrier_abs > 0 {
        format!(" [{barrier_abs} Barreira]")
    } else {
        String::new()
    };
    push_log(
        session,
        new_logs,
        CombatLogKind::Damage,
        format!(
            "⚔️ **{}** usou **{}** em **{}**: `{hp_dmg}` de dano{crit_tag}{barrier_tag}.",
            actor.name, attack_name, target_name
        ),
    );

    if hero_died {
        session.status = BattleSessionStatus::DefeatHeroPermadeath;
        push_log(
            session,
            new_logs,
            CombatLogKind::System,
            format!(
                "💀 **{}** caiu em combate! Vitalidade zerada (Permadeath).",
                target_name
            ),
        );
    } else if risk_life {
        session.status = BattleSessionStatus::AwaitingRiskLifeChoice;
        push_log(
            session,
            new_logs,
            CombatLogKind::System,
            format!(
                "⚠️ **{}** teve a Resistência zerada! Decida: Arriscar Vida ou Recuar.",
                target_name
            ),
        );
    }
}

fn spend_ether_and_overload(
    fighter: &mut BattleFighterSnapshot,
    ether_cost: i32,
    overload_gain: i32,
) -> (bool, i32) {
    fighter.ether.remove(ether_cost);
    let mut damp_pct = 0;
    if fighter.blessings.contains(&EtherBlessingKind::ArcaneSurge) {
        damp_pct += 25;
    }
    for passive in &fighter.relic_passives {
        if let RelicPassive::OverloadDampeningPct(p) = passive {
            damp_pct += *p as i32;
        }
    }
    let effective_overload =
        ((overload_gain as f64) * (1.0 - (damp_pct.min(75) as f64 / 100.0))).round() as i32;
    fighter.overload = (fighter.overload + effective_overload.max(0)).clamp(0, 500);
    if fighter.overload >= 500 {
        fighter.overload = 150;
        let implosion_dmg = (fighter.resistance.max / 4).max(30);
        fighter.resistance.remove(implosion_dmg);
        (true, implosion_dmg)
    } else {
        (false, 0)
    }
}

fn pick_weighted_ally_target(
    allies: &[BattleFighterSnapshot],
    rng: &mut SplitMix64,
) -> Option<usize> {
    let frontline_stands = allies
        .iter()
        .any(|a| a.is_alive_and_ready() && a.row == PartyRow::Frontline);
    let mut candidates = Vec::new();
    let mut total_weight = 0u32;
    for (idx, ally) in allies.iter().enumerate() {
        if ally.is_alive_and_ready() {
            let w =
                compute_formation_modifiers(ally.row, ally.style, frontline_stands).aggro_weight;
            total_weight += w;
            candidates.push((idx, w));
        }
    }
    if candidates.is_empty() {
        return None;
    }
    let mut roll = (rng.next_u64() % (total_weight as u64)) as u32;
    for (idx, w) in candidates {
        if roll < w {
            return Some(idx);
        }
        roll -= w;
    }
    None
}

fn pick_first_ready_enemy(enemies: &[BattleFighterSnapshot]) -> Option<usize> {
    enemies.iter().position(|e| e.is_alive_and_ready())
}

fn refresh_enemy_intents(session: &mut ActiveBattleSession) {
    let turn = session.turn;
    for (idx, enemy) in session.enemies.iter_mut().enumerate() {
        if !enemy.is_alive_and_ready() {
            enemy.intent_hint = None;
            continue;
        }
        let intent = match (turn as usize + idx) % 4 {
            0 => EnemyIntentKind::HeavyStrike,
            1 => {
                if enemy.style == CombatStyle::Ether {
                    EnemyIntentKind::EtherBlast
                } else {
                    EnemyIntentKind::ApplyStatus
                }
            }
            2 => {
                if enemy.barrier.max > 0 && enemy.barrier.value < enemy.barrier.max / 2 {
                    EnemyIntentKind::DefendBarrier
                } else {
                    EnemyIntentKind::HeavyStrike
                }
            }
            _ => EnemyIntentKind::Execute,
        };
        enemy.intent_hint = Some(intent);
    }
}

fn apply_end_of_cycle_effects(
    session: &mut ActiveBattleSession,
    new_logs: &mut Vec<CombatLogLine>,
) {
    let anomalies = session.anomalies.clone();
    let has_consequences = session.has_consequences;
    let risk_used = session.risk_life_used;

    // 1. Allies end-of-turn: Blessings drain/regen, Status DoTs, Anomalies, Composure recovery
    for ally in &mut session.allies {
        if !ally.is_alive_and_ready() {
            continue;
        }
        ally.guarding = false;
        if ally.composure == ComposureState::OnGround {
            ally.composure = ComposureState::Standing;
            ally.balance = (ally.balance + 40).min(100);
        } else {
            ally.balance = (ally.balance + 15).min(100);
        }

        // Ether regen & blessing drain
        let drain: i32 = ally.blessings.iter().map(|b| b.ether_per_turn()).sum();
        if drain > 0 {
            if ally.ether.value >= drain {
                ally.ether.remove(drain);
            } else {
                ally.blessings.clear();
            }
        } else {
            ally.ether.add(4);
        }

        if ally.blessings.contains(&EtherBlessingKind::VitalPulse) {
            let heal = ((ally.resistance.max as f64) * 0.05).round().max(10.0) as i32;
            ally.resistance.add(heal);
        }

        for passive in &ally.relic_passives {
            if let RelicPassive::TurnResistanceRegen(amt) = passive {
                ally.resistance.add(*amt);
            }
        }

        // Anomalies affecting ally
        for &anomaly in &anomalies {
            if ally.anomaly_protections.contains(&anomaly) {
                continue;
            }
            match anomaly {
                BattleAnomaly::OverloadedArena => {
                    ally.overload = (ally.overload + 8).min(500);
                }
                BattleAnomaly::FrostbiteAura => {
                    let dmg = ((ally.resistance.max as f64) * 0.05).round().max(5.0) as i32;
                    ally.resistance.remove(dmg);
                }
                BattleAnomaly::ToxicMiasma => {
                    ally.statuses.push(StatusEffectInstance {
                        kind: CombatStatusKind::Poison,
                        potency: 10,
                        remaining_turns: 2,
                    });
                }
                BattleAnomaly::ScorchingHeat => {
                    let drain = ((ally.ether.max as f64) * 0.15).round() as i32;
                    ally.ether.remove(drain);
                    ally.statuses.push(StatusEffectInstance {
                        kind: CombatStatusKind::Burn,
                        potency: 10,
                        remaining_turns: 2,
                    });
                }
                BattleAnomaly::EtherealInstability => {
                    let drain = ((ally.ether.max as f64) * 0.08).round() as i32;
                    ally.ether.remove(drain);
                }
                BattleAnomaly::RegenerativeCarapace => {}
            }
        }

        // Tick status effects
        let mut dot_total = 0i32;
        for st in &mut ally.statuses {
            if matches!(
                st.kind,
                CombatStatusKind::Burn | CombatStatusKind::Poison | CombatStatusKind::Bleed
            ) {
                dot_total += st.potency;
            }
            st.remaining_turns = st.remaining_turns.saturating_sub(1);
        }
        ally.statuses.retain(|s| s.remaining_turns > 0);
        if dot_total > 0 {
            let res_take = dot_total.min(ally.resistance.value);
            ally.resistance.remove(res_take);
            let vit_take = dot_total - res_take;
            if vit_take > 0 {
                ally.vitality.remove(vit_take);
            }
            if ally.vitality.value <= 0 {
                if ally.is_hero() && has_consequences {
                    ally.status = PartyMemberStatus::Dead;
                    session.status = BattleSessionStatus::DefeatHeroPermadeath;
                } else {
                    ally.status = PartyMemberStatus::Incapacitated;
                }
            } else if ally.is_hero() && ally.resistance.value == 0 && !risk_used {
                session.status = BattleSessionStatus::AwaitingRiskLifeChoice;
            }
        }
    }

    // 2. Enemies end-of-turn: RegenerativeCarapace & Status DoTs
    for enemy in &mut session.enemies {
        if !enemy.is_alive_and_ready() {
            continue;
        }
        enemy.guarding = false;
        if enemy.composure == ComposureState::OnGround {
            enemy.composure = ComposureState::Standing;
            enemy.balance = (enemy.balance + 35).min(100);
        }

        if anomalies.contains(&BattleAnomaly::RegenerativeCarapace) {
            if enemy.barrier.max > 0 {
                let reg = ((enemy.barrier.max as f64) * 0.10).round().max(10.0) as i32;
                enemy.barrier.add(reg);
            } else {
                let reg = ((enemy.resistance.max as f64) * 0.05).round().max(10.0) as i32;
                enemy.resistance.add(reg);
            }
        }

        let mut dot_total = 0i32;
        for st in &mut enemy.statuses {
            if matches!(
                st.kind,
                CombatStatusKind::Burn | CombatStatusKind::Poison | CombatStatusKind::Bleed
            ) {
                dot_total += st.potency;
            }
            st.remaining_turns = st.remaining_turns.saturating_sub(1);
        }
        enemy.statuses.retain(|s| s.remaining_turns > 0);
        if dot_total > 0 {
            let res_take = dot_total.min(enemy.resistance.value);
            enemy.resistance.remove(res_take);
            let vit_take = dot_total - res_take;
            if vit_take > 0 {
                enemy.vitality.remove(vit_take);
            }
            if enemy.vitality.value <= 0 {
                enemy.status = PartyMemberStatus::Dead;
            }
        }
    }

    // 3. Check victory
    if session.status == BattleSessionStatus::Ongoing
        && !session.enemies.iter().any(|e| e.is_alive_and_ready())
    {
        finalize_victory(session, new_logs);
    }
}

fn finalize_victory(session: &mut ActiveBattleSession, new_logs: &mut Vec<CombatLogLine>) {
    session.status = BattleSessionStatus::Victory;
    let enemy_count = session.enemies.len() as i64;
    let total_enemy_power: i64 = session
        .enemies
        .iter()
        .map(|e| (e.resistance.max + e.vitality.max + e.attack_power * 4) as i64)
        .sum();
    let orbs = (total_enemy_power / 12).max(15 * enemy_count);
    let xp = ((total_enemy_power / 10) as u32).max(20 * enemy_count as u32);

    let boss_defeated = match &session.kind {
        BattleSessionKind::BossFight { boss_key } => Some(boss_key.clone()),
        _ => None,
    };
    let enemy_ids_defeated: Vec<String> = session.enemies.iter().map(|e| e.id.clone()).collect();

    session.reward_summary = BattleRewardSummary {
        orbs,
        xp,
        items: Vec::new(),
        boss_defeated,
        enemy_ids_defeated,
    };

    push_log(
        session,
        new_logs,
        CombatLogKind::Xp,
        format!("✨ Vitória! Grupo recebeu `{xp} XP` e `{orbs} ◎`."),
    );
}

fn run_enemy_phase(
    session: &mut ActiveBattleSession,
    new_logs: &mut Vec<CombatLogLine>,
    rng: &mut SplitMix64,
) {
    if session.status != BattleSessionStatus::Ongoing {
        return;
    }

    let enemy_count = session.enemies.len();
    for e_idx in 0..enemy_count {
        if session.status != BattleSessionStatus::Ongoing {
            break;
        }
        if !session.enemies[e_idx].is_alive_and_ready() {
            continue;
        }
        let intent = session.enemies[e_idx]
            .intent_hint
            .unwrap_or(EnemyIntentKind::HeavyStrike);

        if intent == EnemyIntentKind::DefendBarrier {
            let e = &mut session.enemies[e_idx];
            e.guarding = true;
            let boost = (e.barrier.max / 4).max(25);
            e.barrier.max = e.barrier.max.max(boost);
            e.barrier.add(boost);
            let name = e.name.clone();
            push_log(
                session,
                new_logs,
                CombatLogKind::System,
                format!("🛡️ **{name}** reforçou sua Barreira (+{boost})."),
            );
            continue;
        }

        let Some(target_idx) = pick_weighted_ally_target(&session.allies, rng) else {
            break;
        };
        let skill_opt = session.enemies[e_idx].skills.first().cloned();
        execute_single_strike(
            session,
            new_logs,
            rng,
            StrikeInput {
                actor_is_ally: false,
                actor_idx: e_idx,
                target_is_ally: true,
                target_idx,
                skill_id: skill_opt.as_deref(),
                combo_dmg_bonus_pct: 0,
                combo_barrier_bonus_pct: 0,
            },
        );
    }
}

pub fn resolve_battle_turn(
    session: &mut ActiveBattleSession,
    action: BattleTurnAction,
) -> Result<BattleTurnResult, BattleSessionError> {
    match session.status {
        BattleSessionStatus::Victory
        | BattleSessionStatus::DefeatHeroPermadeath
        | BattleSessionStatus::Fled => {
            return Err(BattleSessionError::BattleAlreadyEnded(session.status));
        }
        BattleSessionStatus::AwaitingRiskLifeChoice => match action {
            BattleTurnAction::AcceptRiskLife | BattleTurnAction::RefuseRiskLifeFlee => {}
            _ => return Err(BattleSessionError::AwaitingRiskLifeDecision),
        },
        BattleSessionStatus::Ongoing => {
            if matches!(
                action,
                BattleTurnAction::AcceptRiskLife | BattleTurnAction::RefuseRiskLifeFlee
            ) {
                return Err(BattleSessionError::NotAwaitingRiskLife);
            }
        }
    }

    let mut new_logs = Vec::new();
    let mut rng = SplitMix64::new(session.seed, session.turn);
    let mut combo_triggered = None;

    match action {
        BattleTurnAction::AcceptRiskLife => {
            session.risk_life_used = true;
            session.status = BattleSessionStatus::Ongoing;
            if let Some(hero) = session.allies.iter_mut().find(|a| a.is_hero()) {
                hero.ether.add(20);
                hero.attack_power = ((hero.attack_power as f64) * 1.15).round() as i32;
                let name = hero.name.clone();
                push_log(
                    session,
                    &mut new_logs,
                    CombatLogKind::System,
                    format!("🔥 **{name}** arriscou a própria vida! (+15% ATK, +20 Éter)"),
                );
            }
            if !session.pvp_manual_opponent {
                run_enemy_phase(session, &mut new_logs, &mut rng);
                apply_end_of_cycle_effects(session, &mut new_logs);
            }
        }
        BattleTurnAction::RefuseRiskLifeFlee => {
            session.status = BattleSessionStatus::Fled;
            push_log(
                session,
                &mut new_logs,
                CombatLogKind::System,
                "🏃 O Herói recusou o risco mortal e recuou da batalha antes de zerar a Vitalidade.",
            );
        }
        BattleTurnAction::Flee => {
            session.status = BattleSessionStatus::Fled;
            push_log(
                session,
                &mut new_logs,
                CombatLogKind::System,
                "🏃 O grupo recuou estrategicamente do combate.",
            );
        }
        BattleTurnAction::SwapRow { actor_id } => {
            let actor = find_fighter_mut(&mut session.allies, &mut session.enemies, &actor_id)
                .ok_or_else(|| BattleSessionError::ActorNotFound(actor_id.clone()))?;
            if !actor.is_alive_and_ready() {
                return Err(BattleSessionError::ActorCannotAct(actor.name.clone()));
            }
            actor.row = actor.row.opposite();
            let msg = format!("🔄 **{}** moveu-se para **{}**.", actor.name, actor.row);
            push_log(session, &mut new_logs, CombatLogKind::System, msg);
        }
        BattleTurnAction::ToggleBlessing { actor_id, blessing } => {
            let actor = find_fighter_mut(&mut session.allies, &mut session.enemies, &actor_id)
                .ok_or_else(|| BattleSessionError::ActorNotFound(actor_id.clone()))?;
            if !actor.is_alive_and_ready() {
                return Err(BattleSessionError::ActorCannotAct(actor.name.clone()));
            }
            let actor_name = actor.name.clone();
            if let Some(pos) = actor.blessings.iter().position(|b| *b == blessing) {
                actor.blessings.remove(pos);
                push_log(
                    session,
                    &mut new_logs,
                    CombatLogKind::System,
                    format!(
                        "✨ **{actor_name}** desativou **{}**.",
                        blessing.display_name()
                    ),
                );
            } else {
                if actor.blessings.len() >= 2 {
                    return Err(BattleSessionError::MaxBlessingsReached);
                }
                actor.blessings.push(blessing);
                push_log(
                    session,
                    &mut new_logs,
                    CombatLogKind::System,
                    format!(
                        "✨ **{actor_name}** ativou **{}**.",
                        blessing.display_name()
                    ),
                );
            }
        }
        BattleTurnAction::Guard { actor_id } => {
            let is_ally = session.allies.iter().any(|a| a.id == actor_id);
            let actor = find_fighter_mut(&mut session.allies, &mut session.enemies, &actor_id)
                .ok_or_else(|| BattleSessionError::ActorNotFound(actor_id.clone()))?;
            if !actor.is_alive_and_ready() {
                return Err(BattleSessionError::ActorCannotAct(actor.name.clone()));
            }
            actor.guarding = true;
            actor.composure = ComposureState::Standing;
            actor.balance = (actor.balance + 30).min(100);
            let name = actor.name.clone();
            push_log(
                session,
                &mut new_logs,
                CombatLogKind::System,
                format!("🛡️ **{name}** assumiu postura defensiva (-40% dano, +30 equilíbrio)."),
            );

            if is_ally && session.auto_ally_assist {
                let members: Vec<PartyMemberState> = session
                    .allies
                    .iter()
                    .map(BattleFighterSnapshot::to_party_member_summary)
                    .collect();
                if let Some(combo) = detect_party_combo(&members, false, 1.0, true) {
                    if combo.party_heal_pct > 0 {
                        for a in &mut session.allies {
                            if a.is_alive_and_ready() {
                                let heal = ((a.resistance.max * combo.party_heal_pct) / 100).max(8);
                                a.resistance.add(heal);
                            }
                        }
                        combo_triggered = Some(combo.kind);
                        session.last_combo = Some(combo.kind);
                        push_log(
                            session,
                            &mut new_logs,
                            CombatLogKind::Combo,
                            format!(
                                "{} **Combo: {}!** {}",
                                combo.kind.emoji(),
                                combo.kind.display_name(),
                                combo.description
                            ),
                        );
                    }
                }
                run_enemy_phase(session, &mut new_logs, &mut rng);
                apply_end_of_cycle_effects(session, &mut new_logs);
            } else if !is_ally && session.pvp_manual_opponent {
                apply_end_of_cycle_effects(session, &mut new_logs);
            }
        }
        BattleTurnAction::UseItem {
            actor_id,
            item_id,
            target_id,
        } => {
            let item = lookup_battle_item(&item_id)
                .ok_or_else(|| BattleSessionError::UnknownItem(item_id.clone()))?;
            let is_ally = session.allies.iter().any(|a| a.id == actor_id);
            let actor = find_fighter_mut(&mut session.allies, &mut session.enemies, &actor_id)
                .ok_or_else(|| BattleSessionError::ActorNotFound(actor_id.clone()))?;
            if !actor.is_alive_and_ready() {
                return Err(BattleSessionError::ActorCannotAct(actor.name.clone()));
            }
            let actor_name = actor.name.clone();

            let group = if is_ally {
                &mut session.allies
            } else {
                &mut session.enemies
            };
            if item.party_wide {
                for member in group.iter_mut() {
                    if member.status == PartyMemberStatus::Dead {
                        continue;
                    }
                    if member.status == PartyMemberStatus::Incapacitated
                        && item.revive_incapacitated
                    {
                        member.status = PartyMemberStatus::Ready;
                    }
                    if member.status == PartyMemberStatus::Ready {
                        member.resistance.add(item.res_heal);
                        member.vitality.add(item.vit_heal);
                        member.ether.add(item.ether_heal);
                        if item.cleanse_statuses {
                            member.statuses.clear();
                        }
                    }
                }
            } else {
                let target = group
                    .iter_mut()
                    .find(|m| m.id == target_id)
                    .ok_or_else(|| BattleSessionError::TargetNotFound(target_id.clone()))?;
                if target.status == PartyMemberStatus::Dead {
                    return Err(BattleSessionError::TargetNotFound(target_id));
                }
                if target.status == PartyMemberStatus::Incapacitated && item.revive_incapacitated {
                    target.status = PartyMemberStatus::Ready;
                }
                target.resistance.add(item.res_heal);
                target.vitality.add(item.vit_heal);
                target.ether.add(item.ether_heal);
                if item.cleanse_statuses {
                    target.statuses.clear();
                }
            }

            push_log(
                session,
                &mut new_logs,
                CombatLogKind::Heal,
                format!("🧪 **{actor_name}** usou **{}**.", item.display_name),
            );

            if is_ally && session.auto_ally_assist {
                run_enemy_phase(session, &mut new_logs, &mut rng);
                apply_end_of_cycle_effects(session, &mut new_logs);
            } else if !is_ally && session.pvp_manual_opponent {
                apply_end_of_cycle_effects(session, &mut new_logs);
            }
        }
        BattleTurnAction::BasicAttack { .. } | BattleTurnAction::UseSkill { .. } => {
            let (actor_id, target_id, skill_opt) = match action {
                BattleTurnAction::BasicAttack {
                    actor_id,
                    target_id,
                } => (actor_id, target_id, None),
                BattleTurnAction::UseSkill {
                    actor_id,
                    skill_id,
                    target_id,
                } => (actor_id, target_id, Some(skill_id)),
                _ => unreachable!(),
            };
            let is_ally = session.allies.iter().any(|a| a.id == actor_id);
            let actor_idx = if is_ally {
                session
                    .allies
                    .iter()
                    .position(|a| a.id == actor_id)
                    .ok_or_else(|| BattleSessionError::ActorNotFound(actor_id.clone()))?
            } else {
                session
                    .enemies
                    .iter()
                    .position(|e| e.id == actor_id)
                    .ok_or_else(|| BattleSessionError::ActorNotFound(actor_id.clone()))?
            };

            let actor_ref = if is_ally {
                &session.allies[actor_idx]
            } else {
                &session.enemies[actor_idx]
            };
            if !actor_ref.is_alive_and_ready() {
                return Err(BattleSessionError::ActorCannotAct(actor_ref.name.clone()));
            }

            if let Some(ref skill_id) = skill_opt {
                if !actor_ref.skills.is_empty() && !actor_ref.skills.iter().any(|s| s == skill_id) {
                    return Err(BattleSessionError::SkillNotKnown(skill_id.clone()));
                }
                let spec = lookup_skill_spec(skill_id, actor_ref.style);
                if actor_ref.ether.value < spec.ether_cost {
                    return Err(BattleSessionError::InsufficientEther {
                        required: spec.ether_cost,
                        available: actor_ref.ether.value,
                    });
                }
                let actor_mut = if is_ally {
                    &mut session.allies[actor_idx]
                } else {
                    &mut session.enemies[actor_idx]
                };
                let (imploded, implosion_dmg) =
                    spend_ether_and_overload(actor_mut, spec.ether_cost, spec.overload_gain);
                if imploded {
                    let name = actor_mut.name.clone();
                    push_log(
                        session,
                        &mut new_logs,
                        CombatLogKind::Status,
                        format!(
                            "💥 **SOBRECARGA DE ÉTER!** **{name}** implodiu e sofreu `{implosion_dmg}` de dano!"
                        ),
                    );
                }
            }

            let is_heal_skill = skill_opt
                .as_deref()
                .is_some_and(|sid| lookup_skill_spec(sid, CombatStyle::Ether).is_heal);

            let (target_is_ally, target_idx) = if is_heal_skill {
                if is_ally {
                    let idx = session
                        .allies
                        .iter()
                        .position(|a| a.id == target_id && a.is_alive_and_ready())
                        .unwrap_or(actor_idx);
                    (true, idx)
                } else {
                    let idx = session
                        .enemies
                        .iter()
                        .position(|e| e.id == target_id && e.is_alive_and_ready())
                        .unwrap_or(actor_idx);
                    (false, idx)
                }
            } else if is_ally {
                let idx = session
                    .enemies
                    .iter()
                    .position(|e| e.id == target_id && e.is_alive_and_ready())
                    .ok_or_else(|| BattleSessionError::TargetNotFound(target_id.clone()))?;
                (false, idx)
            } else {
                let idx = session
                    .allies
                    .iter()
                    .position(|a| a.id == target_id && a.is_alive_and_ready())
                    .ok_or_else(|| BattleSessionError::TargetNotFound(target_id.clone()))?;
                (true, idx)
            };

            let mut combo_dmg = 0;
            let mut combo_barrier = 0;
            if is_ally && !is_heal_skill {
                let members: Vec<PartyMemberState> = session
                    .allies
                    .iter()
                    .map(BattleFighterSnapshot::to_party_member_summary)
                    .collect();
                let target_enemy = &session.enemies[target_idx];
                let t_has_barrier = target_enemy.barrier.value > 0;
                let t_max = (target_enemy.resistance.max + target_enemy.vitality.max).max(1) as f64;
                let t_ratio =
                    (target_enemy.resistance.value + target_enemy.vitality.value) as f64 / t_max;
                if let Some(combo) = detect_party_combo(&members, t_has_barrier, t_ratio, false) {
                    combo_dmg = combo.damage_bonus_pct;
                    combo_barrier = combo.barrier_bonus_pct;
                    combo_triggered = Some(combo.kind);
                    session.last_combo = Some(combo.kind);
                    if combo.ether_refund > 0 {
                        for a in &mut session.allies {
                            if a.is_alive_and_ready() {
                                a.ether.add(combo.ether_refund);
                            }
                        }
                    }
                    push_log(
                        session,
                        &mut new_logs,
                        CombatLogKind::Combo,
                        format!(
                            "{} **Combo: {}!** {}",
                            combo.kind.emoji(),
                            combo.kind.display_name(),
                            combo.description
                        ),
                    );
                }
            }

            execute_single_strike(
                session,
                &mut new_logs,
                &mut rng,
                StrikeInput {
                    actor_is_ally: is_ally,
                    actor_idx,
                    target_is_ally,
                    target_idx,
                    skill_id: skill_opt.as_deref(),
                    combo_dmg_bonus_pct: combo_dmg,
                    combo_barrier_bonus_pct: combo_barrier,
                },
            );

            // Companions/Echoes auto-assist after Hero's attack if enabled
            if is_ally && session.auto_ally_assist && session.status == BattleSessionStatus::Ongoing
            {
                for c_idx in 0..session.allies.len() {
                    if c_idx == actor_idx || !session.allies[c_idx].is_alive_and_ready() {
                        continue;
                    }
                    let Some(e_idx) = pick_first_ready_enemy(&session.enemies) else {
                        break;
                    };
                    let comp_skill = session.allies[c_idx].skills.first().cloned();
                    let use_skill = comp_skill.as_deref().filter(|sid| {
                        let spec = lookup_skill_spec(sid, session.allies[c_idx].style);
                        !spec.is_heal && session.allies[c_idx].ether.value >= spec.ether_cost
                    });
                    if let Some(sid) = use_skill {
                        let spec = lookup_skill_spec(sid, session.allies[c_idx].style);
                        spend_ether_and_overload(
                            &mut session.allies[c_idx],
                            spec.ether_cost,
                            spec.overload_gain,
                        );
                    }
                    execute_single_strike(
                        session,
                        &mut new_logs,
                        &mut rng,
                        StrikeInput {
                            actor_is_ally: true,
                            actor_idx: c_idx,
                            target_is_ally: false,
                            target_idx: e_idx,
                            skill_id: use_skill,
                            combo_dmg_bonus_pct: 0,
                            combo_barrier_bonus_pct: 0,
                        },
                    );
                }
            }

            if !session.enemies.iter().any(|e| e.is_alive_and_ready()) {
                finalize_victory(session, &mut new_logs);
            } else if is_ally && !session.pvp_manual_opponent {
                run_enemy_phase(session, &mut new_logs, &mut rng);
                apply_end_of_cycle_effects(session, &mut new_logs);
            } else if !is_ally && session.pvp_manual_opponent {
                apply_end_of_cycle_effects(session, &mut new_logs);
            }
        }
    }

    let turn_executed = session.turn;
    if session.status == BattleSessionStatus::Ongoing {
        session.turn = session.turn.saturating_add(1);
        refresh_enemy_intents(session);
    }

    let hero_died_permadeath = session.status == BattleSessionStatus::DefeatHeroPermadeath;
    let rewards = if session.status == BattleSessionStatus::Victory {
        Some(session.reward_summary.clone())
    } else {
        None
    };

    Ok(BattleTurnResult {
        turn_executed,
        status: session.status,
        new_logs,
        combo_triggered,
        hero_died_permadeath,
        rewards,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::party::{build_companion_member, get_companion};

    fn test_hero(res: i32, vit: i32, atk: i32) -> BattleFighterSnapshot {
        BattleFighterSnapshot {
            id: "hero".into(),
            name: "Herói".into(),
            is_ally: true,
            slot: 0,
            origin: Some(PartyMemberOrigin::Hero),
            row: PartyRow::Frontline,
            style: CombatStyle::Melee,
            resistance: Attribute::new(res, res),
            vitality: Attribute::new(vit, vit),
            ether: Attribute::new(100, 100),
            barrier: Attribute::new(0, 0),
            overload: 0,
            balance: 100,
            composure: ComposureState::Standing,
            attack_power: atk,
            defense: 15,
            damage_reduction_pct: 5,
            crit_chance_pct: 10,
            accuracy_bonus: 5,
            skills: vec!["simple_cut".into(), "charge".into()],
            blessings: Vec::new(),
            anomaly_protections: Vec::new(),
            relic_passives: Vec::new(),
            statuses: Vec::new(),
            guarding: false,
            intent_hint: None,
            sprite_key: "hero".into(),
            status: PartyMemberStatus::Ready,
        }
    }

    #[test]
    fn test_party_battle_combo_barrier_shatter_and_victory_rewards() {
        let hero = test_hero(400, 150, 75);
        let yvesa = BattleFighterSnapshot::from_party_member(
            &build_companion_member(get_companion("yvesa_arcanist").unwrap(), 1, 10),
            "yvesa_arcanist".into(),
        );
        let enemy = BattleFighterSnapshot::new_enemy(
            "stone_golem",
            "Golem de Pedregulho",
            0,
            PartyRow::Frontline,
            CombatStyle::Ranged,
            180,
            60,
            50,
            80,
            24,
            10,
            vec!["charge".into()],
            "golem",
        );

        let mut session = ActiveBattleSession::new(
            "b1",
            BattleSessionKind::BossFight {
                boss_key: "garhyan".into(),
            },
            true,
            42,
            vec![],
            vec![hero, yvesa],
            vec![enemy],
        );

        let r1 = resolve_battle_turn(
            &mut session,
            BattleTurnAction::UseSkill {
                actor_id: "hero".into(),
                skill_id: "charge".into(),
                target_id: "stone_golem".into(),
            },
        )
        .unwrap();
        assert_eq!(r1.combo_triggered, Some(PartyComboKind::BarrierShatter));
        assert!(!r1.new_logs.is_empty());

        while session.status == BattleSessionStatus::Ongoing {
            resolve_battle_turn(
                &mut session,
                BattleTurnAction::BasicAttack {
                    actor_id: "hero".into(),
                    target_id: "stone_golem".into(),
                },
            )
            .unwrap();
        }
        assert_eq!(session.status, BattleSessionStatus::Victory);
        assert!(session.reward_summary.orbs > 0);
        assert!(session.reward_summary.xp > 0);
        assert_eq!(
            session.reward_summary.boss_defeated.as_deref(),
            Some("garhyan")
        );
    }

    #[test]
    fn test_hero_risk_life_and_companion_incapacitation_vs_permadeath() {
        let mut hero = test_hero(30, 120, 20);
        hero.defense = 0;
        hero.damage_reduction_pct = 0;
        let mut lyra = BattleFighterSnapshot::from_party_member(
            &build_companion_member(get_companion("lyra_vanguard").unwrap(), 1, 1),
            "lyra_vanguard".into(),
        );
        lyra.resistance = Attribute::new(10, 10);
        lyra.vitality = Attribute::new(10, 10);
        lyra.defense = 0;

        let boss = BattleFighterSnapshot::new_enemy(
            "boss",
            "Colosso",
            0,
            PartyRow::Frontline,
            CombatStyle::Ether, // advantage vs Melee
            5000,
            2000,
            100,
            0,
            60,
            0,
            vec!["icy_breath".into()],
            "golem",
        );

        let mut session = ActiveBattleSession::new(
            "b2",
            BattleSessionKind::WildEncounter,
            true,
            99,
            vec![],
            vec![hero, lyra],
            vec![boss],
        );

        // Run turns until RiskLife or Incapacitation triggers
        for _ in 0..8 {
            if session.status != BattleSessionStatus::Ongoing {
                break;
            }
            resolve_battle_turn(
                &mut session,
                BattleTurnAction::Guard {
                    actor_id: "hero".into(),
                },
            )
            .unwrap();
        }

        if session.status == BattleSessionStatus::AwaitingRiskLifeChoice {
            let r_accept =
                resolve_battle_turn(&mut session, BattleTurnAction::AcceptRiskLife).unwrap();
            assert!(!r_accept.new_logs.is_empty());
        }

        // Continue until hero dies or is defeated
        for _ in 0..15 {
            if session.status != BattleSessionStatus::Ongoing {
                break;
            }
            resolve_battle_turn(
                &mut session,
                BattleTurnAction::BasicAttack {
                    actor_id: "hero".into(),
                    target_id: "boss".into(),
                },
            )
            .unwrap();
        }
        assert_eq!(session.status, BattleSessionStatus::DefeatHeroPermadeath);
        assert_eq!(session.allies[0].status, PartyMemberStatus::Dead);
    }

    #[test]
    fn test_companion_never_permadeaths_and_pvp_manual_turns_work() {
        let hero = test_hero(400, 150, 30);
        let mut comp = BattleFighterSnapshot::from_party_member(
            &build_companion_member(get_companion("mirela_herbalist").unwrap(), 1, 1),
            "mirela_herbalist".into(),
        );
        comp.resistance = Attribute::new(5, 100);
        comp.vitality = Attribute::new(5, 100);
        comp.row = PartyRow::Frontline;
        comp.defense = 0;

        let p2 = BattleFighterSnapshot::new_enemy(
            "p2",
            "Oponente PvP",
            0,
            PartyRow::Frontline,
            CombatStyle::Melee,
            300,
            100,
            80,
            0,
            50,
            10,
            vec!["simple_cut".into()],
            "bandit",
        );

        let mut session = ActiveBattleSession::new(
            "pvp1",
            BattleSessionKind::PvpDuel {
                opponent_user_id: "u2".into(),
            },
            false,
            7,
            vec![],
            vec![hero, comp],
            vec![p2],
        );
        assert!(session.pvp_manual_opponent);

        resolve_battle_turn(
            &mut session,
            BattleTurnAction::BasicAttack {
                actor_id: "hero".into(),
                target_id: "p2".into(),
            },
        )
        .unwrap();
        resolve_battle_turn(
            &mut session,
            BattleTurnAction::BasicAttack {
                actor_id: "p2".into(),
                target_id: "mirela_herbalist".into(),
            },
        )
        .unwrap();

        assert_eq!(session.allies[1].status, PartyMemberStatus::Incapacitated);
        assert_eq!(session.status, BattleSessionStatus::Ongoing);

        // Revive companion with cure_tonic and test SwapRow / ToggleBlessing / RefuseRiskLifeFlee
        let r_item = resolve_battle_turn(
            &mut session,
            BattleTurnAction::UseItem {
                actor_id: "hero".into(),
                item_id: "cure_tonic".into(),
                target_id: "mirela_herbalist".into(),
            },
        )
        .unwrap();
        assert!(!r_item.new_logs.is_empty());
        assert_eq!(session.allies[1].status, PartyMemberStatus::Ready);

        resolve_battle_turn(
            &mut session,
            BattleTurnAction::SwapRow {
                actor_id: "hero".into(),
            },
        )
        .unwrap();
        assert_eq!(session.allies[0].row, PartyRow::Backline);

        resolve_battle_turn(
            &mut session,
            BattleTurnAction::ToggleBlessing {
                actor_id: "hero".into(),
                blessing: EtherBlessingKind::Fury,
            },
        )
        .unwrap();
        assert!(session.allies[0]
            .blessings
            .contains(&EtherBlessingKind::Fury));

        session.status = BattleSessionStatus::AwaitingRiskLifeChoice;
        let r_flee =
            resolve_battle_turn(&mut session, BattleTurnAction::RefuseRiskLifeFlee).unwrap();
        assert_eq!(r_flee.status, BattleSessionStatus::Fled);
        assert!(!r_flee.hero_died_permadeath);
    }

    #[test]
    fn test_battle_seed_is_always_bson_safe() {
        let s_zero = ActiveBattleSession::new(
            "s0",
            BattleSessionKind::WildEncounter,
            true,
            0,
            vec![],
            vec![test_hero(100, 50, 20)],
            vec![],
        );
        assert_eq!(s_zero.seed, DEFAULT_BSON_SAFE_SEED);
        assert!(s_zero.seed <= i64::MAX as u64);

        let s_high_bit = ActiveBattleSession::new(
            "s_hb",
            BattleSessionKind::WildEncounter,
            true,
            1u64 << 63,
            vec![],
            vec![test_hero(100, 50, 20)],
            vec![],
        );
        assert_eq!(s_high_bit.seed, DEFAULT_BSON_SAFE_SEED);
        assert!(s_high_bit.seed <= i64::MAX as u64);

        let s_max = ActiveBattleSession::new(
            "s_max",
            BattleSessionKind::WildEncounter,
            true,
            u64::MAX,
            vec![],
            vec![test_hero(100, 50, 20)],
            vec![],
        );
        assert_eq!(s_max.seed, i64::MAX as u64);
        assert!(s_max.seed <= i64::MAX as u64);

        // Even direct struct construction with seed = u64::MAX serializes as signed i64 <= i64::MAX
        let mut direct = s_max;
        direct.seed = u64::MAX;
        let mut captured_seed_i64: Option<i64> = None;

        struct SeedCapture<'a>(&'a mut Option<i64>);
        impl<'a> serde::ser::Serializer for SeedCapture<'a> {
            type Ok = ();
            type Error = serde::de::value::Error;
            type SerializeSeq = serde::ser::Impossible<(), Self::Error>;
            type SerializeTuple = serde::ser::Impossible<(), Self::Error>;
            type SerializeTupleStruct = serde::ser::Impossible<(), Self::Error>;
            type SerializeTupleVariant = serde::ser::Impossible<(), Self::Error>;
            type SerializeMap = serde::ser::Impossible<(), Self::Error>;
            type SerializeStruct = StructCapture<'a>;
            type SerializeStructVariant = serde::ser::Impossible<(), Self::Error>;

            fn serialize_bool(self, _: bool) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_i8(self, _: i8) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_i16(self, _: i16) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_i32(self, _: i32) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_i64(self, v: i64) -> Result<(), Self::Error> {
                *self.0 = Some(v);
                Ok(())
            }
            fn serialize_u8(self, _: u8) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_u16(self, _: u16) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_u32(self, _: u32) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_u64(self, _: u64) -> Result<(), Self::Error> {
                panic!("seed must serialize as i64, not u64");
            }
            fn serialize_f32(self, _: f32) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_f64(self, _: f64) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_char(self, _: char) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_str(self, _: &str) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_bytes(self, _: &[u8]) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_none(self) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_some<T: ?Sized + serde::Serialize>(
                self,
                _: &T,
            ) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_unit(self) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_unit_struct(self, _: &'static str) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_unit_variant(
                self,
                _: &'static str,
                _: u32,
                _: &'static str,
            ) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_newtype_struct<T: ?Sized + serde::Serialize>(
                self,
                _: &'static str,
                _: &T,
            ) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_newtype_variant<T: ?Sized + serde::Serialize>(
                self,
                _: &'static str,
                _: u32,
                _: &'static str,
                _: &T,
            ) -> Result<(), Self::Error> {
                Ok(())
            }
            fn serialize_seq(self, _: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
                unreachable!()
            }
            fn serialize_tuple(self, _: usize) -> Result<Self::SerializeTuple, Self::Error> {
                unreachable!()
            }
            fn serialize_tuple_struct(
                self,
                _: &'static str,
                _: usize,
            ) -> Result<Self::SerializeTupleStruct, Self::Error> {
                unreachable!()
            }
            fn serialize_tuple_variant(
                self,
                _: &'static str,
                _: u32,
                _: &'static str,
                _: usize,
            ) -> Result<Self::SerializeTupleVariant, Self::Error> {
                unreachable!()
            }
            fn serialize_map(self, _: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
                unreachable!()
            }
            fn serialize_struct(
                self,
                _: &'static str,
                _: usize,
            ) -> Result<Self::SerializeStruct, Self::Error> {
                Ok(StructCapture(self.0))
            }
            fn serialize_struct_variant(
                self,
                _: &'static str,
                _: u32,
                _: &'static str,
                _: usize,
            ) -> Result<Self::SerializeStructVariant, Self::Error> {
                unreachable!()
            }
        }
        struct StructCapture<'a>(&'a mut Option<i64>);
        impl<'a> serde::ser::SerializeStruct for StructCapture<'a> {
            type Ok = ();
            type Error = serde::de::value::Error;
            fn serialize_field<T: ?Sized + serde::Serialize>(
                &mut self,
                key: &'static str,
                value: &T,
            ) -> Result<(), Self::Error> {
                if key == "seed" {
                    let mut inner = None;
                    value.serialize(SeedCapture(&mut inner))?;
                    *self.0 = inner;
                }
                Ok(())
            }
            fn end(self) -> Result<(), Self::Error> {
                Ok(())
            }
        }

        serde::Serialize::serialize(&direct, SeedCapture(&mut captured_seed_i64)).unwrap();
        assert_eq!(captured_seed_i64, Some(i64::MAX));

        use crate::account::test_serde::Val;
        let dec_u64 = deserialize_bson_safe_seed(Val::U64(u64::MAX)).unwrap();
        assert_eq!(dec_u64, i64::MAX as u64);
        let dec_i64 = deserialize_bson_safe_seed(Val::I64(12345)).unwrap();
        assert_eq!(dec_i64, 12345);
        let dec_neg = deserialize_bson_safe_seed(Val::I64(-1)).unwrap();
        assert_eq!(dec_neg, i64::MAX as u64);
    }
}
