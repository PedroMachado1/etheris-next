use std::fmt::Display;

use etheris_common::{clear_string, Attribute};
use serde::{Deserialize, Serialize};

use crate::{
    account::{AccountState, FallenCharacterSummary},
    equipment::CombatStyle,
    factions::{check_companion_unlock, FactionId},
    world::RegionId,
};

pub const MAX_PARTY_SIZE: usize = 4;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum PartyRow {
    #[default]
    Frontline,
    Backline,
}

impl PartyRow {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Frontline => "Linha de Frente",
            Self::Backline => "Retaguarda",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Frontline => "Frente",
            Self::Backline => "Fundo",
        }
    }

    pub const fn opposite(self) -> Self {
        match self {
            Self::Frontline => Self::Backline,
            Self::Backline => Self::Frontline,
        }
    }

    pub fn from_str_flexible(input: &str) -> Option<Self> {
        let norm = clear_string(input.trim()).replace(['-', '_'], " ");
        match norm.as_str() {
            "frontline" | "front" | "frente" | "linha de frente" | "vanguarda" => {
                Some(Self::Frontline)
            }
            "backline" | "back" | "fundo" | "retaguarda" | "tras" => Some(Self::Backline),
            _ => None,
        }
    }
}

impl Display for PartyRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PartyMemberOrigin {
    #[default]
    Hero,
    Companion {
        companion_id: String,
    },
    LineageEcho {
        fallen_character_id: String,
        generation: u32,
    },
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum PartyMemberStatus {
    #[default]
    Ready,
    Incapacitated,
    Dead,
}

impl PartyMemberStatus {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Ready => "Pronto",
            Self::Incapacitated => "Incapacitado",
            Self::Dead => "Morto",
        }
    }

    pub const fn is_ready(self) -> bool {
        matches!(self, Self::Ready)
    }
}

impl Display for PartyMemberStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompanionDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub style: CombatStyle,
    pub preferred_row: PartyRow,
    pub starting_region: RegionId,
    pub lore: &'static str,
    pub skills: &'static [&'static str],
    pub base_resistance: i32,
    pub base_vitality: i32,
    pub base_ether: i32,
    pub base_attack: i32,
    pub base_defense: i32,
    pub recruit_cost_orbs: i64,
    pub faction_affinity: Option<FactionId>,
}

