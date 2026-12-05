use std::fmt::Display;

use etheris_common::Probability;
use etheris_core::{
    GearStats, RelicPassive, MAX_CRIT_CHANCE_PCT, MAX_DAMAGE_REDUCTION_PCT,
};
use etheris_data::emojis;
use etheris_framework::CommandContext;
use rand::{seq::SliceRandom, Rng};

use crate::*;

use self::common::{DamageKind, DamageSpecifier};

pub struct BattleApi<'a> {
    pub fighter_index: FighterIndex,
    pub target_index: FighterIndex,
    pub controller: &'a mut BattleController,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EffectiveDamage {
    pub damage_specifier: DamageSpecifier,
    pub amount: i32,
    pub potency: u8,
    pub defended: bool,
    pub missed: bool,
    pub dodged: bool,
    pub critical: bool,
}

impl Display for EffectiveDamage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} dano{}{}",
            self.amount,
            if self.dodged {
                " (DESVIOU)".to_string()
            } else if self.missed {
                " (ERROU)".to_string()
            } else if self.defended {
                format!(" ({})", emojis::SHIELD)
            } else {
                String::new()
            },
            if self.critical && !self.missed && !self.dodged {
                " (💥 CRÍTICO)"
            } else {
                ""
            }
        )
    }
}

pub const fn is_elemental_damage(kind: DamageKind) -> bool {
    matches!(
        kind,
        DamageKind::Fire
            | DamageKind::Ice
            | DamageKind::Water
            | DamageKind::Electric
            | DamageKind::Poisonous
            | DamageKind::Wind
    )
}

pub fn apply_attacker_gear_bonuses(
    amount: i32,
    kind: DamageKind,
    stats: &GearStats,
    target_low_hp: bool,
    passives: &[RelicPassive],
    is_crit: bool,
) -> i32 {
    if amount <= 0 {
        return amount;
    }
    let offensive_bonus = match kind {
        DamageKind::Physical | DamageKind::PhysicalCut => {
            stats.physical_attack.max(stats.ranged_attack)
        }
        DamageKind::SpecialPhysical => {
            stats.physical_attack.max(stats.ranged_attack) + (stats.ether_attack / 2)
        }
        DamageKind::Fire
        | DamageKind::Ice
        | DamageKind::Water
        | DamageKind::Wind
        | DamageKind::Electric
        | DamageKind::Poisonous
        | DamageKind::Cut
        | DamageKind::Special => stats.ether_attack,
    };

    let mut dmg = amount.saturating_add(offensive_bonus.max(0));
    if target_low_hp && dmg > 0 {
        let exec_pct: i32 = passives
            .iter()
            .filter_map(|p| match p {
                RelicPassive::ExecutionDamagePct(pct) => Some(*pct as i32),
                _ => None,
            })
            .sum();
        if exec_pct > 0 {
            dmg = ((dmg as f64) * (1.0 + exec_pct.min(100) as f64 / 100.0)).round() as i32;
        }
    }
    if is_crit && dmg > 0 {
        dmg = ((dmg as f64) * 1.5).round() as i32;
    }
    dmg.max(0)
}

pub fn apply_defender_gear_mitigation(
    amount: i32,
    kind: DamageKind,
    stats: &GearStats,
    passives: &[RelicPassive],
) -> i32 {
    if amount <= 0 {
        return 0;
    }
    let flat_def = (stats.defense.max(0) as f32 * 0.45).floor() as i32;
    let after_flat = (amount - flat_def).max(1);

    let mut dr_pct = stats.damage_reduction_pct.clamp(0, MAX_DAMAGE_REDUCTION_PCT);
    if is_elemental_damage(kind) {
        let ward: i32 = passives
            .iter()
            .filter_map(|p| match p {
                RelicPassive::ElementalWardPct(pct) => Some(*pct as i32),
                _ => None,
            })
            .sum();
        dr_pct += ward.max(0);
    }

    let combined_dr = dr_pct.clamp(0, 75);
    if combined_dr == 0 {
        after_flat
    } else {
        ((after_flat as f64) * (1.0 - combined_dr as f64 / 100.0))
            .round()
            .max(1.0) as i32
    }
}

