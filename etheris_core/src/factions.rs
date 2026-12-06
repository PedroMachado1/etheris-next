use std::{collections::BTreeMap, fmt::Display};

use chrono::Utc;
use etheris_common::clear_string;
use serde::{Deserialize, Serialize};

use crate::{
    account::AccountState, event_log::EventLogKind, party::CompanionDefinition, world::RegionId,
};

pub const MIN_FACTION_REPUTATION: i32 = -1000;
pub const MAX_FACTION_REPUTATION: i32 = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FactionId {
    MetrolisOrder,
    Shredders,
    EtherGuardians,
    AbnegationCult,
}

impl FactionId {
    pub const ALL: [Self; 4] = [
        Self::MetrolisOrder,
        Self::Shredders,
        Self::EtherGuardians,
        Self::AbnegationCult,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::MetrolisOrder => "metrolis_order",
            Self::Shredders => "shredders",
            Self::EtherGuardians => "ether_guardians",
            Self::AbnegationCult => "abnegation_cult",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::MetrolisOrder => "Ordem de Metrolis",
            Self::Shredders => "Os Retalhadores",
            Self::EtherGuardians => "Guardiões do Éter",
            Self::AbnegationCult => "Culto da Abnegação",
        }
    }

    pub const fn emoji(self) -> &'static str {
        match self {
            Self::MetrolisOrder => "🏛️",
            Self::Shredders => "🔪",
            Self::EtherGuardians => "🔮",
            Self::AbnegationCult => "🌑",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::MetrolisOrder => {
                "Aliança cívica entre Metrolis e Sword Town dedicada à ordem, comércio seguro e contenção de fendas."
            }
            Self::Shredders => {
                "Rede clandestina das florestas de Gloomwood e Mudland que controla rotas de contrabando e contratos obscuros."
            }
            Self::EtherGuardians => {
                "Ordem arcana de Ethergrove e Starbreeze focada no equilíbrio astral e preservação do éter."
            }
            Self::AbnegationCult => {
                "Seita hermética das fronteiras glaciais e do Véu da Abnegação que reverencia Yiuricat e a dissolução do ego."
            }
        }
    }

    pub const fn headquarters(self) -> RegionId {
        match self {
            Self::MetrolisOrder => RegionId::Metrolis,
            Self::Shredders => RegionId::Gloomwood,
            Self::EtherGuardians => RegionId::Ethergrove,
            Self::AbnegationCult => RegionId::AbnegationVeil,
        }
    }

    pub const fn rival(self) -> Option<Self> {
        match self {
            Self::MetrolisOrder => Some(Self::Shredders),
            Self::Shredders => Some(Self::MetrolisOrder),
            Self::EtherGuardians => Some(Self::AbnegationCult),
            Self::AbnegationCult => Some(Self::EtherGuardians),
        }
    }

    pub fn from_str_flexible(input: &str) -> Option<Self> {
        let norm = clear_string(input.trim()).replace(['-', '_'], " ");
        match norm.as_str() {
            "metrolis order" | "metrolisorder" | "ordem de metrolis" | "ordem" | "metrolis" => {
                Some(Self::MetrolisOrder)
            }
            "shredders" | "retalhadores" | "os retalhadores" => Some(Self::Shredders),
            "ether guardians" | "etherguardians" | "guardioes do eter" | "guardioes" => {
                Some(Self::EtherGuardians)
            }
            "abnegation cult" | "abnegationcult" | "culto da abnegacao" | "abnegacao" | "culto" => {
                Some(Self::AbnegationCult)
            }
            _ => None,
        }
    }
}

impl Display for FactionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FactionRank {
    Hostile,
    Unfriendly,
    Neutral,
    Friendly,
    Allied,
    Exalted,
}

impl FactionRank {
    pub const ALL: [Self; 6] = [
        Self::Hostile,
        Self::Unfriendly,
        Self::Neutral,
        Self::Friendly,
        Self::Allied,
        Self::Exalted,
    ];