pub const ALL_COMPANIONS: &[CompanionDefinition] = &[
    CompanionDefinition {
        id: "lyra_vanguard",
        name: "Lyra",
        title: "A Vanguarda de Bronze",
        style: CombatStyle::Melee,
        preferred_row: PartyRow::Frontline,
        starting_region: RegionId::Greenagis,
        lore: "Ex-sentinelada das muralhas de Greenagis que protege recrutas contra as feras das catacumbas.",
        skills: &[
            "charge",
            "defensive_jump",
            "instinctive_reaction",
            "resplendent_punch",
        ],
        base_resistance: 220,
        base_vitality: 80,
        base_ether: 45,
        base_attack: 26,
        base_defense: 18,
        recruit_cost_orbs: 150,
        faction_affinity: Some(FactionId::MetrolisOrder),
    },
    CompanionDefinition {
        id: "kaelen_stalker",
        name: "Kaelen",
        title: "O Espreitador das Sombras",
        style: CombatStyle::Ranged,
        preferred_row: PartyRow::Backline,
        starting_region: RegionId::Gloomwood,
        lore: "Batedor dissidente dos Retalhadores que prefere abater alvos à distância antes que alcancem sua lâmina.",
        skills: &["simple_cut", "icy_shot", "paralyzing_bet", "tornado_kick"],
        base_resistance: 185,
        base_vitality: 65,
        base_ether: 60,
        base_attack: 34,
        base_defense: 12,
        recruit_cost_orbs: 350,
        faction_affinity: Some(FactionId::Shredders),
    },
    CompanionDefinition {
        id: "yvesa_arcanist",
        name: "Yvesa",
        title: "A Arcanista do Éter",
        style: CombatStyle::Ether,
        preferred_row: PartyRow::Backline,
        starting_region: RegionId::Ethergrove,
        lore: "Estudiosa de Ethergrove que tece correntes de éter puro para curar aliados e romper barreiras.",
        skills: &["ether_flow", "icy_breath", "wound_healing", "water_blessing"],
        base_resistance: 190,
        base_vitality: 68,
        base_ether: 120,
        base_attack: 38,
        base_defense: 14,
        recruit_cost_orbs: 650,
        faction_affinity: Some(FactionId::EtherGuardians),
    },
    CompanionDefinition {
        id: "drson_breaker",
        name: "Dr. Son",
        title: "O Quebra-Escudos",
        style: CombatStyle::Melee,
        preferred_row: PartyRow::Frontline,
        starting_region: RegionId::Wornpeaks,
        lore: "Veterano das minas de Wornpeaks especializado em demolir armaduras pesadas e derrubar colossos.",
        skills: &["earthquake", "suplex", "thermal_fists", "overcoming"],
        base_resistance: 290,
        base_vitality: 105,
        base_ether: 55,
        base_attack: 42,
        base_defense: 24,
        recruit_cost_orbs: 550,
        faction_affinity: None,
    },
    CompanionDefinition {
        id: "mirela_herbalist",
        name: "Mirela",
        title: "A Herborista Errante",
        style: CombatStyle::Ether,
        preferred_row: PartyRow::Backline,
        starting_region: RegionId::Emerelis,
        lore: "Alquimista das planícies de Emerelis que combina toxinas botânicas com tônicos de campo.",
        skills: &["wound_healing", "refresh", "poisonous_gas", "water_jet"],
        base_resistance: 175,
        base_vitality: 62,
        base_ether: 90,
        base_attack: 24,
        base_defense: 13,
        recruit_cost_orbs: 220,
        faction_affinity: Some(FactionId::MetrolisOrder),
    },
    CompanionDefinition {
        id: "tharek_nomad",
        name: "Tharek",
        title: "O Nômade das Dunas",
        style: CombatStyle::Ranged,
        preferred_row: PartyRow::Backline,
        starting_region: RegionId::Sunreach,
        lore: "Atirador das savanas e desertos entre Sunreach e Tenypt, mestre em rajadas térmicas e controle de área.",
        skills: &["flaming_ball", "icy_shot", "cyclone_push", "fire_punch"],
        base_resistance: 215,
        base_vitality: 78,
        base_ether: 75,
        base_attack: 36,
        base_defense: 16,
        recruit_cost_orbs: 420,
        faction_affinity: None,
    },
    CompanionDefinition {
        id: "seraphina_knight",
        name: "Seraphina",
        title: "Cavaleira da Ordem",
        style: CombatStyle::Melee,
        preferred_row: PartyRow::Frontline,
        starting_region: RegionId::SwordTown,
        lore: "Campeã da guarda de Sword Town cujo escudo refletivo sustenta linhas inteiras diante de bosses.",
        skills: &[
            "simple_cut",
            "mirror_damage",
            "resplendent_punch",
            "final_crucifix",
        ],
        base_resistance: 310,
        base_vitality: 110,
        base_ether: 70,
        base_attack: 44,
        base_defense: 28,
        recruit_cost_orbs: 800,
        faction_affinity: Some(FactionId::MetrolisOrder),
    },
    CompanionDefinition {
        id: "nyx_apostate",
        name: "Nyx",
        title: "A Apóstata do Véu",
        style: CombatStyle::Ether,
        preferred_row: PartyRow::Backline,
        starting_region: RegionId::Icefields,
        lore: "Desertores do Culto da Abnegação temem Nyx: ela domina artes sombrias do Véu sem ceder à loucura.",
        skills: &["ether_shadow", "cursed_blood", "atomic_hollow", "yinyang"],
        base_resistance: 270,
        base_vitality: 95,
        base_ether: 140,
        base_attack: 52,
        base_defense: 20,
        recruit_cost_orbs: 1100,
        faction_affinity: Some(FactionId::AbnegationCult),
    },
];

