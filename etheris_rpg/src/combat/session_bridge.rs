use etheris_core::{
    default_anomalies_for_boss, default_barrier_for_boss, ActiveBattleSession, BattleAnomaly,
    BattleFighterSnapshot, BattleSessionKind, CombatStyle, PartyRow,
};
use etheris_data::BossKind;
use etheris_database::{
    character_model::{skill_kind_to_key, CharacterModel},
    equipment_service::boss_kind_to_key,
    session_service::{
        apply_start_pve_battle, build_allies_snapshots_from_character, start_pve_battle,
        SessionError,
    },
    EtherisDatabase,
};
use rand::{rngs::StdRng, Rng, SeedableRng};

use crate::{
    data::enemies::{get_enemy_by_id, Enemy},
    estimate_enemy_attack,
};

/// Resolve the frontend sprite key corresponding to an [`Enemy`] definition.
pub fn enemy_to_sprite_key(enemy: &Enemy) -> &'static str {
    if let Some(boss) = enemy.boss {
        return match boss {
            BossKind::Garhyan => "garhyan",
            BossKind::Agorath => "agorath",
            BossKind::Orsinium => "orsinium",
            BossKind::Ethria => "ethria",
            BossKind::MicrolordDiabolius => "diabolius",
            BossKind::MacrolordVastorrant => "vastorrant",
            BossKind::AmeliaEcho => "amelia_echo",
            BossKind::Yiuricat => "yiuricat",
        };
    }

    match enemy.identifier {
        "stone_golem" | "wood_golem" | "primordial_colossus" | "citadel_sentinel" => "golem",
        "echo_mimic"
        | "ethereal_hunter"
        | "etherking"
        | "shattered_archivist"
        | "veil_warden"
        | "abnegation_zealot"
        | "rift_stalker"
        | "miniorbs" => "elemental_ether",
        "frost_wolf" | "frost_shaman" | "abominable_maquiran" | "ice_warrior" | "mountain_goat" => {
            "frost_creature"
        }
        "desert_nomad" | "cactoid" | "small_scorpion" | "sand_worm" | "mummy" => "desert_mummy",
        "skeleton" | "undead" | "corrupt_monk" => "undead_skeleton",
        "average_looter" | "bandit" | "hunter" | "newbie_hunter" | "rock_thrower"
        | "mad_scientist" | "mountain_hermit" | "shredder_member" => "bandit",
        _ => "beast",
    }
}

/// Estimate defensive mitigation for Combat 2.0 [`BattleFighterSnapshot`] conversion.
pub fn infer_enemy_defense(enemy: &Enemy) -> i32 {
    let raw = ((enemy.strength + enemy.intelligence) as i32 / 8) + (enemy.resistance / 160) + 2;
    raw.max(4)
}

/// Convert a static [`Enemy`] definition into a Combat 2.0 [`BattleFighterSnapshot`].
pub fn enemy_to_battle_snapshot(
    enemy: &Enemy,
    slot: u8,
    barrier_override: i32,
) -> BattleFighterSnapshot {
    let (style, attack_power) = estimate_enemy_attack(enemy);
    let row = if slot == 0 || style == CombatStyle::Melee {
        PartyRow::Frontline
    } else {
        PartyRow::Backline
    };
    let defense = infer_enemy_defense(enemy);
    let barrier = if barrier_override > 0 && (enemy.boss.is_some() || slot == 0) {
        barrier_override
    } else if let Some(boss) = enemy.boss {
        default_barrier_for_boss(boss_kind_to_key(boss))
    } else {
        0
    };
    let skills = enemy
        .skills
        .iter()
        .map(skill_kind_to_key)
        .map(str::to_string)
        .collect();

    BattleFighterSnapshot::new_enemy(
        enemy.identifier,
        enemy.name,
        slot,
        row,
        style,
        enemy.resistance,
        enemy.vitality,
        enemy.ether,
        barrier,
        attack_power,
        defense,
        skills,
        enemy_to_sprite_key(enemy),
    )
}

