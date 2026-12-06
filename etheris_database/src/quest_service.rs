use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use etheris_core::{
    abandon_quest, complete_quest_directly, deliver_quest_item, fail_quest, get_quest,
    migrate_legacy_tags_to_quests, record_lore_discovery, record_quest_boss_defeat,
    record_quest_dungeon_clear, record_quest_enemy_kills, record_quest_event_flag,
    record_quest_region_visit, remove_quest_event_flag, start_quest, AccountState,
    QuestCompletionReport, QuestContextSnapshot, QuestError, QuestObjective, QuestProgressUpdate,
    LEGACY_QUEST_TAGS,
};
use etheris_data::{items, world::regions::WorldRegion, BossKind};

use crate::{
    character_model::CharacterModel, equipment_service::boss_kind_to_key,
    idle_service::world_region_to_core,
};

fn all_boss_keys() -> [&'static str; 8] {
    [
        boss_kind_to_key(BossKind::Garhyan),
        boss_kind_to_key(BossKind::Agorath),
        boss_kind_to_key(BossKind::Orsinium),
        boss_kind_to_key(BossKind::Ethria),
        boss_kind_to_key(BossKind::MicrolordDiabolius),
        boss_kind_to_key(BossKind::MacrolordVastorrant),
        boss_kind_to_key(BossKind::AmeliaEcho),
        boss_kind_to_key(BossKind::Yiuricat),
    ]
}

pub fn build_quest_context_snapshot(
    character: &CharacterModel,
    account: &AccountState,
) -> QuestContextSnapshot {
    let mut visited_regions: BTreeSet<etheris_core::RegionId> = character
        .visited_regions
        .iter()
        .copied()
        .map(world_region_to_core)
        .collect();
    let current_region = world_region_to_core(character.region);
    visited_regions.insert(current_region);

    let mut defeated_bosses: BTreeSet<String> = character
        .defeated_bosses
        .iter()
        .map(|b| boss_kind_to_key(*b).to_string())
        .collect();
    for key in all_boss_keys() {
        if account.bestiary.get(key).is_some_and(|e| e.kills > 0) {
            defeated_bosses.insert(key.to_string());
        }
    }

    let bestiary_discoveries = account.bestiary.values().filter(|e| e.kills > 0).count();
    let world_quests_completed = account.world_quests_completed.iter().cloned().collect();

    QuestContextSnapshot {
        player_pl: character.pl,
        current_region,
        visited_regions,
        defeated_bosses,
        bestiary_discoveries,
        world_quests_completed,
    }
}

pub fn apply_quest_rewards(character: &mut CharacterModel, report: &QuestCompletionReport) {
    if report.orbs_awarded > 0 {
        character.add_orbs(report.orbs_awarded);
    }
    if report.xp_awarded > 0 {
        let xp = report.xp_awarded;
        character.health_xp += (xp + 2) / 3;
        character.intelligence_xp += (xp + 2) / 3;
        character.knowledge_xp += (xp + 2) / 5;
        character.strength_xp += (xp + 2) / 3;
    }
    for (item_id, qty) in report.items_awarded.iter() {
        if *qty > 0 {
            if let Some(item) = items::get_item(item_id) {
                character.add_item(item, *qty, None);
            }
        }
    }
}

fn apply_updates_rewards(character: &mut CharacterModel, updates: &[QuestProgressUpdate]) {
    for upd in updates {
        if let Some(report) = &upd.completed {
            apply_quest_rewards(character, report);
        }
    }
}

pub fn ensure_legacy_tags_migrated(character: &mut CharacterModel, now: DateTime<Utc>) -> usize {
    let legacy_tags: BTreeSet<String> = character.tags.iter().cloned().collect();
    let defeated_boss_keys: BTreeSet<String> = character
        .defeated_bosses
        .iter()
        .map(|b| boss_kind_to_key(*b).to_string())
        .collect();

    let migrated = migrate_legacy_tags_to_quests(
        &mut character.quests,
        &legacy_tags,
        &defeated_boss_keys,
        now,
    );
    if migrated > 0 {
        for tag in LEGACY_QUEST_TAGS {
            character.tags.remove(*tag);
        }
    }
    migrated
}

pub fn start_character_quest(
    character: &mut CharacterModel,
    account: &mut AccountState,
    quest_id: &str,
    now: DateTime<Utc>,
    bypass_prereqs: bool,
) -> Result<QuestProgressUpdate, QuestError> {
    let snapshot = build_quest_context_snapshot(character, account);
    let update = start_quest(
        &mut character.quests,
        account,
        quest_id,
        &snapshot,
        now,
        bypass_prereqs,
    )?;
    if let Some(ref rep) = update.completed {
        apply_quest_rewards(character, rep);
    }
    Ok(update)
}

pub fn abandon_character_quest(
    character: &mut CharacterModel,
    quest_id: &str,
) -> Result<(), QuestError> {
    abandon_quest(&mut character.quests, quest_id)
}

