use etheris_common::{calculate_power_level, Attribute};
use etheris_core::{
    default_barrier_for_boss, BattleAnomaly, CharacterCombatStyles, CombatStyle, EtherBlessingKind,
    GearStats, RelicPassive,
};
use etheris_data::{items, personality::Personality, weapon::WeaponKind, BossKind, SkillKind};
use etheris_database::{
    character_model::{BattleAction, CharacterModel},
    equipment_service::{boss_kind_to_key, effective_character_loadout},
};
use etheris_discord::twilight_model::user::User;

use crate::{
    brain::BrainKind,
    data::{enemies::Enemy, Reward},
    list::prelude::BattleItem,
    BodyImmunities,
};

#[derive(Debug, Clone, PartialEq)]
pub struct FighterData {
    pub team: u8,
    pub name: String,
    pub user: Option<User>,
    pub boss: Option<BossKind>,
    pub enemy_id: Option<String>,

    pub brain: Option<BrainKind>,
    pub actions: Vec<BattleAction>,

    pub inventory: Vec<BattleItem>,
    pub personalities: Vec<Personality>,
    pub skills: Vec<SkillKind>,

    pub strength_level: u32,
    pub intelligence_level: u32,
    pub potential: f64,
    pub immunities: BodyImmunities,

    pub weapon: Option<WeaponKind>,
    pub gear_stats: GearStats,
    pub relic_passives: Vec<RelicPassive>,

    pub combat_style: CombatStyle,
    pub combat_styles: CharacterCombatStyles,
    pub barrier: Attribute,
    pub active_blessings: Vec<EtherBlessingKind>,
    pub anomaly_protections: Vec<BattleAnomaly>,
    pub slayer_target_enemy_id: Option<String>,

    pub resistance: Attribute,
    pub vitality: Attribute,
    pub ether: Attribute,

    pub drop: Reward,
}

pub fn infer_enemy_combat_style(enemy: &Enemy) -> CombatStyle {
    if matches!(enemy.boss, Some(BossKind::Yiuricat))
        || matches!(
            enemy.identifier,
            "hunter"
                | "newbie_hunter"
                | "rock_thrower"
                | "desert_nomad"
                | "cactoid"
                | "ethereal_hunter"
                | "small_scorpion"
                | "thornbeast"
                | "veil_warden"
                | "rift_stalker"
                | "yiuricat"
        )
    {
        return CombatStyle::Ranged;
    }

    if matches!(
        enemy.boss,
        Some(
            BossKind::Garhyan
                | BossKind::Ethria
                | BossKind::MicrolordDiabolius
                | BossKind::AmeliaEcho
        )
    ) || (enemy.intelligence as f32) >= (enemy.strength as f32) * 1.25
    {
        return CombatStyle::Ether;
    }

    CombatStyle::Melee
}

pub fn scale_attribute_with_bonus(base: Attribute, bonus: i32) -> Attribute {
    if bonus <= 0 {
        return base;
    }
    if base.max <= 0 {
        return Attribute::new(base.value, base.max + bonus);
    }
    let new_max = (base.max + bonus).max(1);
    let new_val = if base.value <= 0 {
        0
    } else if base.value >= base.max {
        new_max
    } else {
        (((base.value as f64) / (base.max as f64)) * (new_max as f64)).round() as i32
    };
    Attribute::new(
        if base.value > 0 {
            new_val.clamp(1, new_max)
        } else {
            0
        },
        new_max,
    )
}

pub fn unscale_attribute_to_base(combat: Attribute, base_max: i32) -> Attribute {
    if base_max <= 0 {
        return Attribute::new(combat.value.max(0), base_max);
    }
    if combat.value <= 0 {
        return Attribute::new(0, base_max);
    }
    if combat.max <= base_max {
        return Attribute::new(combat.value.clamp(0, base_max), base_max);
    }
    if combat.value >= combat.max {
        return Attribute::new(base_max, base_max);
    }
    let scaled = (((combat.value as f64) / (combat.max as f64)) * (base_max as f64)).round() as i32;
    Attribute::new(scaled.clamp(1, base_max), base_max)
}