pub fn apply_overload_dampening(amount: f64, passives: &[RelicPassive]) -> f64 {
    let damp: i32 = passives
        .iter()
        .filter_map(|p| match p {
            RelicPassive::OverloadDampeningPct(pct) => Some(*pct as i32),
            _ => None,
        })
        .sum();
    let clamped = damp.clamp(0, 60) as f64 / 100.0;
    (amount * (1.0 - clamped)).max(0.0)
}

impl<'a> BattleApi<'a> {
    pub fn new(controller: &'a mut BattleController) -> Self {
        Self {
            fighter_index: controller.battle.get_current_fighter().index,
            target_index: controller.battle.get_target_fighter().index,
            controller,
        }
    }

    #[inline(always)]
    pub fn ctx(&mut self) -> &mut CommandContext {
        &mut self.controller.ctx
    }

    #[inline(always)]
    pub fn battle(&self) -> &Battle {
        &self.controller.battle
    }

    #[inline(always)]
    pub fn battle_mut(&mut self) -> &mut Battle {
        &mut self.controller.battle
    }

    pub fn fighter(&self) -> &Fighter {
        self.battle().get_fighter(self.fighter_index)
    }

    pub fn fighter_mut(&mut self) -> &mut Fighter {
        let index = self.fighter_index;
        self.battle_mut().get_fighter_mut(index)
    }

    pub fn target(&self) -> &Fighter {
        self.battle().get_fighter(self.target_index)
    }

    pub fn target_mut(&mut self) -> &mut Fighter {
        let index = self.target_index;
        self.battle_mut().get_fighter_mut(index)
    }

    pub fn rng(&mut self) -> &mut impl Rng {
        &mut self.controller.battle.rng
    }

    pub fn emit_message(&mut self, message: impl ToString) {
        self.controller.emit_turn_message(message.to_string());
    }

    pub fn defer_message(&mut self, message: impl ToString) {
        self.controller
            .battle
            .deferred_turn_messages
            .push(message.to_string());
    }

    pub fn can_finish_target(&self) -> bool {
        if self.target().flags.contains(FighterFlags::GAVE_UP) {
            return true;
        }

        let mut finish_threshold = if self.target().balance < 50 {
            0.35
        } else {
            0.2
        };

        if self.target().health().max > 600 {
            finish_threshold *= 0.4;
        }

        let can_finish = (self.target().vitality.value as f32)
            <= ((self.target().vitality.max as f32) * finish_threshold);

        can_finish
            && self.target().defense < 1
            && self.fighter().composure != Composure::OnGround
            && !self.fighter().finishers.is_empty()
    }

    pub fn emit_random_message(&mut self, messages: &[impl ToString]) {
        self.controller.emit_random_turn_message(messages)
    }

    pub fn report_error(&mut self, message: impl ToString) {
        self.emit_message(format!(
            "⚠️ **Erro Etheris**: `{}`. Erro no turno de **{}**.",
            message.to_string(),
            self.fighter().name
        ));
    }

    pub fn get_fighter_allies(&self, fighter: FighterIndex) -> Vec<Fighter> {
        let teams = self.battle().teams();
        let fighter = self.battle().get_fighter(fighter);

        let Some(ally_team) = teams.get(&fighter.team) else {
            return vec![fighter.clone()];
        };

        let ally_team = ally_team
            .iter()
            .map(|index| self.battle().get_fighter(*index).clone())
            .collect::<Vec<_>>();
        ally_team
    }