pub fn deliver_character_quest_item(
    character: &mut CharacterModel,
    account: &mut AccountState,
    quest_id: &str,
    now: DateTime<Utc>,
) -> Result<(String, usize, QuestProgressUpdate), QuestError> {
    let target_item_id = get_quest(quest_id)
        .and_then(|q| {
            character
                .quests
                .stage_index(q.id)
                .and_then(|idx| q.stages.get(idx))
        })
        .and_then(|stage| match stage.objective {
            QuestObjective::DeliverItem { item_id, .. } => Some(item_id),
            _ => None,
        });

    let available_qty = target_item_id
        .map(|id| {
            character
                .inventory
                .iter()
                .filter(|item| item.identifier == id)
                .map(|item| item.quantity)
                .sum()
        })
        .unwrap_or(0);

    let (item_id, qty, update) = deliver_quest_item(
        &mut character.quests,
        account,
        quest_id,
        world_region_to_core(character.region),
        available_qty,
        now,
    )?;

    if let Some(item) = items::get_item(item_id) {
        character.remove_item(item, qty);
    }
    if let Some(ref rep) = update.completed {
        apply_quest_rewards(character, rep);
    }

    Ok((item_id.to_string(), qty, update))
}

pub fn on_character_enemy_defeated_many(
    character: &mut CharacterModel,
    account: &mut AccountState,
    enemy_id: &str,
    count: u32,
    now: DateTime<Utc>,
) -> Vec<QuestProgressUpdate> {
    let updates = record_quest_enemy_kills(&mut character.quests, account, enemy_id, count, now);
    apply_updates_rewards(character, &updates);
    updates
}

pub fn on_character_enemy_defeated(
    character: &mut CharacterModel,
    account: &mut AccountState,
    enemy_id: &str,
    now: DateTime<Utc>,
) -> Vec<QuestProgressUpdate> {
    on_character_enemy_defeated_many(character, account, enemy_id, 1, now)
}

pub fn on_character_boss_defeated(
    character: &mut CharacterModel,
    account: &mut AccountState,
    boss_key: &str,
    now: DateTime<Utc>,
) -> Vec<QuestProgressUpdate> {
    let updates = record_quest_boss_defeat(&mut character.quests, account, boss_key, now);
    apply_updates_rewards(character, &updates);
    updates
}

pub fn on_character_region_visited(
    character: &mut CharacterModel,
    account: &mut AccountState,
    region: WorldRegion,
    now: DateTime<Utc>,
) -> Vec<QuestProgressUpdate> {
    let updates = record_quest_region_visit(
        &mut character.quests,
        account,
        world_region_to_core(region),
        now,
    );
    apply_updates_rewards(character, &updates);
    updates
}

pub fn on_character_dungeon_cleared(
    character: &mut CharacterModel,
    account: &mut AccountState,
    dungeon_id: &str,
    now: DateTime<Utc>,
) -> Vec<QuestProgressUpdate> {
    let updates = record_quest_dungeon_clear(&mut character.quests, account, dungeon_id, now);
    apply_updates_rewards(character, &updates);
    updates
}

pub fn on_character_quest_event_flag(
    character: &mut CharacterModel,
    account: &mut AccountState,
    quest_id: &str,
    flag: &str,
    now: DateTime<Utc>,
) -> Vec<QuestProgressUpdate> {
    let Some(upd) = record_quest_event_flag(&mut character.quests, account, quest_id, flag, now)
    else {
        return Vec::new();
    };
    let updates = vec![upd];
    apply_updates_rewards(character, &updates);
    updates
}

pub fn remove_character_quest_flag(
    character: &mut CharacterModel,
    quest_id: &str,
    flag: &str,
) -> bool {
    remove_quest_event_flag(&mut character.quests, quest_id, flag)
}

pub fn complete_character_quest_directly(
    character: &mut CharacterModel,
    account: &mut AccountState,
    quest_id: &str,
    now: DateTime<Utc>,
) -> Option<QuestCompletionReport> {
    let report = complete_quest_directly(&mut character.quests, account, quest_id, now)?;
    apply_quest_rewards(character, &report);
    Some(report)
}

pub fn fail_character_quest(
    character: &mut CharacterModel,
    account: &mut AccountState,
    quest_id: &str,
    reason_note: &str,
) -> bool {
    fail_quest(&mut character.quests, account, quest_id, reason_note).is_some()
}

pub fn record_character_lore_read(
    account: &mut AccountState,
    item_id: &str,
    display_name: &str,
) -> bool {
    record_lore_discovery(account, item_id, display_name)
}

#[cfg(test)]
mod tests {
    use etheris_core::{get_dungeon, get_lore_entry, ALL_QUESTS};
    use etheris_discord::twilight_model::id::Id;

    use super::*;

    fn test_char() -> CharacterModel {
        CharacterModel::new(
            Id::new(404),
            "QuestTester".into(),
            vec![],
            vec![],
            Default::default(),
        )
    }

