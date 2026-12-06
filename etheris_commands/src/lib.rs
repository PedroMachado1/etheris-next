mod macros;
mod prelude;
pub mod util;

use etheris_framework::Command;
use once_cell::sync::Lazy;
use std::collections::HashMap;

type BoxedCommand = Box<dyn Command + Send + Sync>;

#[macro_export]
macro_rules! register_command {
    ($map:expr, $command_pat:expr) => {{
        use $crate::prelude::*;
        let cmd = $command_pat;
        $map.insert(
            // Build the command with a dummy ID just to get its name
            cmd.build_command(Id::new(12345678)).command.name,
            Box::new(cmd),
        );
    }};
}

mod adm;
mod allocate;
mod autofarm;
mod battle;
mod bencaos;
mod bestiario;
mod common;
mod consume;
mod craft;
mod daily;
mod deallocate;
mod dungeon;
mod equip;
mod equipment;
mod event_log;
mod explore;
mod forge;
mod hunt;
mod idle;
mod infos;
mod inventory;
mod learn;
mod lineage;
mod mastery;
mod meditate;
mod professions;
mod profile;
mod quests;
mod read;
mod refine;
mod register;
mod relics;
mod rest;
mod sell;
mod shop;
mod skills;
mod slayer;
mod stats;
mod study;
mod train;
mod travel;
mod tutorial;
mod unequip;
mod usecmd;
mod work;

mod test;

mod rank;
mod send;
mod skill;

pub type CommandMap = HashMap<String, BoxedCommand>;

pub static COMMANDS: Lazy<CommandMap> = Lazy::new(|| {
    let mut map: CommandMap = HashMap::new();

    register_command!(map, test::TestCommand);

    register_command!(map, common::PingCommand);
    register_command!(map, tutorial::TutorialCommand);
    register_command!(map, register::RegisterCommand);
    register_command!(map, profile::ProfileCommand);
    register_command!(map, lineage::LineageCommand);
    register_command!(map, relics::RelicsCommand);
    register_command!(map, professions::ProfessionsCommand);
    register_command!(map, mastery::MasteryCommand);
    register_command!(map, event_log::Event_logCommand);
    register_command!(map, skills::SkillsCommand);
    register_command!(map, infos::WalletCommand);
    register_command!(map, train::TrainCommand);
    register_command!(map, allocate::AllocateCommand);
    register_command!(map, deallocate::DeallocateCommand);
    register_command!(map, daily::DailyCommand);
    register_command!(map, study::StudyCommand);
    register_command!(map, battle::BattleCommand);
    register_command!(map, travel::TravelCommand);
    register_command!(map, rest::RestCommand);
    register_command!(map, learn::LearnCommand);
    register_command!(map, work::WorkCommand);
    register_command!(map, stats::StatsCommand);
    register_command!(map, shop::ShopCommand);
    register_command!(map, hunt::HuntCommand);
    register_command!(map, usecmd::UsecmdCommand);
    register_command!(map, inventory::InventoryCommand);
    register_command!(map, equip::EquipCommand);
    register_command!(map, unequip::UnequipCommand);
    register_command!(map, equipment::EquipmentCommand);
    register_command!(map, forge::ForgeCommand);
    register_command!(map, refine::RefineCommand);
    register_command!(map, read::ReadCommand);
    register_command!(map, explore::ExploreCommand);
    register_command!(map, consume::ConsumeCommand);
    register_command!(map, craft::CraftCommand);
    register_command!(map, adm::AdmCommand);
    register_command!(map, sell::SellCommand);
    register_command!(map, meditate::MeditateCommand);
    register_command!(map, bencaos::BencaosCommand);
    register_command!(map, dungeon::DungeonCommand);
    register_command!(map, slayer::SlayerCommand);
    register_command!(map, quests::QuestsCommand);
    register_command!(map, bestiario::BestiarioCommand);

    autofarm::register_commands(&mut map);
    idle::register_commands(&mut map);
    send::register_commands(&mut map);
    skill::register_commands(&mut map);
    rank::register_commands(&mut map);

    map
});

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use etheris_discord::twilight_model::id::Id;

    use super::*;

    fn is_valid_discord_identifier(segment: &str) -> bool {
        let len = segment.chars().count();
        (1..=32).contains(&len)
            && segment == segment.to_lowercase()
            && segment
                .chars()
                .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
    }

    #[test]
    fn test_commands_registry_has_expected_core_commands() {
        assert!(COMMANDS.len() >= 40);
        for required in [
            "registrar",
            "perfil",
            "idle iniciar",
            "equipamentos",
            "forjar",
            "refinar",
            "dungeon",
            "slayer",
            "autofarm iniciar",
            "quests",
            "bestiario",
            "linhagem",
            "reliquias",
            "log",
            "tutorial",
        ] {
            assert!(
                COMMANDS.contains_key(required),
                "missing expected command: {required}"
            );
        }
    }

    #[test]
    fn test_all_commands_comply_with_discord_limits_and_naming() {
        for (key, cmd) in COMMANDS.iter() {
            let built = cmd.build_command(Id::new(1)).build();
            assert_eq!(key, &built.name);

            let segments: Vec<&str> = key.split_ascii_whitespace().collect();
            assert!(
                (1..=2).contains(&segments.len()),
                "invalid command segment count for '{key}'"
            );
            for seg in segments {
                assert!(
                    is_valid_discord_identifier(seg),
                    "invalid command segment '{seg}' in '{key}'"
                );
            }

            let desc_len = built.description.chars().count();
            assert!(
                (1..=100).contains(&desc_len),
                "description out of bounds (1..=100) for '{key}': len={desc_len}"
            );
            assert!(
                built.options.len() <= 25,
                "too many options for '{key}': {}",
                built.options.len()
            );

            for option in &built.options {
                assert!(
                    is_valid_discord_identifier(&option.name),
                    "invalid option name '{}' in '{key}'",
                    option.name
                );
                let opt_desc_len = option.description.chars().count();
                assert!(
                    (1..=100).contains(&opt_desc_len),
                    "option description out of bounds for '{key} {}': len={opt_desc_len}",
                    option.name
                );
            }
        }
    }

    #[test]
    fn test_no_parent_command_conflicts_between_standalone_and_subcommand_group() {
        let mut standalone = HashSet::new();
        let mut group_parents = HashSet::new();

        for key in COMMANDS.keys() {
            let mut parts = key.split_ascii_whitespace();
            let first = parts.next().unwrap();
            if parts.next().is_some() {
                group_parents.insert(first);
            } else {
                standalone.insert(first);
            }
        }

        let conflicts: Vec<_> = standalone.intersection(&group_parents).copied().collect();
        assert!(
            conflicts.is_empty(),
            "parent commands cannot be both standalone and subcommand group: {conflicts:?}"
        );
    }
}