impl FighterData {
    pub fn new_from_character(
        team: u8,
        character: &CharacterModel,
        user: User,
        drop: Reward,
    ) -> Self {
        let loadout = effective_character_loadout(character);
        let gear_stats = loadout.total_stats();
        let relic_passives = loadout.active_relic_passives();
        let combat_style = loadout.active_combat_style();
        let anomaly_protections = loadout.anomaly_protections();

        Self {
            team,
            name: character.name.to_owned(),
            user: Some(user),
            boss: None,
            enemy_id: None,

            brain: None,
            actions: character.actions.iter().copied().collect(),

            inventory: character
                .battle_inventory
                .iter()
                .map(|i| BattleItem {
                    item: items::get_item(&i.identifier).unwrap(),
                    quantity: i.quantity,
                    values: i.values.clone(),
                })
                .collect(),
            personalities: character.personalities.clone(),
            skills: character.skills.clone(),

            strength_level: character.stats.strength_level,
            intelligence_level: character.stats.intelligence_level,
            potential: character.potential,

            resistance: scale_attribute_with_bonus(
                character.stats.resistance.into(),
                gear_stats.resistance_bonus,
            ),
            vitality: scale_attribute_with_bonus(
                character.stats.vitality.into(),
                gear_stats.vitality_bonus,
            ),
            ether: scale_attribute_with_bonus(character.stats.ether.into(), gear_stats.ether_bonus),

            weapon: character.weapon,
            gear_stats,
            relic_passives,

            combat_style,
            combat_styles: character.combat_styles.clone(),
            barrier: Attribute::from(0),
            active_blessings: character.active_blessings.active.clone(),
            anomaly_protections,
            slayer_target_enemy_id: character
                .slayer
                .active_contract
                .as_ref()
                .map(|c| c.enemy_id.clone()),

            immunities: BodyImmunities::new(),

            drop,
        }
    }

    pub fn new_from_enemy(team: u8, drop: Reward, enemy: Enemy) -> Self {
        let combat_style = infer_enemy_combat_style(&enemy);
        let barrier_val = enemy
            .boss
            .map(|b| default_barrier_for_boss(boss_kind_to_key(b)))
            .unwrap_or(0);

        FighterData {
            team,
            personalities: enemy.personalities.to_owned(),
            boss: enemy.boss,
            enemy_id: Some(enemy.identifier.to_string()),
            drop,
            brain: Some(enemy.brain),
            actions: vec![BattleAction::ControlPower],
            user: None,
            name: enemy.name.to_string(),
            inventory: vec![],
            potential: enemy.potential.to_f64(),
            intelligence_level: enemy.intelligence,
            strength_level: enemy.strength,
            ether: Attribute::from(enemy.ether),
            resistance: Attribute::from(enemy.resistance),
            vitality: Attribute::from(enemy.vitality),
            weapon: enemy.weapon,
            gear_stats: GearStats::default(),
            relic_passives: Vec::new(),
            combat_style,
            combat_styles: CharacterCombatStyles::default(),
            barrier: Attribute::from(barrier_val),
            active_blessings: Vec::new(),
            anomaly_protections: Vec::new(),
            slayer_target_enemy_id: None,
            skills: enemy.skills.to_vec(),
            immunities: enemy.immunities,
        }
    }

    pub fn power_level(&self) -> i64 {
        let weighted_skills = {
            let mut weight = 0.0;
            for skill in self.skills.iter() {
                let cost = skill.knowledge_cost();
                weight += (cost as f64) / 0.2;
            }

            weight / 5.0
        };

        let base_pl = calculate_power_level(
            self.vitality,
            self.resistance,
            self.ether,
            self.strength_level,
            self.intelligence_level,
            self.potential,
            weighted_skills,
        );
        let gear_pl = (self.gear_stats.combat_power_score().max(0) as f64 * 0.25).round() as i64;
        base_pl + gear_pl
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scale_and_unscale_attribute_preserve_max_and_ratios() {
        let full = Attribute::new(100, 100);
        let scaled = scale_attribute_with_bonus(full, 50);
        assert_eq!(scaled, Attribute::new(150, 150));
        assert_eq!(unscale_attribute_to_base(scaled, 100), full);

        // Injured character does not heal for free on unscale
        let injured_combat = Attribute::new(120, 150);
        let unscaled = unscale_attribute_to_base(injured_combat, 100);
        assert_eq!(unscaled, Attribute::new(80, 100));

        // Zero value remains zero in both directions
        let zero = Attribute::new(0, 100);
        let scaled_zero = scale_attribute_with_bonus(zero, 50);
        assert_eq!(scaled_zero, Attribute::new(0, 150));
        assert_eq!(unscale_attribute_to_base(scaled_zero, 100), zero);

        // Zero bonus is identity
        let mid = Attribute::new(42, 100);
        assert_eq!(scale_attribute_with_bonus(mid, 0), mid);
        assert_eq!(unscale_attribute_to_base(mid, 100), mid);
    }
}