    pub const fn from_reputation(rep: i32) -> Self {
        if rep < -200 {
            Self::Hostile
        } else if rep <= -50 {
            Self::Unfriendly
        } else if rep < 100 {
            Self::Neutral
        } else if rep < 300 {
            Self::Friendly
        } else if rep < 600 {
            Self::Allied
        } else {
            Self::Exalted
        }
    }

    pub const fn min_reputation(self) -> i32 {
        match self {
            Self::Hostile => MIN_FACTION_REPUTATION,
            Self::Unfriendly => -200,
            Self::Neutral => -49,
            Self::Friendly => 100,
            Self::Allied => 300,
            Self::Exalted => 600,
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Hostile => "Hostil",
            Self::Unfriendly => "Inamistoso",
            Self::Neutral => "Neutro",
            Self::Friendly => "Amigável",
            Self::Allied => "Aliado",
            Self::Exalted => "Exaltado",
        }
    }

    pub const fn shop_discount_multiplier(self) -> f64 {
        match self {
            Self::Hostile => 1.35,
            Self::Unfriendly => 1.15,
            Self::Neutral => 1.00,
            Self::Friendly => 0.92,
            Self::Allied => 0.85,
            Self::Exalted => 0.75,
        }
    }

    pub const fn allows_companion_recruit(self) -> bool {
        matches!(self, Self::Friendly | Self::Allied | Self::Exalted)
    }
}

impl Display for FactionRank {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EndingId {
    BalanceKeeper,
    ShadowEmpire,
    EtherealAscension,
    AgeOfAbnegation,
    LineageSovereignty,
}

impl EndingId {
    pub const ALL: [Self; 5] = [
        Self::BalanceKeeper,
        Self::ShadowEmpire,
        Self::EtherealAscension,
        Self::AgeOfAbnegation,
        Self::LineageSovereignty,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::BalanceKeeper => "balance_keeper",
            Self::ShadowEmpire => "shadow_empire",
            Self::EtherealAscension => "ethereal_ascension",
            Self::AgeOfAbnegation => "age_of_abnegation",
            Self::LineageSovereignty => "lineage_sovereignty",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::BalanceKeeper => "Guardião do Equilíbrio",
            Self::ShadowEmpire => "Império das Sombras",
            Self::EtherealAscension => "Ascensão Etérea",
            Self::AgeOfAbnegation => "Era da Abnegação",
            Self::LineageSovereignty => "Soberania da Linhagem",
        }
    }

    pub const fn emoji(self) -> &'static str {
        match self {
            Self::BalanceKeeper => "⚖️",
            Self::ShadowEmpire => "🗡️",
            Self::EtherealAscension => "🔮",
            Self::AgeOfAbnegation => "🌑",
            Self::LineageSovereignty => "👑",
        }
    }

    pub const fn summary(self) -> &'static str {
        match self {
            Self::BalanceKeeper => {
                "Selou as fendas sob a égide da Ordem de Metrolis, restaurando a paz entre as 18 regiões."
            }
            Self::ShadowEmpire => {
                "Assumiu o trono subterrâneo dos Retalhadores após derrubar Garhyan e reivindicar as relíquias da Cidadela."
            }
            Self::EtherealAscension => {
                "Harmonizou o fluxo astral com os Guardiões do Éter, superando os experimentos de Ethria e Vastorránt."
            }
            Self::AgeOfAbnegation => {
                "Cumpriu a profecia além do Véu, dobrando o poder de Yiuricat para inaugurar uma nova era."
            }
            Self::LineageSovereignty => {
                "Invocou os ecos das gerações tombadas na Fenda Primordial e triunfou sobre Amelia e Yiuricat."
            }
        }
    }

    pub const fn lineage_bonus_description(self) -> &'static str {
        match self {
            Self::BalanceKeeper => "+5% XP global e +10% reputação com facções",
            Self::ShadowEmpire => "+10% Orbs em batalhas/dungeons e +100 Orbs iniciais",
            Self::EtherealAscension => "+8% XP de Maestria e +5% XP global",
            Self::AgeOfAbnegation => "+8% dano global em combate de grupo",
            Self::LineageSovereignty => "+2h teto offline, +150 Orbs iniciais e +5% dano global",
        }
    }

    pub fn from_str_flexible(input: &str) -> Option<Self> {
        let norm = clear_string(input.trim()).replace(['-', '_'], " ");
        match norm.as_str() {
            "balance keeper" | "balancekeeper" | "guardiao do equilibrio" | "equilibrio" => {
                Some(Self::BalanceKeeper)
            }
            "shadow empire" | "shadowempire" | "imperio das sombras" | "sombras" => {
                Some(Self::ShadowEmpire)
            }
            "ethereal ascension" | "etherealascension" | "ascensao eterea" | "ascensao" => {
                Some(Self::EtherealAscension)
            }
            "age of abnegation" | "ageofabnegation" | "era da abnegacao" | "abnegacao" => {
                Some(Self::AgeOfAbnegation)
            }
            "lineage sovereignty"
            | "lineagesovereignty"
            | "soberania da linhagem"
            | "soberania" => Some(Self::LineageSovereignty),
            _ => None,
        }
    }
}