    pub async fn add_overload(&mut self, target_index: FighterIndex, amount: f64) {
        let dampened = apply_overload_dampening(
            amount,
            &self.battle().get_fighter(target_index).relic_passives,
        );
        let fighter = self.battle_mut().get_fighter_mut(target_index);
        let base_overload = fighter.overload;
        fighter.overload += dampened;

        let fighter = fighter.clone();
        if base_overload <= 5.0 && fighter.overload >= 5.0 {
            self.emit_message(format!(
                "O corpo de **{}** está sobrecarregando pelo uso de ether!",
                fighter.name
            ));
        } else if base_overload <= 15.0 && fighter.overload >= 15.0 {
            self.emit_message(format!(
                "**{}** sentiu os orgãos doerem de tanta sobrecarga!",
                fighter.name
            ));
        } else if base_overload <= 50.0 && fighter.overload >= 50.0 {
            self.emit_message(format!(
                "O cérebro de **{}** está sobreaquecendo!",
                fighter.name
            ));
        } else if base_overload <= 150.0 && fighter.overload >= 150.0 {
            self.emit_message(format!("O ether de **{}** está totalmente fora de controle! A regeneração de ether está desativada até a sobrecarga baixar de 150%.", fighter.name));
        } else if base_overload <= 400.0 && fighter.overload >= 400.0 {
            self.emit_message(format!("**{}** está quase cedendo de tanta sobrecarga. 500% de sobrecarga é morte na hora!", fighter.name));
        }

        if fighter.overload >= 150.0 {
            self.battle_mut()
                .get_fighter_mut(target_index)
                .flags
                .insert(FighterFlags::CANNOT_REGEN_ETHER_OVERLOAD);
        } else {
            self.battle_mut()
                .get_fighter_mut(target_index)
                .flags
                .remove(FighterFlags::CANNOT_REGEN_ETHER_OVERLOAD);
        }

        if base_overload <= 100.0 && fighter.overload >= 100.0 {
            let overload_damage = self.rng().gen_range(30..=50);
            let overload_damage =
                (overload_damage as f32 * fighter.intelligence_multiplier() * 0.9) as i32;

            let dmg = self
                .apply_damage(
                    fighter.index,
                    DamageSpecifier {
                        kind: DamageKind::Special,
                        amount: overload_damage,
                        balance_effectiveness: 20,
                        accuracy: 100,
                        effect: Some(Effect::new(EffectKind::Bleeding, 30, fighter.index)),
                        culprit: fighter.index,
                    },
                )
                .await;

            self.emit_message(format!(
                "**{}** recebeu **{dmg}** de sobrecarga no ether.",
                fighter.name
            ))
        }

        if fighter.overload >= 500.0 {
            let fighter = self.battle_mut().get_fighter_mut(target_index);
            fighter.vitality.value = 0;
            fighter.resistance.value = 0;
            fighter.ether.value = 0;
            fighter.is_defeated = true;
            fighter.killed_by = Some(target_index);

            let fighter = fighter.clone();
            self.emit_message(format!("**{}** morreu de tanta sobrecarga. Seu ether interno implodiu e destruiu todos seus orgãos.", fighter.name))
        }
    }

