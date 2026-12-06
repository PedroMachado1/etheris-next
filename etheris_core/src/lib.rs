pub mod account;
pub mod autofarm;
pub mod balance_sim;
pub mod battle_session;
pub mod bestiary;
pub mod combat_v2;
pub mod dungeons;
pub mod equipment;
pub mod event_log;
pub mod factions;
pub mod grid_map;
pub mod idle;
pub mod lineage;
pub mod mastery;
pub mod party;
pub mod professions;
pub mod quests;
pub mod slayer;
pub mod world;

pub use account::*;
pub use autofarm::*;
pub use balance_sim::*;
pub use battle_session::*;
pub use bestiary::*;
pub use combat_v2::*;
pub use dungeons::*;
pub use equipment::*;
pub use event_log::*;
pub use factions::*;
pub use grid_map::*;
pub use idle::*;
pub use lineage::*;
pub use mastery::*;
pub use party::*;
pub use professions::*;
pub use quests::*;
pub use slayer::*;
pub use world::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_record_character_death_is_idempotent_and_inherits_recipes() {
        let mut acc = AccountState::new("user_1".into());
        let summary = FallenCharacterSummary {
            character_id: "char_1".into(),
            name: "Kael".into(),
            generation: 1,
            power_level: 120,
            age: 22,
            cause: "Vitalidade".into(),
            defeated_bosses: vec!["Garhyan".into()],
            died_at: chrono::Utc::now(),
            points_awarded: 0,
            style: CombatStyle::Melee,
            skills: vec!["simple_cut".into()],
            appearance_summary: None,
        };
        let r1 = record_character_death(&mut acc, summary.clone(), &["bread".into()]);
        let r2 = record_character_death(&mut acc, summary, &["bread".into()]);
        assert!(!r1.already_recorded);
        assert!(r2.already_recorded);
        assert_eq!(acc.fallen_characters.len(), 1);
        assert_eq!(acc.generation, 2);
        assert_eq!(acc.lineage_points, r1.points_awarded);
        assert_eq!(
            acc.unlocked_recipes
                .iter()
                .filter(|r| *r == "bread")
                .count(),
            1
        );
    }

    #[test]
    fn test_calculate_lineage_points_scales_with_pl_age_and_bosses() {
        let low = calculate_lineage_points(10, 18, 0);
        let high = calculate_lineage_points(500, 40, 2);
        assert!(high > low);
    }

    #[test]
    fn test_relic_vault_capacity_and_invalid_withdraw() {
        let mut acc = AccountState::new("user_1".into());
        for i in 0..MAX_RELIC_VAULT_SLOTS {
            assert!(store_relic(&mut acc, RelicInstance::mock(&format!("r{i}"))).is_ok());
        }
        assert!(matches!(
            store_relic(&mut acc, RelicInstance::mock("r3")),
            Err(LineageError::VaultFull)
        ));
        assert!(matches!(
            withdraw_relic(&mut acc, 5),
            Err(LineageError::InvalidSlot)
        ));
        assert_eq!(acc.relic_vault.len(), MAX_RELIC_VAULT_SLOTS);
        let removed = withdraw_relic(&mut acc, 1).unwrap();
        assert_eq!(removed.id, "r1");
        assert_eq!(acc.relic_vault.len(), 2);
    }

    #[test]
    fn test_event_log_fifo_cap_50() {
        let mut log = EventLog::default();
        for i in 0..55 {
            log.push(EventLogKind::System, format!("evento {i}"));
        }
        assert_eq!(log.entries().len(), MAX_EVENT_LOG_ENTRIES);
        assert_eq!(log.entries().front().unwrap().message, "evento 5");
        assert_eq!(log.entries().back().unwrap().message, "evento 54");
    }

    #[test]
    fn test_fallen_character_summary_legacy_serde_defaults() {
        use serde::Deserialize;

        use crate::account::test_serde::Val;

        let legacy_val = Val::Map(vec![
            ("character_id".into(), Val::Str("c_old".into())),
            ("name".into(), Val::Str("Antigo".into())),
            ("generation".into(), Val::U64(1)),
            ("power_level".into(), Val::I64(90)),
            ("age".into(), Val::I64(20)),
            ("cause".into(), Val::Str("Queda".into())),
            ("defeated_bosses".into(), Val::Seq(vec![])),
            ("died_at".into(), Val::Str("2026-12-05T12:00:00Z".into())),
            ("points_awarded".into(), Val::U64(38)),
        ]);
        let decoded = FallenCharacterSummary::deserialize(legacy_val).unwrap();
        assert_eq!(decoded.style, CombatStyle::Melee);
        assert!(decoded.skills.is_empty());
        assert!(decoded.appearance_summary.is_none());

        let echo = build_echo_member_from_fallen(&decoded, 1, PartyRow::Backline);
        assert_eq!(echo.id, "echo:c_old");
        assert!(!echo.skills.is_empty());
    }
}