impl Display for EndingId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AccountFactions {
    #[serde(default)]
    pub reputation: BTreeMap<String, i32>,
    #[serde(default)]
    pub pledged_faction: Option<FactionId>,
}

impl AccountFactions {
    pub fn reputation(&self, faction: FactionId) -> i32 {
        self.reputation.get(faction.key()).copied().unwrap_or(0)
    }

    pub fn rank(&self, faction: FactionId) -> FactionRank {
        FactionRank::from_reputation(self.reputation(faction))
    }

    pub fn shop_discount_multiplier(&self, faction: FactionId) -> f64 {
        self.rank(faction).shop_discount_multiplier()
    }

    pub fn set_reputation(&mut self, faction: FactionId, value: i32) {
        self.reputation.insert(
            faction.key().to_string(),
            value.clamp(MIN_FACTION_REPUTATION, MAX_FACTION_REPUTATION),
        );
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactionReputationReport {
    pub faction: FactionId,
    pub before_rep: i32,
    pub after_rep: i32,
    pub before_rank: FactionRank,
    pub after_rank: FactionRank,
    pub rival_change: Option<(FactionId, i32, i32)>,
}

pub fn adjust_faction_reputation(
    account: &mut AccountState,
    faction: FactionId,
    delta: i32,
    apply_rival_friction: bool,
) -> FactionReputationReport {
    let before_rep = account.factions.reputation(faction);
    let before_rank = FactionRank::from_reputation(before_rep);
    let ending_bonuses = compute_ending_lineage_bonuses(&account.unlocked_endings);
    let effective_delta = if delta > 0 && ending_bonuses.faction_reputation_bonus > 0.0 {
        ((delta as f64) * (1.0 + ending_bonuses.faction_reputation_bonus)).round() as i32
    } else {
        delta
    };

    let after_rep =
        (before_rep + effective_delta).clamp(MIN_FACTION_REPUTATION, MAX_FACTION_REPUTATION);
    account.factions.set_reputation(faction, after_rep);
    let after_rank = FactionRank::from_reputation(after_rep);

    let mut rival_change = None;
    if apply_rival_friction && effective_delta > 0 {
        if let Some(rival) = faction.rival() {
            let rival_before = account.factions.reputation(rival);
            let friction = -(effective_delta / 3).max(1);
            let rival_after =
                (rival_before + friction).clamp(MIN_FACTION_REPUTATION, MAX_FACTION_REPUTATION);
            account.factions.set_reputation(rival, rival_after);
            rival_change = Some((rival, rival_before, rival_after));
        }
    }

    if after_rank != before_rank {
        account.event_log.push(
            EventLogKind::Quest,
            format!(
                "Reputação com {} {} alterada para **{}** ({} pts).",
                faction.emoji(),
                faction.display_name(),
                after_rank.display_name(),
                after_rep
            ),
        );
    }
    account.updated_at = Utc::now();

    FactionReputationReport {
        faction,
        before_rep,
        after_rep,
        before_rank,
        after_rank,
        rival_change,
    }
}

pub fn pledge_faction(account: &mut AccountState, faction: FactionId) {
    account.factions.pledged_faction = Some(faction);
    account.event_log.push(
        EventLogKind::Quest,
        format!(
            "Juramento firmado com {} **{}**.",
            faction.emoji(),
            faction.display_name()
        ),
    );
    account.updated_at = Utc::now();
}

pub const fn region_faction(region: RegionId) -> Option<FactionId> {
    match region {
        RegionId::Metrolis | RegionId::SwordTown => Some(FactionId::MetrolisOrder),
        RegionId::Gloomwood | RegionId::Mudland => Some(FactionId::Shredders),
        RegionId::Ethergrove | RegionId::Starbreeze => Some(FactionId::EtherGuardians),
        RegionId::AbnegationVeil => Some(FactionId::AbnegationCult),
        _ => None,
    }
}

pub fn shop_discount_multiplier_for_region(account: &AccountState, region: RegionId) -> f64 {
    match region_faction(region) {
        Some(faction) => account.factions.shop_discount_multiplier(faction),
        None => 1.0,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompanionUnlockStatus {
    pub unlocked: bool,
    pub reason: String,
}

pub fn check_companion_unlock(
    account: &AccountState,
    companion: &CompanionDefinition,
    defeated_bosses: &[String],
) -> CompanionUnlockStatus {
    let has_boss = |boss_key: &str| {
        defeated_bosses.iter().any(|b| b == boss_key)
            || account.bestiary.get(boss_key).is_some_and(|e| e.kills > 0)
    };

    match companion.id {
        "lyra_vanguard" | "mirela_herbalist" | "drson_breaker" | "tharek_nomad" => {
            CompanionUnlockStatus {
                unlocked: true,
                reason: "Disponível para recrutamento na região natal.".to_string(),
            }
        }
        "seraphina_knight" => {
            let rank = account.factions.rank(FactionId::MetrolisOrder);
            if rank.allows_companion_recruit() || has_boss("garhyan") {
                CompanionUnlockStatus {
                    unlocked: true,
                    reason: "Desbloqueada pela Ordem de Metrolis.".to_string(),
                }
            } else {
                CompanionUnlockStatus {
                    unlocked: false,
                    reason: "Requer reputação Amigável com Ordem de Metrolis ou derrotar Garhyan."
                        .to_string(),
                }
            }
        }
        "kaelen_stalker" => {
            let rank = account.factions.rank(FactionId::Shredders);
            if rank.allows_companion_recruit() || has_boss("garhyan") {
                CompanionUnlockStatus {
                    unlocked: true,
                    reason: "Desbloqueado pelos Retalhadores.".to_string(),
                }
            } else {
                CompanionUnlockStatus {
                    unlocked: false,
                    reason: "Requer reputação Amigável com Os Retalhadores ou derrotar Garhyan."
                        .to_string(),
                }
            }
        }
        "yvesa_arcanist" => {
            let rank = account.factions.rank(FactionId::EtherGuardians);
            if rank.allows_companion_recruit() || has_boss("ethria") {
                CompanionUnlockStatus {
                    unlocked: true,
                    reason: "Desbloqueada pelos Guardiões do Éter.".to_string(),
                }
            } else {
                CompanionUnlockStatus {
                    unlocked: false,
                    reason: "Requer reputação Amigável com Guardiões do Éter ou derrotar Ethria."
                        .to_string(),
                }
            }
        }
        "nyx_apostate" => {
            let rank = account.factions.rank(FactionId::AbnegationCult);
            if rank.allows_companion_recruit()
                || has_boss("microlord_diabolius")
                || has_boss("amelia_echo")
            {
                CompanionUnlockStatus {
                    unlocked: true,
                    reason: "Desbloqueada além do Véu.".to_string(),
                }
            } else {
                CompanionUnlockStatus {
                    unlocked: false,
                    reason:
                        "Requer reputação Amigável com Culto da Abnegação ou derrotar Diabolius."
                            .to_string(),
                }
            }
        }
        _ => CompanionUnlockStatus {
            unlocked: true,
            reason: "Companheiro disponível.".to_string(),
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndingEligibility {
    pub ending: EndingId,
    pub eligible: bool,
    pub missing_requirements: Vec<String>,
}

pub fn check_ending_eligibility(
    account: &AccountState,
    ending: EndingId,
    defeated_bosses: &[String],
) -> EndingEligibility {
    let has_boss = |boss_key: &str| {
        defeated_bosses.iter().any(|b| b == boss_key)
            || account.bestiary.get(boss_key).is_some_and(|e| e.kills > 0)
    };
    let mut missing = Vec::new();

    match ending {
        EndingId::BalanceKeeper => {
            if account.factions.rank(FactionId::MetrolisOrder) < FactionRank::Allied {
                missing.push("Reputação Aliado (300+) com Ordem de Metrolis".to_string());
            }
            if !has_boss("amelia_echo") {
                missing.push("Derrotar Eco de Amelia".to_string());
            }
        }
        EndingId::ShadowEmpire => {
            if account.factions.rank(FactionId::Shredders) < FactionRank::Allied {
                missing.push("Reputação Aliado (300+) com Os Retalhadores".to_string());
            }
            if !has_boss("garhyan") {
                missing.push("Derrotar Garhyan".to_string());
            }
            if !has_boss("amelia_echo") {
                missing.push("Derrotar Eco de Amelia".to_string());
            }
        }
        EndingId::EtherealAscension => {
            if account.factions.rank(FactionId::EtherGuardians) < FactionRank::Allied {
                missing.push("Reputação Aliado (300+) com Guardiões do Éter".to_string());
            }
            if !has_boss("ethria") {
                missing.push("Derrotar Evolucionária Ethria".to_string());
            }
            if !has_boss("macrolord_vastorrant") {
                missing.push("Derrotar Macrolorde Vastorránt".to_string());
            }
        }
        EndingId::AgeOfAbnegation => {
            if account.factions.rank(FactionId::AbnegationCult) < FactionRank::Allied {
                missing.push("Reputação Aliado (300+) com Culto da Abnegação".to_string());
            }
            if !has_boss("yiuricat") {
                missing.push("Derrotar Yiuricat".to_string());
            }
        }
        EndingId::LineageSovereignty => {
            if account.generation < 2 && account.fallen_characters.is_empty() {
                missing.push("Possuir ao menos 1 geração de Linhagem (Geração >= 2)".to_string());
            }
            if !has_boss("amelia_echo") {
                missing.push("Derrotar Eco de Amelia".to_string());
            }
            if !has_boss("yiuricat") {
                missing.push("Derrotar Yiuricat".to_string());
            }
        }
    }

    EndingEligibility {
        ending,
        eligible: missing.is_empty(),
        missing_requirements: missing,
    }
}

pub fn available_endings(
    account: &AccountState,
    defeated_bosses: &[String],
) -> Vec<EndingEligibility> {
    EndingId::ALL
        .iter()
        .copied()
        .map(|ending| check_ending_eligibility(account, ending, defeated_bosses))
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactionError {
    EndingAlreadyUnlocked(EndingId),
    EndingRequirementsNotMet(Vec<String>),
}

impl Display for FactionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EndingAlreadyUnlocked(ending) => {
                write!(
                    f,
                    "O final **{}** já foi desbloqueado nesta conta.",
                    ending.display_name()
                )
            }
            Self::EndingRequirementsNotMet(reqs) => {
                write!(f, "Requisitos pendentes para o final: {}", reqs.join(", "))
            }
        }
    }
}

impl std::error::Error for FactionError {}

#[derive(Debug, Clone, PartialEq)]
pub struct EndingUnlockReport {
    pub ending: EndingId,
    pub lineage_points_awarded: u64,
    pub total_unlocked_endings: usize,
    pub bonuses: EndingLineageBonuses,
}

pub fn unlock_ending(
    account: &mut AccountState,
    ending: EndingId,
    defeated_bosses: &[String],
) -> Result<EndingUnlockReport, FactionError> {
    if account.unlocked_endings.contains(&ending) {
        return Err(FactionError::EndingAlreadyUnlocked(ending));
    }

    let elig = check_ending_eligibility(account, ending, defeated_bosses);
    if !elig.eligible {
        return Err(FactionError::EndingRequirementsNotMet(
            elig.missing_requirements,
        ));
    }

    account.unlocked_endings.push(ending);
    let points = 250;
    account.lineage_points = account.lineage_points.saturating_add(points);
    account.event_log.push(
        EventLogKind::Lineage,
        format!(
            "Final desbloqueado: {} **{}** (+{} pts de Linhagem)!",
            ending.emoji(),
            ending.display_name(),
            points
        ),
    );
    account.updated_at = Utc::now();

    Ok(EndingUnlockReport {
        ending,
        lineage_points_awarded: points,
        total_unlocked_endings: account.unlocked_endings.len(),
        bonuses: compute_ending_lineage_bonuses(&account.unlocked_endings),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct EndingLineageBonuses {
    pub xp_multiplier_bonus: f64,
    pub mastery_xp_bonus: f64,
    pub orb_reward_bonus: f64,
    pub combat_damage_bonus: f64,
    pub starting_orbs_bonus: i64,
    pub extra_offline_hours: u32,
    pub faction_reputation_bonus: f64,
}

pub fn compute_ending_lineage_bonuses(unlocked_endings: &[EndingId]) -> EndingLineageBonuses {
    let mut out = EndingLineageBonuses::default();
    let mut seen = Vec::new();
    for &ending in unlocked_endings {
        if seen.contains(&ending) {
            continue;
        }
        seen.push(ending);
        match ending {
            EndingId::BalanceKeeper => {
                out.xp_multiplier_bonus += 0.05;
                out.faction_reputation_bonus += 0.10;
            }
            EndingId::ShadowEmpire => {
                out.orb_reward_bonus += 0.10;
                out.starting_orbs_bonus += 100;
            }
            EndingId::EtherealAscension => {
                out.mastery_xp_bonus += 0.08;
                out.xp_multiplier_bonus += 0.05;
            }
            EndingId::AgeOfAbnegation => {
                out.combat_damage_bonus += 0.08;
            }
            EndingId::LineageSovereignty => {
                out.extra_offline_hours += 2;
                out.starting_orbs_bonus += 150;
                out.combat_damage_bonus += 0.05;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::party::ALL_COMPANIONS;

    #[test]
    fn test_faction_reputation_ranks_rival_friction_and_discounts() {
        let mut acc = AccountState::new("u1".into());
        assert_eq!(
            acc.factions.rank(FactionId::MetrolisOrder),
            FactionRank::Neutral
        );
        assert!(
            (acc.factions
                .shop_discount_multiplier(FactionId::MetrolisOrder)
                - 1.0)
                .abs()
                < 1e-6
        );

        let r1 = adjust_faction_reputation(&mut acc, FactionId::MetrolisOrder, 150, true);
        assert_eq!(r1.after_rank, FactionRank::Friendly);
        assert_eq!(r1.after_rep, 150);
        // Rival Shredders suffered -50 friction
        assert_eq!(acc.factions.reputation(FactionId::Shredders), -50);
        assert_eq!(
            acc.factions.rank(FactionId::Shredders),
            FactionRank::Unfriendly
        );
        assert!(shop_discount_multiplier_for_region(&acc, RegionId::Metrolis) < 1.0);
        assert!(shop_discount_multiplier_for_region(&acc, RegionId::Gloomwood) > 1.0);
    }

    #[test]
    fn test_companion_unlock_checks_and_endings() {
        let mut acc = AccountState::new("u1".into());
        let seraphina = ALL_COMPANIONS
            .iter()
            .find(|c| c.id == "seraphina_knight")
            .unwrap();
        assert!(!check_companion_unlock(&acc, seraphina, &[]).unlocked);

        adjust_faction_reputation(&mut acc, FactionId::MetrolisOrder, 120, false);
        assert!(check_companion_unlock(&acc, seraphina, &[]).unlocked);

        // Ending eligibility & unlock
        adjust_faction_reputation(&mut acc, FactionId::MetrolisOrder, 250, false);
        let bosses = vec!["amelia_echo".to_string()];
        let report = unlock_ending(&mut acc, EndingId::BalanceKeeper, &bosses).unwrap();
        assert_eq!(report.lineage_points_awarded, 250);
        assert!((report.bonuses.xp_multiplier_bonus - 0.05).abs() < 1e-6);
        assert!(matches!(
            unlock_ending(&mut acc, EndingId::BalanceKeeper, &bosses),
            Err(FactionError::EndingAlreadyUnlocked(EndingId::BalanceKeeper))
        ));
    }

    #[test]
    fn test_account_state_backwards_compat_serde_defaults() {
        use serde::Deserialize;

        use crate::account::test_serde::Val;

        let legacy_val = Val::Map(vec![
            ("user_id".into(), Val::Str("legacy_user".into())),
            ("generation".into(), Val::U64(1)),
            ("lineage_points".into(), Val::U64(50)),
            (
                "lineage_bonuses".into(),
                Val::Map(vec![
                    ("xp_multiplier_bonus".into(), Val::F64(0.0)),
                    ("extra_offline_hours".into(), Val::U64(0)),
                    ("starting_orbs".into(), Val::I64(0)),
                ]),
            ),
            ("mastery".into(), Val::Map(vec![])),
            ("unlocked_recipes".into(), Val::Seq(vec![])),
            ("discovered_lore".into(), Val::Seq(vec![])),
            ("world_quests_completed".into(), Val::Seq(vec![])),
            ("bestiary".into(), Val::Map(vec![])),
            ("relic_vault".into(), Val::Seq(vec![])),
            ("fallen_characters".into(), Val::Seq(vec![])),
            (
                "event_log".into(),
                Val::Map(vec![("entries".into(), Val::Seq(vec![]))]),
            ),
            ("created_at".into(), Val::Str("2026-12-05T12:00:00Z".into())),
            ("updated_at".into(), Val::Str("2026-12-05T12:00:00Z".into())),
        ]);

        let decoded = AccountState::deserialize(legacy_val).unwrap();
        assert_eq!(decoded.user_id, "legacy_user");
        assert_eq!(decoded.factions, AccountFactions::default());
        assert!(decoded.unlocked_endings.is_empty());

        let mut acc = decoded;
        acc.unlocked_endings.push(EndingId::LineageSovereignty);
        let bonuses = compute_ending_lineage_bonuses(&acc.unlocked_endings);
        assert_eq!(bonuses.extra_offline_hours, 2);
        assert_eq!(bonuses.starting_orbs_bonus, 150);
    }

    #[test]
    fn test_all_5_endings_and_flexible_parsers() {
        for f in FactionId::ALL {
            assert_eq!(FactionId::from_str_flexible(f.display_name()), Some(f));
        }
        for e in EndingId::ALL {
            assert_eq!(EndingId::from_str_flexible(e.display_name()), Some(e));
        }

        let mut acc = AccountState::new("u_end".into());
        acc.generation = 2;
        for f in FactionId::ALL {
            adjust_faction_reputation(&mut acc, f, 350, false);
        }
        let all_bosses: Vec<String> = vec![
            "garhyan",
            "ethria",
            "macrolord_vastorrant",
            "amelia_echo",
            "yiuricat",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();

        let elig = available_endings(&acc, &all_bosses);
        assert_eq!(elig.len(), 5);
        assert!(elig.iter().all(|e| e.eligible));
        for e in EndingId::ALL {
            assert!(unlock_ending(&mut acc, e, &all_bosses).is_ok());
        }
        let total = compute_ending_lineage_bonuses(&acc.unlocked_endings);
        assert!((total.xp_multiplier_bonus - 0.10).abs() < 1e-6);
        assert_eq!(total.starting_orbs_bonus, 250);
        assert_eq!(total.extra_offline_hours, 2);
        assert!((total.combat_damage_bonus - 0.13).abs() < 1e-6);
    }
}