    pub async fn apply_damage(
        &mut self,
        target_index: FighterIndex,
        mut damage: DamageSpecifier,
    ) -> EffectiveDamage {
        let culprit = self.battle().get_fighter(damage.culprit).clone();
        let culprit_index = culprit.index;
        let is_offensive_hit = culprit_index != target_index;

        let modifiers_dmg = culprit.modifiers.overall_dmg_multiplier();
        if modifiers_dmg != 1.0 {
            damage.amount = ((damage.amount as f32) * modifiers_dmg) as i32;
        }

        let mut is_crit = false;
        if is_offensive_hit {
            let target_health = self.battle().get_fighter(target_index).health();
            let target_low_hp = target_health.max > 0
                && (target_health.value as f64 / target_health.max as f64) <= 0.40;
            let crit_pct = culprit.gear_stats.crit_chance_pct.clamp(0, MAX_CRIT_CHANCE_PCT);
            if damage.amount > 0 && crit_pct > 0 {
                is_crit = self.battle_mut().rng.gen_bool(crit_pct as f64 / 100.0);
            }
            damage.amount = apply_attacker_gear_bonuses(
                damage.amount,
                damage.kind,
                &culprit.gear_stats,
                target_low_hp,
                &culprit.relic_passives,
                is_crit,
            );
            if damage.accuracy < u8::MAX && culprit.gear_stats.accuracy_bonus > 0 {
                damage.accuracy = damage
                    .accuracy
                    .saturating_add(culprit.gear_stats.accuracy_bonus.min(255) as u8)
                    .min(u8::MAX - 1);
            }
        }

        let immunity_applied_here = match damage.kind {
            DamageKind::Fire => Some(ImmunityKind::Fire),
            DamageKind::Ice => Some(ImmunityKind::Ice),
            DamageKind::Water => Some(ImmunityKind::Water),
            DamageKind::Poisonous => Some(ImmunityKind::Poison),
            DamageKind::Cut => Some(ImmunityKind::Cut),
            DamageKind::PhysicalCut => Some(ImmunityKind::Cut),
            DamageKind::Physical => Some(ImmunityKind::Physical),
            DamageKind::Electric => Some(ImmunityKind::Electric),
            DamageKind::Special => Some(ImmunityKind::Special),
            DamageKind::SpecialPhysical => Some(ImmunityKind::Special),
            _ => None,
        };

        if let Some(immunity) = immunity_applied_here {
            let damage_multiplier = self
                .battle()
                .get_fighter(target_index)
                .body_immunities
                .dmg_multiplier_from_immunity(immunity);
            damage.amount = ((damage.amount as f64) * damage_multiplier) as i32;
        }

        let mut missed = false;
        let mut dodged = false;
        let mut defended = false;

        let target = self.battle_mut().get_fighter_mut(target_index);

        if target.defense > 0 {
            defended = true;
            damage.amount = ((damage.amount as f32) * 0.6) as i32;
        }

        if target.has_effect(EffectKind::LowProtection) {
            defended = true;
            damage.amount = ((damage.amount as f32) * 0.6) as i32;
        }

        match target.composure {
            Composure::OnAir(0..=2) => damage.accuracy = damage.accuracy.saturating_sub(5),
            Composure::OnAir(_) => damage.accuracy = damage.accuracy.saturating_sub(15),
            _ => (),
        }

        let modifiers_defense = target.modifiers.overall_defense_multiplier();
        if modifiers_defense != 1.0 {
            damage.amount = ((damage.amount as f32) * modifiers_defense) as i32;
        }

        if is_offensive_hit {
            damage.amount = apply_defender_gear_mitigation(
                damage.amount,
                damage.kind,
                &target.gear_stats,
                &target.relic_passives,
            );
        }

        if damage.accuracy < 255 && culprit.balance < 85 {
            let accuracy_loss = if culprit.balance < 20 {
                30
            } else if culprit.balance < 50 {
                15
            } else if culprit.balance < 70 {
                5
            } else {
                3
            };

            damage.accuracy = damage.accuracy.saturating_sub(accuracy_loss);
        }

        let target = self.battle().get_fighter(target_index);
        let on_air_attack_bonus = matches!(culprit.composure, Composure::OnAir(_))
            && !matches!(target.composure, Composure::OnAir(_));
        if on_air_attack_bonus && damage.accuracy < u8::MAX {
            damage.accuracy = damage.accuracy.saturating_add(15).min(u8::MAX - 1);
        }

        let target = self.battle_mut().get_fighter_mut(target_index);
        if damage.accuracy < u8::MAX {
            let mut dodge_prob = Probability::new(if target.balance > 90 { 3 } else { 0 });
            if target.has_effect(EffectKind::Paralyzed) || target.has_effect(EffectKind::Frozen) {
                dodge_prob = Probability::NEVER;
            }

            let unlucky_miss_prob = Probability::new(2);
            let bad_accuracy_prob = calculate_bad_accuracy_prob(damage.accuracy);

            let good_accuracy =
                Probability::new(if target.balance > 90 { 5 } else { 15 }).generate_random_bool();

            if !good_accuracy
                && (bad_accuracy_prob.generate_random_bool()
                    || unlucky_miss_prob.generate_random_bool())
            {
                missed = true;
            } else if dodge_prob.generate_random_bool() {
                missed = true;
                dodged = true;
            }
        }

        if missed {
            damage.amount = 0;
            damage.balance_effectiveness = 0;
            damage.effect = None;
        } else if on_air_attack_bonus {
            damage.amount = (damage.amount as f32 * 1.3) as i32;
        }

        if target.has_effect(EffectKind::Wet) {
            if damage.kind.is_physical() {
                damage.amount = (damage.amount as f32 * 1.25) as i32;
            }

            damage.balance_effectiveness = damage.balance_effectiveness.saturating_add(4);
        }

        if damage.amount > (target.resistance.value + target.vitality.value) / 2 {
            damage.balance_effectiveness = damage.balance_effectiveness.saturating_mul(3);
        }

        let target_name = target.name.clone();

        let potency = ((damage.amount as f32 / target.health().max as f32) * 100.0)
            .round()
            .clamp(0.0, 100.0) as u8;

        target.take_damage(culprit_index, damage);
        target.balance = target.balance.saturating_sub(damage.balance_effectiveness);

        let falling_prob = calculate_falling_probability(
            target.balance,
            potency,
            culprit.pl,
            target.pl,
            target.composure,
        );

        // turn_end_queues are used for passives like on_damage or on_damage_miss
        // This is a hack to make the passives work, but it's not the best solution
        self.battle_mut()
            .turn_end_queues
            .damages
            .push((damage, target_index));

        if missed {
            self.battle_mut()
                .turn_end_queues
                .damage_misses
                .push((damage, target_index));
        }

        let has_fallen = self.battle_mut().rng.gen_bool(falling_prob);
        let target = self.battle_mut().get_fighter(target_index).clone();

        // The fall-on-damage feature.
        // Note that the turn message should be deferred so that it can be shown after the turn
        if !missed
            && target.composure != Composure::OnGround
            && has_fallen
            && !matches!(damage.kind, DamageKind::Special | DamageKind::Cut)
        {
            self.battle_mut().get_fighter_mut(target_index).composure = Composure::OnGround;

            let message = [
                format!("**{}** caiu no chão!", target_name),
                format!("**{}** perdeu o equilíbrio e caiu no chão!", target_name),
                format!("**{}** foi lançado ao chão!", target_name),
                if target.has_effect(EffectKind::Wet) {
                    format!("**{}** deslizou e caiu no chão!", target_name)
                } else {
                    format!("**{}** caiu de costas no chão!", target_name)
                },
            ]
            .choose(self.rng())
            .cloned()
            .unwrap_or_default();

            self.defer_message(message);
        }

        // This is pretty rare BUT is a possibility.
        if missed
            && target.composure == Composure::OnGround
            && Probability::new(40).generate_random_bool()
            && target.balance > 60
        {
            self.battle_mut().get_fighter_mut(target_index).composure = Composure::Standing;

            let message = [
                format!(
                    "**{}** aproveitou o erro do inimigo para se levantar",
                    target_name
                ),
                format!("**{}** levantou do chão!", target_name),
            ]
            .choose(self.rng())
            .cloned()
            .unwrap_or_default();

            self.battle_mut().deferred_turn_messages.push(message);
        }

        if !missed {
            if let Some(effect) = damage.effect {
                self.apply_effect(target_index, effect).await;
            }
        }

        if !missed
            && matches!(
                damage.kind,
                DamageKind::Physical | DamageKind::PhysicalCut | DamageKind::SpecialPhysical
            )
            && target.has_effect(EffectKind::Shocked)
        {
            self.battle_mut()
                .get_fighter_mut(target.index)
                .remove_effect(Effect::new(EffectKind::Shocked, 10, culprit_index));
            self.apply_effect(
                culprit_index,
                Effect::new(EffectKind::Shocked, 20, target_index),
            )
            .await;
        }

        if let Some(curse) = self
            .battle()
            .get_fighter(culprit_index)
            .get_effect(EffectKind::Curse)
        {
            if !missed && damage.amount > 10 {
                let dmg = (damage.amount as f32 * if curse.amount > 80 { 0.4 } else { 0.3 }) as i32;
                self.battle_mut()
                    .get_fighter_mut(culprit_index)
                    .take_damage(
                        curse.culprit,
                        DamageSpecifier {
                            kind: DamageKind::Special,
                            amount: dmg,
                            balance_effectiveness: 0,
                            accuracy: 100,
                            effect: None,
                            culprit: curse.culprit,
                        },
                    );

                self.battle_mut().deferred_turn_messages.push(format!(
                    "***{}** recebeu **{dmg} dano** do seu próprio ataque graças à maldição!*",
                    culprit.name
                ))
            }
        }

        if !missed && damage.amount > 0 && is_offensive_hit {
            let lifesteal_pct: i32 = culprit
                .relic_passives
                .iter()
                .filter_map(|p| match p {
                    RelicPassive::LifestealPct(pct) => Some(*pct as i32),
                    _ => None,
                })
                .sum();
            if lifesteal_pct > 0 && !self.battle().get_fighter(culprit_index).is_defeated {
                let heal_amt = ((damage.amount as f64) * (lifesteal_pct.min(100) as f64 / 100.0))
                    .round()
                    .max(1.0) as i32;
                let culprit_name = culprit.name.clone();
                self.battle_mut()
                    .get_fighter_mut(culprit_index)
                    .heal(culprit_index, heal_amt);
                self.defer_message(format!(
                    "🩸 **{culprit_name}** absorveu **{heal_amt}** de vida com sua Relíquia!"
                ));
            }

            let bleed_pct: i32 = culprit
                .relic_passives
                .iter()
                .filter_map(|p| match p {
                    RelicPassive::BleedOnHitPct(pct) => Some(*pct as i32),
                    _ => None,
                })
                .sum();
            if bleed_pct > 0
                && !self.battle().get_fighter(target_index).is_defeated
                && self
                    .battle_mut()
                    .rng
                    .gen_bool((bleed_pct.min(100) as f64) / 100.0)
            {
                self.apply_effect(
                    target_index,
                    Effect::new(EffectKind::Bleeding, 20, culprit_index),
                )
                .await;
            }
        }

        EffectiveDamage {
            damage_specifier: damage,
            amount: damage.amount,
            potency,
            defended,
            missed,
            dodged,
            critical: is_crit && !missed && !dodged,
        }
    }

