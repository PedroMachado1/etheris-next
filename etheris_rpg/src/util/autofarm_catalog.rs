use etheris_common::clear_string;
use etheris_core::{
    default_anomalies_for_boss, default_barrier_for_boss, dungeon_bestiary_key,
    find_dungeon_flexible, AutoFarmDropSpec, AutoFarmTargetKind, AutoFarmTargetSnapshot,
    CombatStyle,
};
use etheris_database::equipment_service::boss_kind_to_key;

use crate::{
    data::enemies::{get_enemy_by_id, Enemy, ALL_ENEMIES},
    infer_enemy_combat_style,
};

pub fn estimate_enemy_attack(enemy: &Enemy) -> (CombatStyle, i32) {
    let style = infer_enemy_combat_style(enemy);
    let stat = match style {
        CombatStyle::Melee => enemy.strength as f64,
        CombatStyle::Ranged => enemy.strength as f64 * 0.6 + enemy.intelligence as f64 * 0.4,
        CombatStyle::Ether => enemy.intelligence as f64,
    };
    let atk = ((10.0 + stat * 2.0) * (enemy.potential.to_f64() * 0.65))
        .round()
        .max(6.0) as i32;
    (style, atk)
}

pub fn find_enemy_flexible(query: &str) -> Option<Enemy> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(exact) = get_enemy_by_id(trimmed) {
        return Some(exact);
    }
    let norm = clear_string(trimmed);
    ALL_ENEMIES
        .iter()
        .find(|e| clear_string(e.identifier) == norm || clear_string(e.name) == norm)
        .or_else(|| {
            ALL_ENEMIES.iter().find(|e| {
                clear_string(e.name).contains(&norm) || clear_string(e.identifier).contains(&norm)
            })
        })
        .cloned()
}

pub fn build_autofarm_target_snapshot(query: &str) -> Option<AutoFarmTargetSnapshot> {
    if let Some(dungeon) = find_dungeon_flexible(query) {
        let mut total_hp = 0i32;
        let mut total_barrier = 0i32;
        let mut peak_atk = 10i32;
        let mut last_style = CombatStyle::Melee;

        for wave in dungeon.waves {
            let mut wave_atk_sum = 0i32;
            for &eid in wave.enemy_ids {
                let Some(e) = get_enemy_by_id(eid) else {
                    continue;
                };
                total_hp += e.resistance + e.vitality;
                let (style, atk) = estimate_enemy_attack(&e);
                wave_atk_sum = wave_atk_sum.saturating_add(atk);
                last_style = style;

                if wave.boss_barrier_override > 0 && (e.boss.is_some() || wave.enemy_ids.len() == 1)
                {
                    total_barrier += wave.boss_barrier_override;
                } else if let Some(b) = e.boss {
                    total_barrier += default_barrier_for_boss(boss_kind_to_key(b));
                }
            }
            peak_atk = peak_atk.max(wave_atk_sum);
        }

        let drops = dungeon
            .chest_drops
            .iter()
            .map(|d| AutoFarmDropSpec {
                item_id: d.item_id.to_string(),
                min_qty: d.min_qty,
                max_qty: d.max_qty,
                chance_pct: d.chance_pct,
            })
            .collect();

        return Some(AutoFarmTargetSnapshot {
            target_kind: AutoFarmTargetKind::Dungeon,
            target_key: dungeon_bestiary_key(dungeon.id),
            enemy_id_for_slayer: None,
            display_name: dungeon.display_name.to_string(),
            combat_style: last_style,
            total_hp: total_hp.max(50),
            barrier: total_barrier,
            attack_power: peak_atk,
            defense: (dungeon.tier as i32) * 5,
            anomaly: Some(dungeon.anomaly),
            waves: dungeon.waves.len() as u8,
            orbs_range: dungeon.chest_orbs,
            xp_range: dungeon.chest_xp,
            drops,
            relic_boss_key: Some(dungeon.relic_boss_key.to_string()),
            relic_drop_chance_pct: 12,
        });
    }

    let enemy = find_enemy_flexible(query)?;
    let (combat_style, attack_power) = estimate_enemy_attack(&enemy);
    let boss_key = enemy.boss.map(boss_kind_to_key);
    let barrier = boss_key.map(default_barrier_for_boss).unwrap_or(0);
    let anomaly = boss_key.and_then(|k| default_anomalies_for_boss(k).first().copied());
    let drops = enemy
        .drop
        .items
        .iter()
        .map(|d| AutoFarmDropSpec {
            item_id: d.item.identifier.to_string(),
            min_qty: d.amount.0.max(1) as usize,
            max_qty: d.amount.1.max(d.amount.0).max(1) as usize,
            chance_pct: d.probability.value(),
        })
        .collect();

    Some(AutoFarmTargetSnapshot {
        target_kind: AutoFarmTargetKind::Enemy,
        target_key: enemy.identifier.to_string(),
        enemy_id_for_slayer: Some(enemy.identifier.to_string()),
        display_name: enemy.name.to_string(),
        combat_style,
        total_hp: (enemy.resistance + enemy.vitality).max(20),
        barrier,
        attack_power,
        defense: ((enemy.strength as i32) / 5).max(0),
        anomaly,
        waves: 1,
        orbs_range: (enemy.drop.orbs.0 as i64, enemy.drop.orbs.1 as i64),
        xp_range: (enemy.drop.xp.0.max(0) as u32, enemy.drop.xp.1.max(0) as u32),
        drops,
        relic_boss_key: boss_key.map(str::to_string),
        relic_drop_chance_pct: if boss_key.is_some() { 10 } else { 0 },
    })
}
