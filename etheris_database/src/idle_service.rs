use chrono::{DateTime, Utc};
use etheris_core::{
    preview_idle_session, settle_idle_session, start_idle_session, AccountState, ActiveIdleSession,
    BiomeKind, IdleError, IdleSettleMode, IdleSettlementReport, IdleStopReason, RegionId,
};
use etheris_data::{
    items,
    world::regions::{RegionKind, WorldRegion},
};

use crate::character_model::CharacterModel;

pub const fn world_region_to_core(region: WorldRegion) -> RegionId {
    match region {
        WorldRegion::Greenagis => RegionId::Greenagis,
        WorldRegion::Emerelis => RegionId::Emerelis,
        WorldRegion::Gloomwood => RegionId::Gloomwood,
        WorldRegion::Metrolis => RegionId::Metrolis,
        WorldRegion::Mudland => RegionId::Mudland,
        WorldRegion::Murkswamp => RegionId::Murkswamp,
        WorldRegion::Sunreach => RegionId::Sunreach,
        WorldRegion::Tenypt => RegionId::Tenypt,
        WorldRegion::Ethergrove => RegionId::Ethergrove,
        WorldRegion::Starbreeze => RegionId::Starbreeze,
        WorldRegion::Icefields => RegionId::Icefields,
        WorldRegion::SwordTown => RegionId::SwordTown,
        WorldRegion::Sandywater => RegionId::Sandywater,
        WorldRegion::Midgrass => RegionId::Midgrass,
        WorldRegion::Wornpeaks => RegionId::Wornpeaks,
        WorldRegion::AmeliaCitadel => RegionId::AmeliaCitadel,
        WorldRegion::AbnegationVeil => RegionId::AbnegationVeil,
        WorldRegion::PrimordialRift => RegionId::PrimordialRift,
    }
}

pub const fn core_region_to_world(region: RegionId) -> WorldRegion {
    match region {
        RegionId::Greenagis => WorldRegion::Greenagis,
        RegionId::Emerelis => WorldRegion::Emerelis,
        RegionId::Gloomwood => WorldRegion::Gloomwood,
        RegionId::Metrolis => WorldRegion::Metrolis,
        RegionId::Mudland => WorldRegion::Mudland,
        RegionId::Murkswamp => WorldRegion::Murkswamp,
        RegionId::Sunreach => WorldRegion::Sunreach,
        RegionId::Tenypt => WorldRegion::Tenypt,
        RegionId::Ethergrove => WorldRegion::Ethergrove,
        RegionId::Starbreeze => WorldRegion::Starbreeze,
        RegionId::Icefields => WorldRegion::Icefields,
        RegionId::SwordTown => WorldRegion::SwordTown,
        RegionId::Sandywater => WorldRegion::Sandywater,
        RegionId::Midgrass => WorldRegion::Midgrass,
        RegionId::Wornpeaks => WorldRegion::Wornpeaks,
        RegionId::AmeliaCitadel => WorldRegion::AmeliaCitadel,
        RegionId::AbnegationVeil => WorldRegion::AbnegationVeil,
        RegionId::PrimordialRift => WorldRegion::PrimordialRift,
    }
}

pub const fn region_kind_to_core(kind: RegionKind) -> BiomeKind {
    match kind {
        RegionKind::Plains => BiomeKind::Plains,
        RegionKind::Forest => BiomeKind::Forest,
        RegionKind::Swamp => BiomeKind::Swamp,
        RegionKind::Desert => BiomeKind::Desert,
        RegionKind::EtherealForest => BiomeKind::EtherealForest,
        RegionKind::City => BiomeKind::City,
        RegionKind::Mountains => BiomeKind::Mountains,
        RegionKind::Savannah => BiomeKind::Savannah,
        RegionKind::Tundra => BiomeKind::Tundra,
        RegionKind::Citadel => BiomeKind::Citadel,
        RegionKind::Rift => BiomeKind::Rift,
    }
}

pub fn preview_character_idle(
    character: &CharacterModel,
    account: &AccountState,
    now: DateTime<Utc>,
) -> Result<IdleSettlementReport, IdleError> {
    let Some(session) = &character.active_idle else {
        return Err(IdleError::NoActiveSession);
    };
    let stock = character.inventory_stock_map();
    preview_idle_session(session, &character.professions, account, &stock, now)
}

pub fn settle_character_idle(
    character: &mut CharacterModel,
    account: &mut AccountState,
    now: DateTime<Utc>,
    mode: IdleSettleMode,
) -> Result<IdleSettlementReport, IdleError> {
    let mut stock = character.inventory_stock_map();
    let report = settle_idle_session(
        &mut character.active_idle,
        &mut character.professions,
        account,
        &mut stock,
        now,
        mode,
    )?;

    for (item_id, qty) in report.consumed_items.iter() {
        if *qty > 0 {
            if let Some(item) = items::get_item(item_id) {
                character.remove_item(item, *qty);
            }
        }
    }

    for (item_id, qty) in report.produced_items.iter() {
        if *qty > 0 {
            if let Some(item) = items::get_item(item_id) {
                character.add_item(item, *qty, None);
            }
        }
    }

    Ok(report)
}

