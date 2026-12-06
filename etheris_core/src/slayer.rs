use std::fmt::Display;

use chrono::{DateTime, Utc};
use etheris_common::clear_string;
use serde::{Deserialize, Serialize};

use crate::{combat_v2::BattleAnomaly, professions::level_for_xp, world::RegionId};

pub const SLAYER_REROLL_COST: u64 = 15;

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed_a: i64, seed_b: u64, seed_c: u32) -> Self {
        let mut s = (seed_a as u64)
            ^ seed_b.rotate_left(19).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ ((seed_c as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9));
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

    fn range_u32(&mut self, min: u32, max: u32) -> u32 {
        if max <= min {
            return min;
        }
        min + ((self.next_u64() % ((max - min + 1) as u64)) as u32)
    }

    fn range_u64(&mut self, min: u64, max: u64) -> u64 {
        if max <= min {
            return min;
        }
        min + (self.next_u64() % (max - min + 1))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SlayerTier {
    Easy,
    Medium,
    Hard,
    Elite,
}

impl SlayerTier {
    pub const ALL: [Self; 4] = [Self::Easy, Self::Medium, Self::Hard, Self::Elite];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Easy => "Iniciante",
            Self::Medium => "Médio",
            Self::Hard => "Difícil",
            Self::Elite => "Elite",
        }
    }

    pub const fn emoji(self) -> &'static str {
        match self {
            Self::Easy => "🟢",
            Self::Medium => "🟡",
            Self::Hard => "🟠",
            Self::Elite => "🔴",
        }
    }

    pub const fn required_slayer_level(self) -> u32 {
        match self {
            Self::Easy => 1,
            Self::Medium => 10,
            Self::Hard => 25,
            Self::Elite => 40,
        }
    }

    pub const fn required_pl_alternative(self) -> i64 {
        match self {
            Self::Easy => 0,
            Self::Medium => 90,
            Self::Hard => 200,
            Self::Elite => 350,
        }
    }

    pub fn is_unlocked(self, slayer_level: u32, player_pl: i64) -> bool {
        slayer_level >= self.required_slayer_level() || player_pl >= self.required_pl_alternative()
    }

    pub fn from_str_flexible(input: &str) -> Option<Self> {
        let norm = clear_string(input.trim());
        match norm.as_str() {
            "easy" | "iniciante" | "facil" | "t1" | "1" => Some(Self::Easy),
            "medium" | "medio" | "media" | "t2" | "2" => Some(Self::Medium),
            "hard" | "dificil" | "t3" | "3" => Some(Self::Hard),
            "elite" | "mestre" | "t4" | "4" => Some(Self::Elite),
            _ => None,
        }
    }
}

impl Display for SlayerTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlayerTargetDef {
    pub enemy_id: &'static str,
    pub display_name: &'static str,
    pub tier: SlayerTier,
    pub region: RegionId,
    pub min_kills: u32,
    pub max_kills: u32,
    pub coin_reward: (u64, u64),
    pub xp_reward: u64,
    pub hazard: Option<BattleAnomaly>,
}