    pub async fn apply_effect(&mut self, target_index: FighterIndex, effect: Effect) {
        let target = self.battle_mut().get_fighter_mut(target_index);
        if target
            .modifiers
            .list
            .iter()
            .any(|m| m.kind == ModKind::EffectImmunity(effect.kind))
        {
            return;
        }

        let target_name = target.name.clone();
        let should_emit_message = target.apply_effect(effect);

        let message = match effect.kind {
            EffectKind::Flaming => format!("**{}** está queimando!", target_name),
            EffectKind::Burning => format!("**{}** entrou em combustão!", target_name),
            EffectKind::Shocked => format!("**{}** está em choque!", target_name),
            EffectKind::Paralyzed => format!("**{}** paralisou!", target_name),
            EffectKind::Ice => format!("**{}** está congelando!", target_name),
            EffectKind::Wet => format!("**{}** está molhado!", target_name),
            EffectKind::Frozen => format!("**{}** congelou!", target_name),
            EffectKind::Bleeding => format!("**{}** começou a sangrar!", target_name),
            EffectKind::Poisoned => format!("**{}** está envenenado!", target_name),
            EffectKind::Curse => format!("**{}** está com uma maldição!", target_name),
            EffectKind::Exhausted => format!(
                "**{}** está exausto e não pode mais regenerar ether!",
                target_name
            ),
            EffectKind::LowProtection => format!(
                "**{}** está com uma proteção extra a danos leves!",
                target_name
            ),
        };

        if should_emit_message {
            self.battle_mut().deferred_turn_messages.push(message)
        };

        let target = self.battle_mut().get_fighter_mut(target_index);

        if let Some(flaming) = target.get_effect(EffectKind::Flaming) {
            if flaming.amount >= 100 {
                target.remove_effect(flaming);
                target.apply_effect(Effect {
                    amount: 20,
                    kind: EffectKind::Burning,
                    culprit: flaming.culprit,
                });

                self.defer_message(format!(
                    "**{}** queimou tanto que entrou em combustão!",
                    target_name
                ));
            }
        }

        let target = self.battle_mut().get_fighter_mut(target_index);

        if let Some(ice) = target.get_effect(EffectKind::Ice) {
            if ice.amount >= 100 {
                target.remove_effect(ice);
                target.apply_effect(Effect {
                    amount: 1,
                    kind: EffectKind::Frozen,
                    culprit: ice.culprit,
                });

                self.battle_mut()
                    .deferred_turn_messages
                    .push(format!("**{}** congelou completamente!", target_name));
            }
        }

        let target = self.battle_mut().get_fighter_mut(target_index);

        if let Some(shock) = target.get_effect(EffectKind::Shocked) {
            if shock.amount >= 100 {
                target.remove_effect(shock);
                target.apply_effect(Effect {
                    amount: 1,
                    kind: EffectKind::Paralyzed,
                    culprit: shock.culprit,
                });

                self.battle_mut()
                    .deferred_turn_messages
                    .push(format!("**{}** paralisou devido ao choque!", target_name));
            }
        }
    }
}