pub fn get_companion(id: &str) -> Option<&'static CompanionDefinition> {
    ALL_COMPANIONS.iter().find(|c| c.id == id)
}

pub fn find_companion_flexible(query: &str) -> Option<&'static CompanionDefinition> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(exact) = get_companion(trimmed) {
        return Some(exact);
    }
    let norm = clear_string(trimmed).replace(['-', '_'], " ");
    ALL_COMPANIONS
        .iter()
        .find(|c| clear_string(c.id).replace('_', " ") == norm || clear_string(c.name) == norm)
        .or_else(|| {
            ALL_COMPANIONS.iter().find(|c| {
                clear_string(c.name).contains(&norm)
                    || clear_string(c.title).contains(&norm)
                    || clear_string(c.id).contains(&norm)
            })
        })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartyMemberState {
    pub slot: u8,
    pub id: String,
    pub name: String,
    pub origin: PartyMemberOrigin,
    #[serde(default)]
    pub row: PartyRow,
    #[serde(default)]
    pub status: PartyMemberStatus,
    #[serde(default)]
    pub style: CombatStyle,
    #[serde(default)]
    pub level: u32,
    pub resistance: Attribute,
    pub vitality: Attribute,
    pub ether: Attribute,
    #[serde(default)]
    pub attack_power: i32,
    #[serde(default)]
    pub defense: i32,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub portrait_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PartyState {
    #[serde(default)]
    pub hero_slot: u8,
    #[serde(default)]
    pub members: Vec<PartyMemberState>,
    #[serde(default)]
    pub recruited_companions: Vec<String>,
    #[serde(default)]
    pub recruited_echo_ids: Vec<String>,
}

impl PartyState {
    pub fn with_hero(mut hero: PartyMemberState) -> Self {
        hero.slot = 0;
        hero.origin = PartyMemberOrigin::Hero;
        Self {
            hero_slot: 0,
            members: vec![hero],
            recruited_companions: Vec::new(),
            recruited_echo_ids: Vec::new(),
        }
    }

    pub fn active_count(&self) -> usize {
        self.members.len()
    }

    pub fn ready_members(&self) -> Vec<&PartyMemberState> {
        self.members
            .iter()
            .filter(|m| m.status.is_ready())
            .collect()
    }

    pub fn has_member(&self, id: &str) -> bool {
        self.members.iter().any(|m| m.id == id)
    }

    pub fn has_living_frontline(&self) -> bool {
        has_living_frontline(&self.members)
    }
}

pub fn has_living_frontline(members: &[PartyMemberState]) -> bool {
    members
        .iter()
        .any(|m| m.status.is_ready() && m.row == PartyRow::Frontline)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FormationModifiers {
    pub row: PartyRow,
    pub style: CombatStyle,
    pub frontline_stands: bool,
    pub damage_multiplier: f64,
    pub physical_mitigation_bonus: f64,
    pub melee_protection_while_frontline_stands: f64,
    pub aggro_weight: u32,
}

pub fn compute_formation_modifiers(
    row: PartyRow,
    style: CombatStyle,
    frontline_stands: bool,
) -> FormationModifiers {
    match row {
        PartyRow::Frontline => {
            let damage_multiplier = match style {
                CombatStyle::Melee => 1.15,
                CombatStyle::Ranged | CombatStyle::Ether => 1.00,
            };
            FormationModifiers {
                row,
                style,
                frontline_stands,
                damage_multiplier,
                physical_mitigation_bonus: 0.15,
                melee_protection_while_frontline_stands: 0.0,
                aggro_weight: 3,
            }
        }
        PartyRow::Backline => {
            let damage_multiplier = match style {
                CombatStyle::Melee => 0.75,
                CombatStyle::Ranged | CombatStyle::Ether => 1.15,
            };
            FormationModifiers {
                row,
                style,
                frontline_stands,
                damage_multiplier,
                physical_mitigation_bonus: 0.0,
                melee_protection_while_frontline_stands: if frontline_stands { 0.25 } else { 0.0 },
                aggro_weight: 1,
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PartyComboKind {
    BarrierShatter,
    SynchronizedFlank,
    EtherealResonance,
    LivingBulwark,
    CoordinatedExecution,
}

impl PartyComboKind {
    pub const ALL: [Self; 5] = [
        Self::BarrierShatter,
        Self::SynchronizedFlank,
        Self::EtherealResonance,
        Self::LivingBulwark,
        Self::CoordinatedExecution,
    ];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::BarrierShatter => "Quebra-Barreira Sincronizada",
            Self::SynchronizedFlank => "Flanqueio Sincronizado",
            Self::EtherealResonance => "Ressonância Etérea",
            Self::LivingBulwark => "Baluarte Vivo",
            Self::CoordinatedExecution => "Execução Coordenada",
        }
    }

    pub const fn emoji(self) -> &'static str {
        match self {
            Self::BarrierShatter => "💥",
            Self::SynchronizedFlank => "⚡",
            Self::EtherealResonance => "🔮",
            Self::LivingBulwark => "🛡️",
            Self::CoordinatedExecution => "🎯",
        }
    }
}

impl Display for PartyComboKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PartyComboReport {
    pub kind: PartyComboKind,
    pub damage_bonus_pct: i32,
    pub barrier_bonus_pct: i32,
    pub ether_refund: i32,
    pub party_heal_pct: i32,
    pub description: &'static str,
}

pub fn detect_party_combo(
    members: &[PartyMemberState],
    target_has_barrier: bool,
    target_hp_ratio: f64,
    any_guarding: bool,
) -> Option<PartyComboReport> {
    let ready: Vec<&PartyMemberState> = members.iter().filter(|m| m.status.is_ready()).collect();
    if ready.len() < 2 {
        return None;
    }

    let frontline_count = ready
        .iter()
        .filter(|m| m.row == PartyRow::Frontline)
        .count();
    let backline_count = ready.iter().filter(|m| m.row == PartyRow::Backline).count();
    let melee_count = ready
        .iter()
        .filter(|m| m.style == CombatStyle::Melee)
        .count();
    let ranged_count = ready
        .iter()
        .filter(|m| m.style == CombatStyle::Ranged)
        .count();
    let ether_count = ready
        .iter()
        .filter(|m| m.style == CombatStyle::Ether)
        .count();

    if target_has_barrier && frontline_count >= 1 && (ranged_count + ether_count) >= 1 {
        return Some(PartyComboReport {
            kind: PartyComboKind::BarrierShatter,
            damage_bonus_pct: 15,
            barrier_bonus_pct: 40,
            ether_refund: 0,
            party_heal_pct: 0,
            description: "Vanguarda e retaguarda atacam em uníssono, estilhaçando Barreiras inimigas (+40% dano em Barreira).",
        });
    }

    if target_hp_ratio <= 0.40 && ready.len() >= 3 {
        return Some(PartyComboReport {
            kind: PartyComboKind::CoordinatedExecution,
            damage_bonus_pct: 30,
            barrier_bonus_pct: 0,
            ether_refund: 0,
            party_heal_pct: 0,
            description:
                "Todo o grupo converge contra o alvo enfraquecido (+30% dano de execução).",
        });
    }

    if any_guarding && frontline_count >= 2 {
        return Some(PartyComboReport {
            kind: PartyComboKind::LivingBulwark,
            damage_bonus_pct: 0,
            barrier_bonus_pct: 0,
            ether_refund: 4,
            party_heal_pct: 8,
            description: "Múltiplos defensores na Linha de Frente erguem um Baluarte Vivo (+8% cura de Resistência).",
        });
    }

    if ether_count >= 2 {
        return Some(PartyComboReport {
            kind: PartyComboKind::EtherealResonance,
            damage_bonus_pct: 20,
            barrier_bonus_pct: 15,
            ether_refund: 10,
            party_heal_pct: 0,
            description:
                "Fluxos etéreos convergem em Ressonância (+20% dano e +10 Éter restaurado).",
        });
    }

    if (melee_count >= 1 && ranged_count >= 1) || (frontline_count >= 1 && backline_count >= 1) {
        return Some(PartyComboReport {
            kind: PartyComboKind::SynchronizedFlank,
            damage_bonus_pct: 22,
            barrier_bonus_pct: 10,
            ether_refund: 0,
            party_heal_pct: 0,
            description: "Pressão cruzada de frente e flanco abre brechas na defesa (+22% dano).",
        });
    }

    Some(PartyComboReport {
        kind: PartyComboKind::CoordinatedExecution,
        damage_bonus_pct: 15,
        barrier_bonus_pct: 0,
        ether_refund: 0,
        party_heal_pct: 0,
        description: "Ataque coordenado do grupo (+15% dano).",
    })
}

pub fn build_companion_member(
    def: &CompanionDefinition,
    slot: u8,
    hero_level: u32,
) -> PartyMemberState {
    let level = hero_level.max(1);
    let scale = 1.0 + ((level.saturating_sub(1) as f64) * 0.08);
    let max_res = ((def.base_resistance as f64) * scale).round() as i32;
    let max_vit = ((def.base_vitality as f64) * scale).round() as i32;
    let max_ether =
        ((def.base_ether as f64) * (1.0 + (level.saturating_sub(1) as f64) * 0.05)).round() as i32;
    let atk = ((def.base_attack as f64) * scale).round() as i32;
    let def_stat = ((def.base_defense as f64) * scale).round() as i32;

    PartyMemberState {
        slot,
        id: def.id.to_string(),
        name: format!("{}, {}", def.name, def.title),
        origin: PartyMemberOrigin::Companion {
            companion_id: def.id.to_string(),
        },
        row: def.preferred_row,
        status: PartyMemberStatus::Ready,
        style: def.style,
        level,
        resistance: Attribute::new(max_res, max_res),
        vitality: Attribute::new(max_vit, max_vit),
        ether: Attribute::new(max_ether, max_ether),
        attack_power: atk,
        defense: def_stat,
        skills: def.skills.iter().map(|s| (*s).to_string()).collect(),
        portrait_key: Some(def.id.to_string()),
    }
}

pub fn build_echo_member_from_fallen(
    fallen: &FallenCharacterSummary,
    slot: u8,
    row: PartyRow,
) -> PartyMemberState {
    let pl = fallen.power_level.max(20) as i32;
    let gen_bonus = 1.0 + ((fallen.generation.saturating_sub(1) as f64) * 0.05).min(0.40);
    let max_res = (((150 + pl * 2) as f64) * gen_bonus).round() as i32;
    let max_vit = (((60 + (pl / 2)) as f64) * gen_bonus).round() as i32;
    let max_ether = (((50 + (pl / 3)) as f64) * gen_bonus).round() as i32;
    let attack_power = (((18 + (pl / 4)) as f64) * gen_bonus).round() as i32;
    let defense = (((10 + (pl / 8)) as f64) * gen_bonus).round() as i32;
    let level = ((pl / 18) as u32).max(1);

    let skills = if fallen.skills.is_empty() {
        match fallen.style {
            CombatStyle::Melee => vec![
                "simple_cut".into(),
                "charge".into(),
                "resplendent_punch".into(),
            ],
            CombatStyle::Ranged => vec![
                "icy_shot".into(),
                "flaming_ball".into(),
                "cyclone_push".into(),
            ],
            CombatStyle::Ether => vec![
                "ether_flow".into(),
                "icy_breath".into(),
                "atomic_hollow".into(),
            ],
        }
    } else {
        fallen.skills.clone()
    };

    PartyMemberState {
        slot,
        id: format!("echo:{}", fallen.character_id),
        name: format!("Eco de {} (Gen {})", fallen.name, fallen.generation),
        origin: PartyMemberOrigin::LineageEcho {
            fallen_character_id: fallen.character_id.clone(),
            generation: fallen.generation,
        },
        row,
        status: PartyMemberStatus::Ready,
        style: fallen.style,
        level,
        resistance: Attribute::new(max_res, max_res),
        vitality: Attribute::new(max_vit, max_vit),
        ether: Attribute::new(max_ether, max_ether),
        attack_power,
        defense,
        skills,
        portrait_key: None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PartyError {
    CompanionNotFound(String),
    CompanionLocked(String),
    AlreadyRecruited(String),
    NotRecruited(String),
    EchoNotFound(String),
    PartyFull,
    MemberNotFound(String),
    CannotRemoveHero,
    InsufficientOrbs { required: i64, available: i64 },
}

impl Display for PartyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CompanionNotFound(q) => write!(f, "Companheiro `{q}` não encontrado."),
            Self::CompanionLocked(reason) => write!(f, "Companheiro bloqueado: {reason}"),
            Self::AlreadyRecruited(name) => write!(f, "**{name}** já foi recrutado."),
            Self::NotRecruited(name) => write!(f, "**{name}** ainda não faz parte do seu elenco."),
            Self::EchoNotFound(id) => {
                write!(f, "Eco de linhagem `{id}` não encontrado nos registros caídos.")
            }
            Self::PartyFull => write!(
                f,
                "O grupo já atingiu o limite máximo de {MAX_PARTY_SIZE} membros."
            ),
            Self::MemberNotFound(id) => write!(f, "Membro `{id}` não está no grupo ativo."),
            Self::CannotRemoveHero => write!(f, "O Herói principal não pode ser removido do grupo."),
            Self::InsufficientOrbs {
                required,
                available,
            } => write!(
                f,
                "Orbs insuficientes para recrutar (necessário `{required} ◎`, disponível `{available} ◎`)."
            ),
        }
    }
}

impl std::error::Error for PartyError {}

fn next_free_slot(party: &PartyState) -> Option<u8> {
    (0..MAX_PARTY_SIZE as u8).find(|slot| !party.members.iter().any(|m| m.slot == *slot))
}

pub fn recruit_companion(
    account: &AccountState,
    party: &mut PartyState,
    companion_id: &str,
    available_orbs: i64,
    hero_level: u32,
    defeated_bosses: &[String],
) -> Result<i64, PartyError> {
    let def = get_companion(companion_id)
        .ok_or_else(|| PartyError::CompanionNotFound(companion_id.to_string()))?;

    if party.recruited_companions.iter().any(|id| id == def.id) {
        return Err(PartyError::AlreadyRecruited(def.name.to_string()));
    }

    let unlock = check_companion_unlock(account, def, defeated_bosses);
    if !unlock.unlocked {
        return Err(PartyError::CompanionLocked(unlock.reason));
    }

    if available_orbs < def.recruit_cost_orbs {
        return Err(PartyError::InsufficientOrbs {
            required: def.recruit_cost_orbs,
            available: available_orbs,
        });
    }

    party.recruited_companions.push(def.id.to_string());
    if let Some(slot) = next_free_slot(party) {
        if !party.has_member(def.id) {
            party
                .members
                .push(build_companion_member(def, slot, hero_level));
        }
    }

    Ok(def.recruit_cost_orbs)
}

pub fn add_companion_to_party(
    party: &mut PartyState,
    companion_id: &str,
    row_override: Option<PartyRow>,
    hero_level: u32,
) -> Result<(), PartyError> {
    let def = get_companion(companion_id)
        .ok_or_else(|| PartyError::CompanionNotFound(companion_id.to_string()))?;

    if !party.recruited_companions.iter().any(|id| id == def.id) {
        return Err(PartyError::NotRecruited(def.name.to_string()));
    }

    if party.has_member(def.id) {
        return Ok(());
    }

    let slot = next_free_slot(party).ok_or(PartyError::PartyFull)?;
    let mut member = build_companion_member(def, slot, hero_level);
    if let Some(row) = row_override {
        member.row = row;
    }
    party.members.push(member);
    Ok(())
}

pub fn summon_lineage_echo(
    account: &AccountState,
    party: &mut PartyState,
    fallen_character_id: &str,
    row: PartyRow,
) -> Result<(), PartyError> {
    let fallen = account
        .fallen_characters
        .iter()
        .find(|f| f.character_id == fallen_character_id)
        .ok_or_else(|| PartyError::EchoNotFound(fallen_character_id.to_string()))?;

    let echo_member_id = format!("echo:{}", fallen.character_id);
    if party.has_member(&echo_member_id) {
        return Ok(());
    }

    let slot = next_free_slot(party).ok_or(PartyError::PartyFull)?;
    if !party
        .recruited_echo_ids
        .iter()
        .any(|id| id == fallen_character_id)
    {
        party
            .recruited_echo_ids
            .push(fallen_character_id.to_string());
    }
    party
        .members
        .push(build_echo_member_from_fallen(fallen, slot, row));
    Ok(())
}

pub fn remove_party_member(
    party: &mut PartyState,
    member_id: &str,
) -> Result<PartyMemberState, PartyError> {
    let pos = party
        .members
        .iter()
        .position(|m| m.id == member_id)
        .ok_or_else(|| PartyError::MemberNotFound(member_id.to_string()))?;

    if matches!(party.members[pos].origin, PartyMemberOrigin::Hero) {
        return Err(PartyError::CannotRemoveHero);
    }

    Ok(party.members.remove(pos))
}

pub fn set_member_row(
    party: &mut PartyState,
    member_id: &str,
    row: PartyRow,
) -> Result<(), PartyError> {
    let member = party
        .members
        .iter_mut()
        .find(|m| m.id == member_id)
        .ok_or_else(|| PartyError::MemberNotFound(member_id.to_string()))?;
    member.row = row;
    Ok(())
}

pub fn revive_incapacitated_members(party: &mut PartyState, restore_fraction: f64) -> usize {
    let frac = restore_fraction.clamp(0.10, 1.0);
    let mut revived = 0usize;
    for member in &mut party.members {
        if matches!(member.origin, PartyMemberOrigin::Hero) {
            continue;
        }
        if member.status == PartyMemberStatus::Incapacitated {
            member.status = PartyMemberStatus::Ready;
            member.resistance.value =
                ((member.resistance.max as f64) * frac).round().max(1.0) as i32;
            member.vitality.value = ((member.vitality.max as f64) * frac).round().max(1.0) as i32;
            member.ether.value = ((member.ether.max as f64) * frac).round().max(1.0) as i32;
            revived += 1;
        }
    }
    revived
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use chrono::Utc;

    use super::*;
    use crate::factions::adjust_faction_reputation;

    fn mock_hero() -> PartyMemberState {
        PartyMemberState {
            slot: 0,
            id: "hero".to_string(),
            name: "Herói".to_string(),
            origin: PartyMemberOrigin::Hero,
            row: PartyRow::Frontline,
            status: PartyMemberStatus::Ready,
            style: CombatStyle::Melee,
            level: 10,
            resistance: Attribute::new(300, 300),
            vitality: Attribute::new(100, 100),
            ether: Attribute::new(80, 80),
            attack_power: 40,
            defense: 20,
            skills: vec!["simple_cut".into()],
            portrait_key: None,
        }
    }

    #[test]
    fn test_all_8_companions_unique_ids_and_lookup() {
        assert_eq!(ALL_COMPANIONS.len(), 8);
        let mut ids = HashSet::new();
        for c in ALL_COMPANIONS {
            assert!(ids.insert(c.id), "Duplicate companion id: {}", c.id);
            assert!(!c.skills.is_empty());
            assert_eq!(find_companion_flexible(c.name).map(|x| x.id), Some(c.id));
        }
        assert!(find_companion_flexible("lyra").is_some());
        assert!(find_companion_flexible("nyx").is_some());
    }

    #[test]
    fn test_formation_modifiers_frontline_and_backline() {
        let front_melee =
            compute_formation_modifiers(PartyRow::Frontline, CombatStyle::Melee, true);
        assert!((front_melee.damage_multiplier - 1.15).abs() < 1e-6);
        assert!((front_melee.physical_mitigation_bonus - 0.15).abs() < 1e-6);
        assert_eq!(front_melee.aggro_weight, 3);

        let back_ranged =
            compute_formation_modifiers(PartyRow::Backline, CombatStyle::Ranged, true);
        assert!((back_ranged.damage_multiplier - 1.15).abs() < 1e-6);
        assert!((back_ranged.melee_protection_while_frontline_stands - 0.25).abs() < 1e-6);

        let back_melee = compute_formation_modifiers(PartyRow::Backline, CombatStyle::Melee, false);
        assert!((back_melee.damage_multiplier - 0.75).abs() < 1e-6);
        assert!((back_melee.melee_protection_while_frontline_stands - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_party_recruitment_echo_summoning_and_combos() {
        let mut acc = AccountState::new("u1".into());
        acc.fallen_characters.push(FallenCharacterSummary {
            character_id: "fallen_1".into(),
            name: "Aldric".into(),
            generation: 1,
            power_level: 160,
            age: 24,
            cause: "Boss".into(),
            defeated_bosses: vec!["garhyan".into()],
            died_at: Utc::now(),
            points_awarded: 90,
            style: CombatStyle::Ether,
            skills: vec!["ether_flow".into(), "atomic_hollow".into()],
            appearance_summary: Some("Manto azul".into()),
        });
        adjust_faction_reputation(&mut acc, FactionId::EtherGuardians, 150, false);

        let mut party = PartyState::with_hero(mock_hero());
        let cost1 = recruit_companion(&acc, &mut party, "lyra_vanguard", 2000, 10, &[]).unwrap();
        assert_eq!(cost1, 150);
        let cost2 = recruit_companion(&acc, &mut party, "yvesa_arcanist", 2000, 10, &[]).unwrap();
        assert_eq!(cost2, 650);

        summon_lineage_echo(&acc, &mut party, "fallen_1", PartyRow::Backline).unwrap();
        assert_eq!(party.active_count(), 4);

        // 5th member fails because party max is 4
        recruit_companion(&acc, &mut party, "mirela_herbalist", 2000, 10, &[]).unwrap();
        assert!(matches!(
            add_companion_to_party(&mut party, "mirela_herbalist", None, 10),
            Err(PartyError::PartyFull)
        ));

        // Barrier shatter when Frontline + Backline Ether/Ranged face a barrier
        let c_barrier = detect_party_combo(&party.members, true, 1.0, false).unwrap();
        assert_eq!(c_barrier.kind, PartyComboKind::BarrierShatter);

        // Coordinated execution when 3+ ready face <= 40% HP without barrier
        let c_exec = detect_party_combo(&party.members, false, 0.35, false).unwrap();
        assert_eq!(c_exec.kind, PartyComboKind::CoordinatedExecution);

        // Living bulwark when 2 frontline defend
        let c_bulwark = detect_party_combo(&party.members, false, 0.90, true).unwrap();
        assert_eq!(c_bulwark.kind, PartyComboKind::LivingBulwark);

        // Removing Hero is forbidden, removing companion works
        assert!(matches!(
            remove_party_member(&mut party, "hero"),
            Err(PartyError::CannotRemoveHero)
        ));
        let removed = remove_party_member(&mut party, "lyra_vanguard").unwrap();
        assert_eq!(removed.id, "lyra_vanguard");

        // Incapacitated companion revival
        party.members[1].status = PartyMemberStatus::Incapacitated;
        party.members[1].resistance.value = 0;
        assert_eq!(revive_incapacitated_members(&mut party, 0.5), 1);
        assert_eq!(party.members[1].status, PartyMemberStatus::Ready);
        assert!(party.members[1].resistance.value > 0);
    }
}