pub const ALL_SLAYER_TARGETS: &[SlayerTargetDef] = &[
    // --- Easy (5) ---
    SlayerTargetDef {
        enemy_id: "giant_rat",
        display_name: "Rato Gigante",
        tier: SlayerTier::Easy,
        region: RegionId::Greenagis,
        min_kills: 5,
        max_kills: 9,
        coin_reward: (12, 18),
        xp_reward: 110,
        hazard: None,
    },
    SlayerTargetDef {
        enemy_id: "greenagis_mutant",
        display_name: "Mutante de Greenagis",
        tier: SlayerTier::Easy,
        region: RegionId::Greenagis,
        min_kills: 5,
        max_kills: 8,
        coin_reward: (14, 20),
        xp_reward: 125,
        hazard: None,
    },
    SlayerTargetDef {
        enemy_id: "novice_bandit",
        display_name: "Bandido Novato",
        tier: SlayerTier::Easy,
        region: RegionId::Emerelis,
        min_kills: 4,
        max_kills: 8,
        coin_reward: (14, 22),
        xp_reward: 130,
        hazard: None,
    },
    SlayerTargetDef {
        enemy_id: "beginner_looter",
        display_name: "Saqueador Iniciante",
        tier: SlayerTier::Easy,
        region: RegionId::Gloomwood,
        min_kills: 4,
        max_kills: 7,
        coin_reward: (16, 24),
        xp_reward: 145,
        hazard: None,
    },
    SlayerTargetDef {
        enemy_id: "newbie_hunter",
        display_name: "Caçador de Novatos",
        tier: SlayerTier::Easy,
        region: RegionId::Emerelis,
        min_kills: 4,
        max_kills: 7,
        coin_reward: (16, 25),
        xp_reward: 150,
        hazard: None,
    },
    // --- Medium (5) ---
    SlayerTargetDef {
        enemy_id: "forest_guardian",
        display_name: "Guardião da Floresta",
        tier: SlayerTier::Medium,
        region: RegionId::Gloomwood,
        min_kills: 5,
        max_kills: 9,
        coin_reward: (26, 38),
        xp_reward: 240,
        hazard: None,
    },
    SlayerTargetDef {
        enemy_id: "mud_golem",
        display_name: "Golem de Lama",
        tier: SlayerTier::Medium,
        region: RegionId::Mudland,
        min_kills: 5,
        max_kills: 9,
        coin_reward: (28, 40),
        xp_reward: 260,
        hazard: None,
    },
    SlayerTargetDef {
        enemy_id: "marsh_marauder",
        display_name: "Saqueador do Pântano",
        tier: SlayerTier::Medium,
        region: RegionId::Murkswamp,
        min_kills: 6,
        max_kills: 10,
        coin_reward: (32, 46),
        xp_reward: 290,
        hazard: Some(BattleAnomaly::ToxicMiasma),
    },
    SlayerTargetDef {
        enemy_id: "swamp_master",
        display_name: "Mestre do Pântano",
        tier: SlayerTier::Medium,
        region: RegionId::Murkswamp,
        min_kills: 5,
        max_kills: 8,
        coin_reward: (34, 48),
        xp_reward: 310,
        hazard: Some(BattleAnomaly::ToxicMiasma),
    },
    SlayerTargetDef {
        enemy_id: "conscious_beast",
        display_name: "Besta Consciente",
        tier: SlayerTier::Medium,
        region: RegionId::Murkswamp,
        min_kills: 5,
        max_kills: 8,
        coin_reward: (35, 50),
        xp_reward: 320,
        hazard: Some(BattleAnomaly::ToxicMiasma),
    },
    // --- Hard (5) ---
    SlayerTargetDef {
        enemy_id: "small_scorpion",
        display_name: "Escorpião Pequeno",
        tier: SlayerTier::Hard,
        region: RegionId::Tenypt,
        min_kills: 6,
        max_kills: 11,
        coin_reward: (48, 68),
        xp_reward: 450,
        hazard: Some(BattleAnomaly::ScorchingHeat),
    },
    SlayerTargetDef {
        enemy_id: "desert_raider",
        display_name: "Saqueador do Deserto",
        tier: SlayerTier::Hard,
        region: RegionId::Tenypt,
        min_kills: 6,
        max_kills: 10,
        coin_reward: (50, 72),
        xp_reward: 480,
        hazard: Some(BattleAnomaly::ScorchingHeat),
    },
    SlayerTargetDef {
        enemy_id: "mummified_swordsman",
        display_name: "Espadachim Mumificado",
        tier: SlayerTier::Hard,
        region: RegionId::Tenypt,
        min_kills: 5,
        max_kills: 9,
        coin_reward: (58, 82),
        xp_reward: 540,
        hazard: Some(BattleAnomaly::ScorchingHeat),
    },
    SlayerTargetDef {
        enemy_id: "midgrass_centaur",
        display_name: "Centauro de Midgrass",
        tier: SlayerTier::Hard,
        region: RegionId::Midgrass,
        min_kills: 5,
        max_kills: 9,
        coin_reward: (55, 78),
        xp_reward: 520,
        hazard: None,
    },
    SlayerTargetDef {
        enemy_id: "mountain_goat",
        display_name: "Cabra da Montanha",
        tier: SlayerTier::Hard,
        region: RegionId::Wornpeaks,
        min_kills: 6,
        max_kills: 10,
        coin_reward: (52, 74),
        xp_reward: 490,
        hazard: Some(BattleAnomaly::FrostbiteAura),
    },
    // --- Elite (5) ---
    SlayerTargetDef {
        enemy_id: "ice_warrior",
        display_name: "Guerreiro do Gelo",
        tier: SlayerTier::Elite,
        region: RegionId::Icefields,
        min_kills: 6,
        max_kills: 10,
        coin_reward: (80, 115),
        xp_reward: 780,
        hazard: Some(BattleAnomaly::FrostbiteAura),
    },
    SlayerTargetDef {
        enemy_id: "frost_shaman",
        display_name: "Xamã do Gelo",
        tier: SlayerTier::Elite,
        region: RegionId::Icefields,
        min_kills: 5,
        max_kills: 8,
        coin_reward: (90, 128),
        xp_reward: 860,
        hazard: Some(BattleAnomaly::FrostbiteAura),
    },
    SlayerTargetDef {
        enemy_id: "ethereal_hunter",
        display_name: "Caçador Etéreo",
        tier: SlayerTier::Elite,
        region: RegionId::Ethergrove,
        min_kills: 5,
        max_kills: 8,
        coin_reward: (95, 135),
        xp_reward: 920,
        hazard: Some(BattleAnomaly::EtherealInstability),
    },
    SlayerTargetDef {
        enemy_id: "corrupt_monk",
        display_name: "Monge Corrupto",
        tier: SlayerTier::Elite,
        region: RegionId::Starbreeze,
        min_kills: 5,
        max_kills: 8,
        coin_reward: (98, 140),
        xp_reward: 960,
        hazard: Some(BattleAnomaly::EtherealInstability),
    },
    SlayerTargetDef {
        enemy_id: "etherking",
        display_name: "Etherking",
        tier: SlayerTier::Elite,
        region: RegionId::Wornpeaks,
        min_kills: 3,
        max_kills: 6,
        coin_reward: (125, 175),
        xp_reward: 1250,
        hazard: Some(BattleAnomaly::EtherealInstability),
    },
    SlayerTargetDef {
        enemy_id: "stone_golem",
        display_name: "Golem de Pedregulho",
        tier: SlayerTier::Elite,
        region: RegionId::AmeliaCitadel,
        min_kills: 4,
        max_kills: 7,
        coin_reward: (135, 185),
        xp_reward: 1350,
        hazard: Some(BattleAnomaly::RegenerativeCarapace),
    },
    SlayerTargetDef {
        enemy_id: "echo_mimic",
        display_name: "Eco Mímico",
        tier: SlayerTier::Elite,
        region: RegionId::AmeliaCitadel,
        min_kills: 4,
        max_kills: 7,
        coin_reward: (140, 195),
        xp_reward: 1420,
        hazard: Some(BattleAnomaly::OverloadedArena),
    },
    SlayerTargetDef {
        enemy_id: "abominable_maquiran",
        display_name: "Abominável Ma'Quiran",
        tier: SlayerTier::Elite,
        region: RegionId::AbnegationVeil,
        min_kills: 4,
        max_kills: 7,
        coin_reward: (155, 210),
        xp_reward: 1580,
        hazard: Some(BattleAnomaly::FrostbiteAura),
    },
    SlayerTargetDef {
        enemy_id: "mad_scientist",
        display_name: "Cientista Louco",
        tier: SlayerTier::Elite,
        region: RegionId::PrimordialRift,
        min_kills: 4,
        max_kills: 7,
        coin_reward: (165, 225),
        xp_reward: 1700,
        hazard: Some(BattleAnomaly::EtherealInstability),
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlayerShopItem {
    pub item_id: &'static str,
    pub display_name: &'static str,
    pub coin_cost: u64,
    pub quantity: usize,
    pub description: &'static str,
}

pub const ALL_SLAYER_SHOP_ITEMS: &[SlayerShopItem] = &[
    SlayerShopItem {
        item_id: "slayer_miasma_mask",
        display_name: "Máscara Anti-Miasma",
        coin_cost: 45,
        quantity: 1,
        description: "Cabeça T2: protege contra Miasma Tóxico (+12 DEF, +45 Res).",
    },
    SlayerShopItem {
        item_id: "slayer_desert_veil",
        display_name: "Véu do Deserto",
        coin_cost: 80,
        quantity: 1,
        description: "Amuleto T3: protege contra Calor Escaldante (+10 DEF, +60 Res, +25 Éter).",
    },
    SlayerShopItem {
        item_id: "slayer_frost_cloak",
        display_name: "Manto Contra-Gelo",
        coin_cost: 130,
        quantity: 1,
        description: "Peitoral T4: protege contra Aura Glacial (+22 DEF, +6% Red., +105 Res).",
    },
    SlayerShopItem {
        item_id: "slayer_ether_lantern",
        display_name: "Lanterna Etérea",
        coin_cost: 200,
        quantity: 1,
        description:
            "Mão Sec. T5: protege contra Instabilidade Etérea (+18 ATK Éter, +16 DEF, +55 Éter).",
    },
    SlayerShopItem {
        item_id: "healing_potion",
        display_name: "Poção de Resistência",
        coin_cost: 12,
        quantity: 3,
        description: "Pacote com 3x Poções de Resistência para caçadas e Auto-Eat.",
    },
    SlayerShopItem {
        item_id: "vital_tonic",
        display_name: "Tônico Vital",
        coin_cost: 35,
        quantity: 2,
        description: "Pacote com 2x Tônicos Vitais (+240 cura / +55 éter base).",
    },
    SlayerShopItem {
        item_id: "ether_feast",
        display_name: "Banquete Etéreo",
        coin_cost: 45,
        quantity: 2,
        description: "Pacote com 2x Banquetes Etéreos (+300 cura / +90 éter base).",
    },
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveSlayerContract {
    pub enemy_id: String,
    pub enemy_name: String,
    pub tier: SlayerTier,
    pub region: RegionId,
    pub required_kills: u32,
    pub progress: u32,
    pub coin_reward: u64,
    pub xp_reward: u64,
    #[serde(default)]
    pub hazard: Option<BattleAnomaly>,
    pub assigned_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CharacterSlayerState {
    #[serde(default)]
    pub xp: u64,
    #[serde(default)]
    pub coins: u64,
    #[serde(default)]
    pub completed_contracts: u32,
    #[serde(default)]
    pub streak: u32,
    #[serde(default)]
    pub active_contract: Option<ActiveSlayerContract>,
}

impl CharacterSlayerState {
    pub fn level(&self) -> u32 {
        level_for_xp(self.xp)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlayerCompletionReport {
    pub enemy_name: String,
    pub tier: SlayerTier,
    pub coins_awarded: u64,
    pub streak_bonus_coins: u64,
    pub xp_awarded: u64,
    pub level_before: u32,
    pub level_after: u32,
    pub new_streak: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlayerError {
    AlreadyHasActiveContract(String),
    NoActiveContract,
    TierLocked {
        tier: SlayerTier,
        required_level: u32,
        required_pl: i64,
    },
    InsufficientSlayerCoins {
        required: u64,
        available: u64,
    },
    ShopItemNotFound(String),
}

impl Display for SlayerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyHasActiveContract(name) => write!(
                f,
                "Você já possui um contrato ativo contra **{name}**! Conclua, rerole ou cancele antes."
            ),
            Self::NoActiveContract => write!(f, "Você não possui nenhum contrato Slayer ativo."),
            Self::TierLocked {
                tier,
                required_level,
                required_pl,
            } => write!(
                f,
                "Tier **{}** bloqueado! Requer Slayer Nível `{required_level}` ou `{required_pl} PL`.",
                tier.display_name()
            ),
            Self::InsufficientSlayerCoins {
                required,
                available,
            } => write!(
                f,
                "Moedas Slayer insuficientes (necessário `{required} 🪙`, você possui `{available} 🪙`)."
            ),
            Self::ShopItemNotFound(q) => write!(f, "Item `{q}` não encontrado na Loja Slayer."),
        }
    }
}

impl std::error::Error for SlayerError {}

fn build_contract_from_pool(
    state: &CharacterSlayerState,
    tier: Option<SlayerTier>,
    player_pl: i64,
    now: DateTime<Utc>,
    exclude_enemy_id: Option<&str>,
) -> Result<ActiveSlayerContract, SlayerError> {
    let slayer_level = state.level();
    if let Some(requested) = tier {
        if !requested.is_unlocked(slayer_level, player_pl) {
            return Err(SlayerError::TierLocked {
                tier: requested,
                required_level: requested.required_slayer_level(),
                required_pl: requested.required_pl_alternative(),
            });
        }
    }

    let eligible: Vec<&SlayerTargetDef> = ALL_SLAYER_TARGETS
        .iter()
        .filter(|t| {
            if let Some(req) = tier {
                t.tier == req
            } else {
                t.tier.is_unlocked(slayer_level, player_pl)
            }
        })
        .collect();

    let filtered: Vec<&SlayerTargetDef> = if let Some(prev) = exclude_enemy_id {
        let non_same: Vec<&SlayerTargetDef> = eligible
            .iter()
            .copied()
            .filter(|t| t.enemy_id != prev)
            .collect();
        if non_same.is_empty() {
            eligible
        } else {
            non_same
        }
    } else {
        eligible
    };

    let mut rng = SplitMix64::new(
        now.timestamp_millis(),
        state
            .xp
            .wrapping_add(state.coins)
            .wrapping_add(player_pl.max(0) as u64),
        state.completed_contracts.wrapping_add(state.streak),
    );

    let idx = (rng.next_u64() as usize) % filtered.len().max(1);
    let picked = filtered[idx];
    let required_kills = rng.range_u32(picked.min_kills, picked.max_kills);
    let coin_reward = rng.range_u64(picked.coin_reward.0, picked.coin_reward.1);

    Ok(ActiveSlayerContract {
        enemy_id: picked.enemy_id.to_string(),
        enemy_name: picked.display_name.to_string(),
        tier: picked.tier,
        region: picked.region,
        required_kills,
        progress: 0,
        coin_reward,
        xp_reward: picked.xp_reward,
        hazard: picked.hazard,
        assigned_at: now,
    })
}

pub fn assign_slayer_contract(
    state: &mut CharacterSlayerState,
    tier: Option<SlayerTier>,
    player_pl: i64,
    now: DateTime<Utc>,
) -> Result<ActiveSlayerContract, SlayerError> {
    if let Some(existing) = &state.active_contract {
        return Err(SlayerError::AlreadyHasActiveContract(
            existing.enemy_name.clone(),
        ));
    }
    let contract = build_contract_from_pool(state, tier, player_pl, now, None)?;
    state.active_contract = Some(contract.clone());
    Ok(contract)
}

pub fn reroll_slayer_contract(
    state: &mut CharacterSlayerState,
    tier: Option<SlayerTier>,
    player_pl: i64,
    now: DateTime<Utc>,
) -> Result<ActiveSlayerContract, SlayerError> {
    if state.active_contract.is_none() {
        return Err(SlayerError::NoActiveContract);
    }
    if state.coins < SLAYER_REROLL_COST {
        return Err(SlayerError::InsufficientSlayerCoins {
            required: SLAYER_REROLL_COST,
            available: state.coins,
        });
    }
    let prev_id = state.active_contract.as_ref().map(|c| c.enemy_id.clone());
    let contract = build_contract_from_pool(state, tier, player_pl, now, prev_id.as_deref())?;
    state.coins -= SLAYER_REROLL_COST;
    state.active_contract = Some(contract.clone());
    Ok(contract)
}

pub fn cancel_slayer_contract(
    state: &mut CharacterSlayerState,
) -> Result<ActiveSlayerContract, SlayerError> {
    let removed = state
        .active_contract
        .take()
        .ok_or(SlayerError::NoActiveContract)?;
    state.streak = 0;
    Ok(removed)
}

pub fn record_slayer_kill(
    state: &mut CharacterSlayerState,
    enemy_id: &str,
) -> Option<SlayerCompletionReport> {
    let contract = state.active_contract.as_mut()?;
    if contract.enemy_id != enemy_id {
        return None;
    }

    contract.progress = contract.progress.saturating_add(1);
    if contract.progress < contract.required_kills {
        return None;
    }

    let finished = state.active_contract.take().unwrap();
    let level_before = state.level();
    state.completed_contracts = state.completed_contracts.saturating_add(1);
    state.streak = state.streak.saturating_add(1);

    let streak_bonus_coins = if state.streak > 0 && state.streak % 5 == 0 {
        (finished.coin_reward / 2).max(1)
    } else {
        0
    };

    state.coins = state
        .coins
        .saturating_add(finished.coin_reward)
        .saturating_add(streak_bonus_coins);
    state.xp = state.xp.saturating_add(finished.xp_reward);
    let level_after = state.level();

    Some(SlayerCompletionReport {
        enemy_name: finished.enemy_name,
        tier: finished.tier,
        coins_awarded: finished.coin_reward,
        streak_bonus_coins,
        xp_awarded: finished.xp_reward,
        level_before,
        level_after,
        new_streak: state.streak,
    })
}

pub fn find_slayer_shop_item(query: &str) -> Option<&'static SlayerShopItem> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    let norm = clear_string(trimmed);
    ALL_SLAYER_SHOP_ITEMS
        .iter()
        .find(|it| clear_string(it.item_id) == norm || clear_string(it.display_name) == norm)
        .or_else(|| {
            ALL_SLAYER_SHOP_ITEMS.iter().find(|it| {
                clear_string(it.display_name).contains(&norm)
                    || clear_string(it.item_id).contains(&norm)
            })
        })
}

pub fn purchase_slayer_shop_item(
    state: &mut CharacterSlayerState,
    query: &str,
) -> Result<&'static SlayerShopItem, SlayerError> {
    let item = find_slayer_shop_item(query)
        .ok_or_else(|| SlayerError::ShopItemNotFound(query.to_string()))?;
    if state.coins < item.coin_cost {
        return Err(SlayerError::InsufficientSlayerCoins {
            required: item.coin_cost,
            available: state.coins,
        });
    }
    state.coins -= item.coin_cost;
    Ok(item)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn test_slayer_targets_and_shop_integrity() {
        assert_eq!(ALL_SLAYER_TARGETS.len(), 24);
        let mut ids = HashSet::new();
        for tier in SlayerTier::ALL {
            assert!(
                ALL_SLAYER_TARGETS.iter().filter(|t| t.tier == tier).count() >= 5,
                "Tier {:?} must have at least 5 targets",
                tier
            );
        }
        for region in [
            RegionId::AmeliaCitadel,
            RegionId::AbnegationVeil,
            RegionId::PrimordialRift,
        ] {
            assert!(
                ALL_SLAYER_TARGETS.iter().any(|t| t.region == region),
                "Missing slayer target for {:?}",
                region
            );
        }
        for t in ALL_SLAYER_TARGETS {
            assert!(
                ids.insert(t.enemy_id),
                "Duplicate slayer target: {}",
                t.enemy_id
            );
            assert!(t.min_kills <= t.max_kills);
            assert!(t.coin_reward.0 <= t.coin_reward.1);
        }

        assert_eq!(ALL_SLAYER_SHOP_ITEMS.len(), 7);
        for item in ALL_SLAYER_SHOP_ITEMS {
            assert!(item.coin_cost > 0 && item.quantity >= 1);
        }
    }

    #[test]
    fn test_slayer_contract_lifecycle_streak_and_shop() {
        let mut state = CharacterSlayerState::default();
        let now = Utc::now();

        // Elite blocked for fresh char
        assert!(matches!(
            assign_slayer_contract(&mut state, Some(SlayerTier::Elite), 20, now),
            Err(SlayerError::TierLocked { .. })
        ));
        // Elite unlocked when PL >= 350
        let c = assign_slayer_contract(&mut state, Some(SlayerTier::Easy), 20, now).unwrap();
        let enemy_id = c.enemy_id.clone();
        let req = c.required_kills;

        // Reroll without coins fails
        assert!(matches!(
            reroll_slayer_contract(&mut state, Some(SlayerTier::Easy), 20, now),
            Err(SlayerError::InsufficientSlayerCoins { .. })
        ));

        // Kill all required targets
        for _ in 0..(req - 1) {
            assert!(record_slayer_kill(&mut state, &enemy_id).is_none());
        }
        let report = record_slayer_kill(&mut state, &enemy_id).unwrap();
        assert_eq!(report.new_streak, 1);
        assert!(state.active_contract.is_none());
        assert!(state.coins >= 12);

        // Give enough coins and test 5-streak bonus + reroll + shop
        state.streak = 4;
        let c2 = assign_slayer_contract(&mut state, Some(SlayerTier::Medium), 120, now).unwrap();
        let eid2 = c2.enemy_id.clone();
        for _ in 0..c2.required_kills {
            if let Some(rep) = record_slayer_kill(&mut state, &eid2) {
                assert_eq!(rep.new_streak, 5);
                assert!(rep.streak_bonus_coins > 0);
            }
        }

        state.coins = 100;
        let bought = purchase_slayer_shop_item(&mut state, "Mascara Anti-Miasma").unwrap();
        assert_eq!(bought.item_id, "slayer_miasma_mask");
        assert_eq!(state.coins, 55);
    }
}