pub(crate) fn calculate_bad_accuracy_prob(accuracy: u8) -> Probability {
    Probability::new(105u8.saturating_sub(accuracy))
}

pub(crate) fn calculate_falling_probability(
    balance: u8,
    potency: u8,
    culprit_pl: i64,
    target_pl: i64,
    target_composure: Composure,
) -> f64 {
    let mut falling_prob: f64 = match balance {
        0..=10 => 0.5,
        11..=30 => 0.4,
        31..=50 => 0.25,
        51..=80 => 0.15,
        81..=90 => 0.01,
        _ => 0.0,
    };

    match potency {
        0..=3 => falling_prob *= 0.8,
        4..=15 => (),
        16..=25 => falling_prob *= 1.2,
        26..=80 => falling_prob *= 1.5,
        _ => falling_prob *= 2.0,
    };

    if (culprit_pl as f32 * 1.5) < target_pl as f32 {
        falling_prob *= 0.8;
    }

    match target_composure {
        Composure::OnAir(0..=3) => falling_prob *= 1.2,
        Composure::OnAir(_) => falling_prob *= 0.8,
        _ => (),
    }

    if matches!(target_composure, Composure::OnAir(0..)) {
        falling_prob *= 1.1;
    }

    falling_prob.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_falling_probability_clamped_and_accuracy_formula() {
        let p = calculate_falling_probability(0, 90, 500, 100, Composure::OnAir(1));
        assert!((0.0..=1.0).contains(&p));
        assert_eq!(calculate_bad_accuracy_prob(100).value(), 5);
        assert_eq!(calculate_bad_accuracy_prob(250).value(), 0);
        assert_eq!(calculate_bad_accuracy_prob(80).value(), 25);
    }

    #[test]
    fn test_gear_offensive_mitigation_and_relic_passives() {
        let atk_stats = GearStats {
            physical_attack: 20,
            ether_attack: 30,
            ..GearStats::ZERO
        };
        let boosted = apply_attacker_gear_bonuses(
            40,
            DamageKind::Physical,
            &atk_stats,
            true,
            &[RelicPassive::ExecutionDamagePct(25)],
            true,
        );
        // (40 + 20) * 1.25 = 75 -> crit * 1.5 = 113
        assert_eq!(boosted, 113);

        let def_stats = GearStats {
            defense: 40,               // flat -18
            damage_reduction_pct: 80,  // clamped to 50%
            ..GearStats::ZERO
        };
        let mitigated_phys = apply_defender_gear_mitigation(100, DamageKind::Physical, &def_stats, &[]);
        // (100 - 18) * 0.50 = 41
        assert_eq!(mitigated_phys, 41);

        let mitigated_elem = apply_defender_gear_mitigation(
            100,
            DamageKind::Fire,
            &def_stats,
            &[RelicPassive::ElementalWardPct(30)], // 50 + 30 -> clamped at 75%
        );
        // (100 - 18) = 82 * 0.25 = 20.5 -> 21
        assert_eq!(mitigated_elem, 21);

        // Minimum 1 damage preserved when input > 0
        assert_eq!(
            apply_defender_gear_mitigation(5, DamageKind::Physical, &def_stats, &[]),
            1
        );

        let dampened = apply_overload_dampening(20.0, &[RelicPassive::OverloadDampeningPct(35)]);
        assert!((dampened - 13.0).abs() < 1e-6);
    }
}