/// Expand a primary encounter enemy with its deterministic probabilistic allies up to `max_enemies`.
pub fn expand_enemy_encounter(primary: &Enemy, max_enemies: usize, seed: u64) -> Vec<Enemy> {
    let cap = max_enemies.clamp(1, 4);
    let mut group = vec![primary.clone()];
    let Some(allies) = &primary.allies else {
        return group;
    };

    let mut rng = StdRng::seed_from_u64(seed ^ 0x517C_C1B7_2722_0A95);
    for (prob, ally) in allies {
        if group.len() >= cap {
            break;
        }
        let roll: u8 = rng.gen_range(0..100);
        if roll < prob.value() {
            group.push((**ally).clone());
        }
    }

    group
}

/// Resolve battlefield anomalies, filling boss defaults if none were explicitly provided.
pub fn collect_enemy_anomalies(
    enemies: &[Enemy],
    existing: Vec<BattleAnomaly>,
) -> Vec<BattleAnomaly> {
    if !existing.is_empty() {
        return existing;
    }

    let mut out = Vec::new();
    for enemy in enemies {
        if let Some(boss) = enemy.boss {
            for anomaly in default_anomalies_for_boss(boss_kind_to_key(boss)) {
                if !out.contains(anomaly) {
                    out.push(*anomaly);
                }
            }
        }
    }
    out
}

/// Convert a slice of [`Enemy`] definitions into ordered Combat 2.0 snapshots (slots 0..=3).
pub fn collect_enemy_snapshots(
    enemies: &[Enemy],
    boss_barrier_override: i32,
) -> Vec<BattleFighterSnapshot> {
    enemies
        .iter()
        .take(4)
        .enumerate()
        .map(|(idx, enemy)| enemy_to_battle_snapshot(enemy, idx as u8, boss_barrier_override))
        .collect()
}

/// Bridge [`CharacterModel`], active party, equipment loadout, and [`Enemy`] data into an [`ActiveBattleSession`].
pub fn build_battle_session_from_character(
    character: &CharacterModel,
    kind: BattleSessionKind,
    has_consequences: bool,
    seed: u64,
    anomalies: Vec<BattleAnomaly>,
    enemies: &[Enemy],
    boss_barrier_override: i32,
) -> ActiveBattleSession {
    let mut synced = character.clone();
    synced.sync_hero_party_member();
    let allies = build_allies_snapshots_from_character(&synced);
    let enemy_snapshots = collect_enemy_snapshots(enemies, boss_barrier_override);
    let resolved_anomalies = collect_enemy_anomalies(enemies, anomalies);

    ActiveBattleSession::new(
        format!("pve_{}_{}", character.id, seed),
        kind,
        has_consequences,
        seed,
        resolved_anomalies,
        allies,
        enemy_snapshots,
    )
}

/// Resolve enemy identifiers from `ALL_ENEMIES` and build a Combat 2.0 [`ActiveBattleSession`].
pub fn build_battle_session_from_enemy_ids(
    character: &CharacterModel,
    kind: BattleSessionKind,
    has_consequences: bool,
    seed: u64,
    anomalies: Vec<BattleAnomaly>,
    enemy_ids: &[&str],
    boss_barrier_override: i32,
) -> anyhow::Result<ActiveBattleSession> {
    let mut enemies = Vec::with_capacity(enemy_ids.len());
    for &id in enemy_ids {
        let Some(enemy) = get_enemy_by_id(id) else {
            anyhow::bail!("Inimigo '{id}' não encontrado no catálogo.");
        };
        enemies.push(enemy);
    }
    Ok(build_battle_session_from_character(
        character,
        kind,
        has_consequences,
        seed,
        anomalies,
        &enemies,
        boss_barrier_override,
    ))
}

