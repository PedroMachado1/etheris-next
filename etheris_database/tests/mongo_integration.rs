use bson::doc;
use chrono::Duration;
use etheris_data::{items, world::regions::WorldRegion};
use etheris_database::{
    common::{ConcurrencyConflictError, DatabaseDateTime},
    EtherisDatabase,
};
use etheris_discord::twilight_model::id::Id;
use tokio::sync::Barrier;

async fn setup_test_db(test_name: &str) -> Option<EtherisDatabase> {
    let uri = match std::env::var("MONGO_TEST_URI") {
        Ok(uri) if !uri.trim().is_empty() => uri,
        _ => {
            eprintln!("[SKIP] MONGO_TEST_URI not set — skipping {test_name}");
            return None;
        }
    };

    let db_name = format!(
        "etheris_test_{test_name}_{}",
        bson::oid::ObjectId::new().to_hex()
    );
    let db = EtherisDatabase::connect(&uri, db_name)
        .await
        .expect("connect test MongoDB");
    db.setup().await.expect("ensure MongoDB indexes");
    Some(db)
}

async fn teardown_test_db(db: &EtherisDatabase) {
    let _ = db.db().drop(None).await;
}

#[tokio::test]
async fn integration_atomic_refill_preserves_concurrent_orbs_and_inventory() {
    let Some(db) = setup_test_db("atomic_refill").await else {
        return;
    };

    let user_id = Id::new(1001);
    let account = db.accounts().get_or_create_by_user("1001").await.unwrap();
    let mut character = db
        .characters()
        .register_character(
            user_id,
            Some(account.id),
            account.state.generation,
            vec![],
            100,
            "RefillHero".into(),
            vec![],
            vec![],
        )
        .await
        .unwrap();

    character.last_refill = DatabaseDateTime(chrono::Utc::now() - Duration::hours(6));
    character.action_points = 0;
    character.stats.resistance.value = 10;
    db.characters().save(character.clone()).await.unwrap();

    let refilled_candidates = db.characters().get_all_refilled_characters().await.unwrap();
    assert_eq!(refilled_candidates.len(), 1);
    let char_for_refill = refilled_candidates[0].clone();

    let mut char_for_cmd = db
        .characters()
        .get_by_id(character.id)
        .await
        .unwrap()
        .unwrap();
    char_for_cmd.orbs = 777;
    char_for_cmd.add_item(items::consumable::SLICE_OF_BREAD, 3, None);
    db.characters().save(char_for_cmd).await.unwrap();

    let outcome = db
        .characters()
        .apply_refill(&char_for_refill, DatabaseDateTime::now())
        .await
        .unwrap();
    assert!(outcome.applied);
    assert!(outcome.action_points_refilled);

    let reloaded = db
        .characters()
        .get_by_id(character.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(reloaded.action_points, reloaded.max_action_points);
    assert_eq!(
        reloaded.stats.resistance.value,
        reloaded.stats.resistance.max
    );
    assert_eq!(reloaded.orbs, 777);
    let bread_qty = reloaded
        .inventory_stock_map()
        .get("slice_of_bread")
        .copied()
        .unwrap_or(0);
    assert_eq!(bread_qty, 8);

    // Repeating with stale last_refill snapshot must be a no-op (no duplicate DM)
    let second_outcome = db
        .characters()
        .apply_refill(&char_for_refill, DatabaseDateTime::now())
        .await
        .unwrap();
    assert!(!second_outcome.applied);
    assert!(!second_outcome.action_points_refilled);

    teardown_test_db(&db).await;
}

#[tokio::test]
async fn integration_optimistic_locking_detects_stale_character_and_account_saves() {
    let Some(db) = setup_test_db("optimistic_lock").await else {
        return;
    };

    let mut acc1 = db.accounts().get_or_create_by_user("2001").await.unwrap();
    let mut acc2 = db.accounts().get_by_user("2001").await.unwrap().unwrap();
    assert_eq!(acc1.version, 0);

    acc1.state.lineage_points += 15;
    db.accounts().save_checked(&mut acc1).await.unwrap();
    assert_eq!(acc1.version, 1);

    acc2.state.lineage_points += 30;
    let acc_err = db.accounts().save_checked(&mut acc2).await.unwrap_err();
    assert!(acc_err.downcast_ref::<ConcurrencyConflictError>().is_some());

    let mut ch1 = db
        .characters()
        .register_character(
            Id::new(2001),
            Some(acc1.id),
            acc1.state.generation,
            vec![],
            10,
            "CasHero".into(),
            vec![],
            vec![],
        )
        .await
        .unwrap();
    let mut ch2 = db.characters().get_by_id(ch1.id).await.unwrap().unwrap();

    ch1.orbs = 250;
    db.characters().save_checked(&mut ch1).await.unwrap();
    assert_eq!(ch1.version, 1);

    ch2.orbs = 999;
    let ch_err = db.characters().save_checked(&mut ch2).await.unwrap_err();
    assert!(ch_err.downcast_ref::<ConcurrencyConflictError>().is_some());

    let final_ch = db.characters().get_by_id(ch1.id).await.unwrap().unwrap();
    assert_eq!(final_ch.orbs, 250);
    assert_eq!(final_ch.version, 1);

    teardown_test_db(&db).await;
}

#[tokio::test]
async fn integration_concurrent_record_death_is_idempotent() {
    let Some(db) = setup_test_db("concurrent_death").await else {
        return;
    };

    let account = db.accounts().get_or_create_by_user("3001").await.unwrap();
    let mut character = db
        .characters()
        .register_character(
            Id::new(3001),
            Some(account.id),
            account.state.generation,
            vec![],
            50,
            "FallenOne".into(),
            vec![],
            vec![],
        )
        .await
        .unwrap();
    character.alive = false;
    character.stats.vitality.value = 0;
    db.characters().save(character.clone()).await.unwrap();

    let workers = 5usize;
    let barrier = std::sync::Arc::new(Barrier::new(workers));
    let mut handles = Vec::with_capacity(workers);

    for _ in 0..workers {
        let db_clone = db.clone();
        let char_clone = character.clone();
        let barrier_clone = barrier.clone();
        handles.push(tokio::spawn(async move {
            barrier_clone.wait().await;
            db_clone
                .accounts()
                .record_death_for_character(&char_clone, "Vitalidade".to_string())
                .await
        }));
    }

    let mut fresh_recordings = 0usize;
    for handle in handles {
        let report = handle.await.unwrap().unwrap();
        if !report.already_recorded {
            fresh_recordings += 1;
        }
    }

    assert_eq!(fresh_recordings, 1);
    let final_acc = db.accounts().get_by_user("3001").await.unwrap().unwrap();
    assert_eq!(final_acc.state.fallen_characters.len(), 1);
    assert_eq!(final_acc.state.generation, 2);

    teardown_test_db(&db).await;
}

#[tokio::test]
async fn integration_cooldown_upsert_prevents_duplicates_and_respects_expiry() {
    let Some(db) = setup_test_db("cooldowns").await else {
        return;
    };

    db.cooldowns()
        .create_cooldown("4001", "daily", Duration::minutes(10))
        .await
        .unwrap();
    db.cooldowns()
        .create_cooldown("4001", "daily", Duration::minutes(20))
        .await
        .unwrap();

    let coll = db.db().collection::<bson::Document>("cooldowns");
    let count = coll
        .count_documents(doc! { "user_id": "4001", "identifier": "daily" }, None)
        .await
        .unwrap();
    assert_eq!(count, 1);

    let active = db
        .cooldowns()
        .get_user_cooldown("4001".into(), "daily".into())
        .await
        .unwrap();
    assert!(active.is_some());

    db.cooldowns()
        .create_cooldown("4001", "expired_cmd", Duration::seconds(-5))
        .await
        .unwrap();
    let expired = db
        .cooldowns()
        .get_user_cooldown("4001".into(), "expired_cmd".into())
        .await
        .unwrap();
    assert!(expired.is_none());

    teardown_test_db(&db).await;
}

#[tokio::test]
async fn integration_rankings_exclude_dead_and_cross_instance_sees_writes() {
    let Some(bot_db) = setup_test_db("cross_instance").await else {
        return;
    };
    let uri = std::env::var("MONGO_TEST_URI").unwrap();
    let api_db = EtherisDatabase::connect(&uri, bot_db.database_name())
        .await
        .unwrap();

    let mut dead_rich = bot_db
        .characters()
        .register_character(
            Id::new(5001),
            None,
            1,
            vec![],
            5000,
            "DeadRich".into(),
            vec![],
            vec![],
        )
        .await
        .unwrap();
    dead_rich.alive = false;
    dead_rich.pl = 9999;
    bot_db.characters().save(dead_rich).await.unwrap();

    let mut alive_hero = bot_db
        .characters()
        .register_character(
            Id::new(5002),
            None,
            1,
            vec![],
            500,
            "AliveHero".into(),
            vec![],
            vec![],
        )
        .await
        .unwrap();
    bot_db.characters().save(alive_hero.clone()).await.unwrap();

    let seen_by_api = api_db
        .characters()
        .get_by_user("5002")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(seen_by_api.orbs, 500);

    alive_hero.orbs = 900;
    bot_db.characters().save(alive_hero).await.unwrap();

    let updated_by_api = api_db
        .characters()
        .get_by_user("5002")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(updated_by_api.orbs, 900);

    let orbs_rank = api_db
        .characters()
        .get_orbs_ranking(WorldRegion::Greenagis)
        .await
        .unwrap();
    assert_eq!(orbs_rank.len(), 1);
    assert_eq!(orbs_rank[0].name, "AliveHero");

    let pl_rank = api_db
        .characters()
        .get_pl_ranking(WorldRegion::Greenagis)
        .await
        .unwrap();
    assert_eq!(pl_rank.len(), 1);
    assert_eq!(pl_rank[0].name, "AliveHero");

    teardown_test_db(&bot_db).await;
}

#[tokio::test]
async fn integration_reset_all_action_points_only_refills_alive_characters_below_max() {
    let Some(db) = setup_test_db("reset_all_ap").await else {
        return;
    };

    let mut depleted = db
        .characters()
        .register_character(
            Id::new(6001),
            None,
            1,
            vec![],
            0,
            "DepletedHero".into(),
            vec![],
            vec![],
        )
        .await
        .unwrap();
    depleted.action_points = 2;
    db.characters().save(depleted.clone()).await.unwrap();
    let depleted_version_before = db
        .characters()
        .get_by_id(depleted.id)
        .await
        .unwrap()
        .unwrap()
        .version;

    // Newly registered character starts with bonus AP (30 > 10); must not be downgraded.
    let bonus = db
        .characters()
        .register_character(
            Id::new(6002),
            None,
            1,
            vec![],
            0,
            "BonusHero".into(),
            vec![],
            vec![],
        )
        .await
        .unwrap();

    let mut full = db
        .characters()
        .register_character(
            Id::new(6003),
            None,
            1,
            vec![],
            0,
            "FullHero".into(),
            vec![],
            vec![],
        )
        .await
        .unwrap();
    full.action_points = full.max_action_points;
    db.characters().save(full.clone()).await.unwrap();
    let full_version_before = db
        .characters()
        .get_by_id(full.id)
        .await
        .unwrap()
        .unwrap()
        .version;

    let mut zero_vitality = db
        .characters()
        .register_character(
            Id::new(6004),
            None,
            1,
            vec![],
            0,
            "ZeroVitHero".into(),
            vec![],
            vec![],
        )
        .await
        .unwrap();
    zero_vitality.action_points = 1;
    zero_vitality.stats.vitality.value = 0;
    db.characters().save(zero_vitality.clone()).await.unwrap();

    let mut dead = db
        .characters()
        .register_character(
            Id::new(6005),
            None,
            1,
            vec![],
            0,
            "DeadHero".into(),
            vec![],
            vec![],
        )
        .await
        .unwrap();
    dead.action_points = 1;
    dead.alive = false;
    db.characters().save(dead.clone()).await.unwrap();

    let modified = db.characters().reset_all_action_points().await.unwrap();
    assert_eq!(modified, 1);

    let depleted_after = db
        .characters()
        .get_by_id(depleted.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        depleted_after.action_points,
        depleted_after.max_action_points
    );
    assert_eq!(depleted_after.version, depleted_version_before + 1);

    let bonus_after = db.characters().get_by_id(bonus.id).await.unwrap().unwrap();
    assert_eq!(bonus_after.action_points, 30);

    let full_after = db.characters().get_by_id(full.id).await.unwrap().unwrap();
    assert_eq!(full_after.action_points, full_after.max_action_points);
    assert_eq!(full_after.version, full_version_before);

    let zero_vit_after = db
        .characters()
        .get_by_id(zero_vitality.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(zero_vit_after.action_points, 1);

    let dead_after = db.characters().get_by_id(dead.id).await.unwrap().unwrap();
    assert_eq!(dead_after.action_points, 1);

    // Test targeted reset on a single character
    let mut target = db.characters().get_by_id(full.id).await.unwrap().unwrap();
    target.action_points = 0;
    db.characters().save(target.clone()).await.unwrap();

    assert!(db
        .characters()
        .reset_character_action_points(target.id)
        .await
        .unwrap());
    assert!(!db
        .characters()
        .reset_character_action_points(target.id)
        .await
        .unwrap());

    let target_after = db.characters().get_by_id(target.id).await.unwrap().unwrap();
    assert_eq!(target_after.action_points, target_after.max_action_points);

    teardown_test_db(&db).await;
}