    #[test]
    fn test_cross_crate_quest_items_dungeons_bosses_and_lore_integrity() {
        let valid_boss_keys = all_boss_keys();

        for quest in ALL_QUESTS {
            for (item_id, qty) in quest.rewards.items {
                assert!(*qty > 0);
                assert!(
                    items::get_item(item_id).is_some(),
                    "Missing reward item '{}' in quest '{}'",
                    item_id,
                    quest.id
                );
            }

            if let Some(boss_key) = quest.boss_encounter_key {
                assert!(
                    valid_boss_keys.contains(&boss_key),
                    "Invalid boss_encounter_key '{}' in quest '{}'",
                    boss_key,
                    quest.id
                );
            }

            if let Some(lore_id) = quest.rewards.lore_unlock {
                assert!(
                    get_lore_entry(lore_id).is_some(),
                    "Missing lore entry '{}' in quest '{}'",
                    lore_id,
                    quest.id
                );
            }

            for stage in quest.stages {
                match stage.objective {
                    QuestObjective::ClearDungeon { dungeon_id, .. } => {
                        assert!(
                            get_dungeon(dungeon_id).is_some(),
                            "Missing dungeon '{}' in quest '{}'",
                            dungeon_id,
                            quest.id
                        );
                    }
                    QuestObjective::DeliverItem { item_id, .. } => {
                        assert!(
                            items::get_item(item_id).is_some(),
                            "Missing delivery item '{}' in quest '{}'",
                            item_id,
                            quest.id
                        );
                    }
                    QuestObjective::DefeatBoss { boss_key, .. } => {
                        assert!(
                            valid_boss_keys.contains(&boss_key),
                            "Invalid boss_key '{}' in quest '{}'",
                            boss_key,
                            quest.id
                        );
                    }
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn test_ethria_and_corlyn_quest_flow_rewards_and_lineage_idempotency() {
        let mut ch = test_char();
        ch.pl = 300;
        ch.travel_to(WorldRegion::Tenypt);
        ch.visited_regions.insert(WorldRegion::Tenypt);
        let mut acc = AccountState::new("404".into());
        let now = Utc::now();

        let start_upd =
            start_character_quest(&mut ch, &mut acc, "boss_ethria_temple", now, false).unwrap();
        assert_eq!(start_upd.new_stage_index, 1);

        on_character_enemy_defeated_many(&mut ch, &mut acc, "mummified_swordsman", 3, now);
        assert_eq!(ch.quests.stage_index("boss_ethria_temple"), Some(2));

        let boss_upd = on_character_boss_defeated(&mut ch, &mut acc, "ethria", now);
        assert_eq!(boss_upd.len(), 1);
        assert!(boss_upd[0].completed.is_some());
        assert_eq!(acc.lineage_points, 45);
        assert_eq!(ch.orbs, 1000);

        // Deliver Ethria Katana to Corlyn in Icefields
        on_character_quest_event_flag(
            &mut ch,
            &mut acc,
            "corlyn_abnegation",
            "corlyn_accepted",
            now,
        );
        ch.add_item(items::tool::ETHRIA_KATANA, 1, None);
        ch.travel_to(WorldRegion::Icefields);

        let (item_id, qty, corlyn_upd) =
            deliver_character_quest_item(&mut ch, &mut acc, "corlyn_abnegation", now).unwrap();
        assert_eq!(item_id, "ethria_katana");
        assert_eq!(qty, 1);
        assert!(corlyn_upd.completed.is_some());
        assert!(!ch.has_item(&items::tool::ETHRIA_KATANA, 1));
        assert_eq!(acc.lineage_points, 95);
        assert!(acc
            .discovered_lore
            .contains(&"yiuricat_prophecy".to_string()));

        // Gen 2 completing boss_ethria_temple grants orbs/xp again, but 0 extra lineage_points
        let mut gen2 = test_char();
        gen2.pl = 300;
        gen2.travel_to(WorldRegion::Tenypt);
        gen2.visited_regions.insert(WorldRegion::Tenypt);
        start_character_quest(&mut gen2, &mut acc, "boss_ethria_temple", now, false).unwrap();
        let gen2_boss = on_character_boss_defeated(&mut gen2, &mut acc, "ethria", now);
        assert_eq!(
            gen2_boss[0]
                .completed
                .as_ref()
                .unwrap()
                .lineage_points_awarded,
            0
        );
        assert_eq!(acc.lineage_points, 95);
    }

    #[test]
    fn test_ensure_legacy_tags_migrated_cleans_character_tags() {
        let mut ch = test_char();
        ch.insert_tag("knows_about_shredders".to_string());
        ch.insert_tag("hated_by_shredders".to_string());
        ch.insert_tag("has_known_vinizi".to_string());
        ch.insert_tag("vinizi_first_stage".to_string());
        ch.insert_tag("custom_non_quest_tag".to_string());
        ch.defeated_bosses.insert(BossKind::Garhyan);

        let count = ensure_legacy_tags_migrated(&mut ch, Utc::now());
        assert_eq!(count, 4);
        assert!(ch.quests.is_completed("shredders_pact"));
        assert!(ch.quests.is_active("vinizi_mark"));
        assert!(!ch.has_tag("knows_about_shredders"));
        assert!(!ch.has_tag("hated_by_shredders"));
        assert!(ch.has_tag("custom_non_quest_tag"));
    }
}