pub fn start_character_idle(
    character: &mut CharacterModel,
    account: &mut AccountState,
    action_id: &str,
    now: DateTime<Utc>,
) -> Result<(Option<IdleSettlementReport>, ActiveIdleSession), IdleError> {
    let region = world_region_to_core(character.region);

    if let Some(existing_session) = &character.active_idle {
        // Validate atomically on clones before committing the settlement of the previous activity
        let mut sim_active = Some(existing_session.clone());
        let mut sim_profs = character.professions.clone();
        let mut sim_account = account.clone();
        let mut sim_stock = character.inventory_stock_map();

        settle_idle_session(
            &mut sim_active,
            &mut sim_profs,
            &mut sim_account,
            &mut sim_stock,
            now,
            IdleSettleMode::Stop(IdleStopReason::SwitchedActivity),
        )?;

        start_idle_session(&sim_profs, &sim_stock, action_id, region, now)?;

        let previous_report = settle_character_idle(
            character,
            account,
            now,
            IdleSettleMode::Stop(IdleStopReason::SwitchedActivity),
        )?;
        let stock = character.inventory_stock_map();
        let new_session =
            start_idle_session(&character.professions, &stock, action_id, region, now)?;
        character.active_idle = Some(new_session.clone());
        Ok((Some(previous_report), new_session))
    } else {
        let stock = character.inventory_stock_map();
        let new_session =
            start_idle_session(&character.professions, &stock, action_id, region, now)?;
        character.active_idle = Some(new_session.clone());
        Ok((None, new_session))
    }
}

#[cfg(test)]
mod tests {
    use chrono::Duration;
    use etheris_core::{ProfessionKind, ALL_PROFESSION_ACTIONS};
    use etheris_discord::twilight_model::id::Id;

    use super::*;

    #[test]
    fn test_all_core_profession_items_exist_in_etheris_data() {
        for action in ALL_PROFESSION_ACTIONS {
            assert!(
                items::get_item(action.output_item_id).is_some(),
                "Missing output item '{}' for action '{}'",
                action.output_item_id,
                action.id
            );
            for input in action.inputs {
                assert!(
                    items::get_item(input.item_id).is_some(),
                    "Missing input item '{}' for action '{}'",
                    input.item_id,
                    action.id
                );
            }
            if let Some(sec) = action.secondary_drop {
                assert!(
                    items::get_item(sec.item_id).is_some(),
                    "Missing secondary item '{}' for action '{}'",
                    sec.item_id,
                    action.id
                );
            }
        }

        assert_eq!(WorldRegion::LIST.len(), RegionId::ALL.len());
        for &region in WorldRegion::LIST.iter() {
            let core_region = world_region_to_core(region);
            assert_eq!(core_region_to_world(core_region), region);
            assert_eq!(region_kind_to_core(region.kind()), core_region.biome());
        }
    }

    #[test]
    fn test_settle_character_idle_updates_inventory_and_account_mastery() {
        let mut character = CharacterModel::new(
            Id::new(10),
            "Minerador".into(),
            vec![],
            vec![],
            Default::default(),
        );
        let mut account = AccountState::new("10".into());
        let t0 = Utc::now();

        let (prev, _) =
            start_character_idle(&mut character, &mut account, "mine_copper", t0).unwrap();
        assert!(prev.is_none());

        let report = settle_character_idle(
            &mut character,
            &mut account,
            t0 + Duration::minutes(10),
            IdleSettleMode::Continue,
        )
        .unwrap();

        assert!(report.cycles_completed > 0);
        assert!(character.professions.xp(ProfessionKind::Mining) > 0);
        assert!(etheris_core::pool_xp(&account, ProfessionKind::Mining) > 0);
        assert!(character.has_item(&items::ore::COPPER_ORE, 1));

        // Now switch to smithing copper bars using the gathered copper ore
        let (prev_mining, smith_session) = start_character_idle(
            &mut character,
            &mut account,
            "smith_copper_bar",
            t0 + Duration::minutes(10),
        )
        .unwrap();
        assert!(prev_mining.is_some());
        assert_eq!(smith_session.action_id, "smith_copper_bar");

        // Travel to Tenypt (Desert) -> Mining/Herbalism gather that's Plains-only would stop; smithing has allowed_biomes: &[] so it stays active
        // Switch back to herb_wheat in Greenagis and then travel to Tenypt
        character.travel_to(WorldRegion::Greenagis);
        start_character_idle(
            &mut character,
            &mut account,
            "herb_wheat",
            t0 + Duration::minutes(11),
        )
        .unwrap();

        let travel_report = settle_character_idle(
            &mut character,
            &mut account,
            t0 + Duration::minutes(20),
            IdleSettleMode::RegionChanged {
                new_region: RegionId::Tenypt,
            },
        )
        .unwrap();
        assert_eq!(
            travel_report.stop_reason,
            Some(IdleStopReason::BiomeIncompatible {
                from: RegionId::Greenagis,
                to: RegionId::Tenypt
            })
        );
        assert!(character.active_idle.is_none());
    }

    #[test]
    fn test_start_character_idle_failed_switch_preserves_active_session() {
        let mut character = CharacterModel::new(
            Id::new(11),
            "Ativo".into(),
            vec![],
            vec![],
            Default::default(),
        );
        let mut account = AccountState::new("11".into());
        let t0 = Utc::now();

        let (_, original) =
            start_character_idle(&mut character, &mut account, "mine_copper", t0).unwrap();

        // Try switching to an action blocked by level in Greenagis
        let err = start_character_idle(
            &mut character,
            &mut account,
            "cook_ether_feast",
            t0 + Duration::minutes(5),
        )
        .unwrap_err();
        assert!(matches!(err, IdleError::LevelTooLow { .. }));

        // Original session must be completely untouched, no XP or items added prematurely
        assert_eq!(character.active_idle, Some(original));
        assert_eq!(character.professions.xp(ProfessionKind::Mining), 0);
        assert!(character.inventory.is_empty());
    }
}