/// In-memory transactional helper starting a PvE battle from `Enemy` definitions onto `character`.
pub fn start_pve_battle_from_enemies_on_character(
    character: &mut CharacterModel,
    kind: BattleSessionKind,
    has_consequences: bool,
    seed: u64,
    anomalies: Vec<BattleAnomaly>,
    enemies: &[Enemy],
    boss_barrier_override: i32,
) -> Result<ActiveBattleSession, SessionError> {
    let enemy_snapshots = collect_enemy_snapshots(enemies, boss_barrier_override);
    let resolved_anomalies = collect_enemy_anomalies(enemies, anomalies);
    apply_start_pve_battle(
        character,
        kind,
        has_consequences,
        seed,
        resolved_anomalies,
        enemy_snapshots,
    )
}

/// Database CAS transactional helper starting a PvE battle from `Enemy` definitions.
#[allow(clippy::too_many_arguments)]
pub async fn start_pve_battle_from_enemies(
    db: &EtherisDatabase,
    user_id: &str,
    kind: BattleSessionKind,
    has_consequences: bool,
    seed: u64,
    anomalies: Vec<BattleAnomaly>,
    enemies: &[Enemy],
    boss_barrier_override: i32,
) -> Result<ActiveBattleSession, SessionError> {
    let enemy_snapshots = collect_enemy_snapshots(enemies, boss_barrier_override);
    let resolved_anomalies = collect_enemy_anomalies(enemies, anomalies);
    start_pve_battle(
        db,
        user_id,
        kind,
        has_consequences,
        seed,
        resolved_anomalies,
        enemy_snapshots,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use etheris_core::{
        resolve_battle_turn, BattleSessionStatus, BattleTurnAction, ALL_DUNGEONS,
        ALL_SLAYER_TARGETS,
    };
    use etheris_data::world::regions::WorldRegion;
    use etheris_database::idle_service::core_region_to_world;
    use etheris_discord::twilight_model::id::Id;
    use etheris_util::generate_random_character_appearance;

    use crate::data::enemies::{bosses, endgame, get_enemies_by_regions};

    fn dummy_character() -> CharacterModel {
        let mut ch = CharacterModel::new(
            Id::new(987654321),
            "Aris".to_string(),
            vec![],
            vec![],
            generate_random_character_appearance(),
        );
        ch.sync_hero_party_member();
        ch
    }

    #[test]
    fn test_endgame_bosses_stats_styles_and_drops() {
        let amelia = bosses::amelia_echo();
        assert_eq!(amelia.identifier, "amelia_echo");
        assert_eq!(amelia.resistance, 3100);
        assert_eq!(amelia.vitality, 1650);
        assert_eq!(crate::infer_enemy_combat_style(&amelia), CombatStyle::Ether);
        assert_eq!(enemy_to_sprite_key(&amelia), "amelia_echo");
        assert!(amelia
            .drop
            .items
            .iter()
            .any(|i| i.item.identifier == "amelia_crown_shard"));

        let yiuricat = bosses::yiuricat();
        assert_eq!(yiuricat.identifier, "yiuricat");
        assert_eq!(yiuricat.resistance, 3900);
        assert_eq!(yiuricat.vitality, 2100);
        assert_eq!(
            crate::infer_enemy_combat_style(&yiuricat),
            CombatStyle::Ranged
        );
        assert_eq!(enemy_to_sprite_key(&yiuricat), "yiuricat");
        assert_eq!(
            enemy_to_sprite_key(&bosses::microlord_diabolius()),
            "diabolius"
        );
        assert_eq!(
            enemy_to_sprite_key(&bosses::macrolord_vastorrant()),
            "vastorrant"
        );
        assert!(yiuricat
            .drop
            .items
            .iter()
            .any(|i| i.item.identifier == "abnegation_veil_cloth"));
        assert!(yiuricat
            .drop
            .items
            .iter()
            .any(|i| i.item.identifier == "rift_essence"));
    }

    #[test]
    fn test_endgame_regions_dungeons_and_slayer_rosters_exist() {
        for region in [
            WorldRegion::AmeliaCitadel,
            WorldRegion::AbnegationVeil,
            WorldRegion::PrimordialRift,
        ] {
            let enemies = get_enemies_by_regions(&[region]);
            assert!(
                enemies.len() >= 2,
                "Region {region:?} must have multiple encounterable enemies"
            );
        }

        for dungeon in ALL_DUNGEONS {
            for wave in dungeon.waves {
                for &enemy_id in wave.enemy_ids {
                    assert!(
                        get_enemy_by_id(enemy_id).is_some(),
                        "Dungeon {} wave '{}' references unknown enemy '{enemy_id}'",
                        dungeon.id,
                        wave.name
                    );
                }
            }
        }

        for target in ALL_SLAYER_TARGETS {
            let enemy = get_enemy_by_id(target.enemy_id).unwrap_or_else(|| {
                panic!("Missing slayer target '{}' in ALL_ENEMIES", target.enemy_id)
            });
            let region = core_region_to_world(target.region);
            assert!(
                enemy.regions.iter().any(|(r, _)| *r == region),
                "Slayer target '{}' must include region {:?}",
                target.enemy_id,
                region
            );
        }
    }

    #[test]
    fn test_build_battle_session_from_character_bridges_party_and_boss_anomalies() {
        let mut ch = dummy_character();
        ch.stats.strength_level = 65;
        ch.stats.health_level = 55;
        ch.stats.intelligence_level = 45;

        let enemies = vec![bosses::amelia_echo(), endgame::citadel_sentinel()];
        let mut session = build_battle_session_from_character(
            &ch,
            BattleSessionKind::BossFight {
                boss_key: "amelia_echo".into(),
            },
            true,
            42,
            vec![],
            &enemies,
            0,
        );

        assert_eq!(session.status, BattleSessionStatus::Ongoing);
        assert_eq!(session.allies.len(), 1);
        assert_eq!(session.enemies.len(), 2);
        assert_eq!(session.enemies[0].id, "amelia_echo");
        assert_eq!(session.enemies[0].style, CombatStyle::Ether);
        assert_eq!(session.enemies[0].barrier.max, 1400);
        assert_eq!(session.enemies[0].sprite_key, "amelia_echo");
        assert_eq!(session.enemies[1].id, "citadel_sentinel");
        assert_eq!(session.enemies[1].sprite_key, "golem");
        assert!(
            !session.anomalies.is_empty(),
            "Boss encounter should inherit default boss anomalies"
        );

        let hero_id = session.allies[0].id.clone();
        let target_id = session.enemies[0].id.clone();
        let _outcome = resolve_battle_turn(
            &mut session,
            BattleTurnAction::BasicAttack {
                actor_id: hero_id,
                target_id,
            },
        )
        .expect("bridge session should execute a Combat 2.0 turn");
        assert!(session.turn >= 2 || session.status != BattleSessionStatus::Ongoing);
    }

    #[test]
    fn test_start_pve_battle_from_enemies_sets_character_active_battle() {
        let mut ch = dummy_character();
        let enemies = vec![endgame::veil_warden(), endgame::abnegation_zealot()];
        let session = start_pve_battle_from_enemies_on_character(
            &mut ch,
            BattleSessionKind::WildEncounter,
            true,
            777,
            vec![BattleAnomaly::FrostbiteAura],
            &enemies,
            0,
        )
        .expect("should start PvE battle");

        assert!(ch.active_battle.is_some());
        assert_eq!(session.enemies[0].style, CombatStyle::Ranged);
        assert_eq!(session.enemies[0].row, PartyRow::Frontline);
        assert_eq!(session.enemies[1].row, PartyRow::Backline);
        assert_eq!(session.anomalies, vec![BattleAnomaly::FrostbiteAura]);
    }
}
