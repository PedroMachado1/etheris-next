use std::{collections::HashSet, convert::Infallible, time::Duration};

use axum::{
    extract::State,
    response::sse::{Event, KeepAlive, Sse},
    Json,
};
use chrono::{DateTime, Utc};
use etheris_core::{
    detect_party_combo, first_person_corridor_slices, get_companion, get_equipment, AccountState,
    ActiveBattleSession, ActiveGridSession, BattleFighterSnapshot, BattleSessionKind,
    BattleSessionStatus, CardinalDirection, CombatLogKind, CombatStyle, EquippedItem, EventLogKind,
    GearStats, GridPoi, GridSessionMode, GridTileKind, PartyMemberOrigin, PartyMemberState,
    PartyMemberStatus, PartyRow, MAX_PARTY_SIZE,
};
use etheris_data::items::{self, ui_category, ItemTag};
use etheris_database::{
    character_model::{skill_kind_to_key, CharacterModel},
    equipment_service::compare_item_with_loadout,
    idle_service::{core_region_to_world, world_region_to_core},
    session_service::apply_ensure_grid_session,
};
use etheris_util::math;
use serde::Serialize;
use tokio_stream::wrappers::ReceiverStream;

use crate::{
    auth::AuthUser,
    error::{map_db_error, ApiError},
    routes::{
        combo_description, describe_item,
        equipment::{build_equipment_slots_dto, EquipmentSlotDto},
        load_cockpit_for_user,
        overview::{
            build_account_overview_dto, build_character_overview_dto, AccountOverviewDto,
            CharacterOverviewDto, StatAttributeDto,
        },
        skill_metadata, ui_category_key,
    },
    state::AppState,
};

#[derive(Serialize)]
pub struct CockpitInventoryItemDto {
    pub item_id: String,
    pub query_key: String,
    pub display_name: String,
    pub category: &'static str,
    pub quantity: usize,
    pub stackable: bool,
    pub slot_key: Option<String>,
    pub slot_name: Option<String>,
    pub tier: u8,
    pub refine_level: u8,
    pub enchantment: Option<String>,
    pub is_equipable: bool,
    pub usable_out_of_battle: bool,
    pub usable_in_battle: bool,
    pub is_lore: bool,
    pub heal_amount: i32,
    pub ether_amount: i32,
    pub sell_price: i64,
    pub battle_allocated_qty: usize,
    pub description: String,
    pub delta_lines: Vec<String>,
    pub stats: Option<GearStats>,
}

#[derive(Serialize)]
pub struct BattleAllocatedItemDto {
    pub item_id: String,
    pub display_name: String,
    pub quantity: usize,
    pub heal_amount: i32,
    pub ether_amount: i32,
}

#[derive(Serialize)]
pub struct PartyMemberDto {
    pub slot: u8,
    pub id: String,
    pub name: String,
    pub title: Option<String>,
    pub origin: &'static str,
    pub origin_ref_id: Option<String>,
    pub generation: Option<u32>,
    pub row: PartyRow,
    pub status: PartyMemberStatus,
    pub style: CombatStyle,
    pub level: u32,
    pub resistance: StatAttributeDto,
    pub vitality: StatAttributeDto,
    pub ether: StatAttributeDto,
    pub attack_power: i32,
    pub defense: i32,
    pub skills: Vec<String>,
    pub skill_labels: Vec<String>,
    pub portrait_url: String,
    pub portrait_key: Option<String>,
    pub equipped_weapon_id: Option<String>,
    pub last_damage_taken: Option<i32>,
}

#[derive(Serialize)]
pub struct PartyStateDto {
    pub max_size: usize,
    pub hero_slot: u8,
    pub frontline_stands: bool,
    pub active_combo_hint: Option<String>,
    pub members: Vec<PartyMemberDto>,
}

#[derive(Serialize)]
pub struct GridTileViewDto {
    pub x: u8,
    pub y: u8,
    pub kind: GridTileKind,
    pub discovered: bool,
    pub poi_label: Option<String>,
    pub poi_consumed: bool,
}

#[derive(Serialize)]
pub struct DialogueChoiceDto {
    pub id: String,
    pub label: String,
    pub faction_hint: Option<String>,
    pub starts_battle: bool,
    pub heals_party: bool,
}

#[derive(Serialize)]
pub struct ActiveDialogueDto {
    pub poi_id: String,
    pub npc_id: String,
    pub npc_name: String,
    pub faction: Option<&'static str>,
    pub faction_name: Option<String>,
    pub node_id: String,
    pub text: String,
    pub choices: Vec<DialogueChoiceDto>,
}

#[derive(Serialize)]
pub struct GridPoiSummaryDto {
    pub id: String,
    pub kind: GridTileKind,
    pub label: String,
    pub consumed: bool,
    pub dungeon_id: Option<String>,
    pub action_label: Option<String>,
}

#[derive(Serialize)]
pub struct GridSessionDto {
    pub blueprint_id: String,
    pub title: String,
    pub mode: &'static str,
    pub mode_key: String,
    pub scene_asset_key: String,
    pub width: u8,
    pub height: u8,
    pub player_x: u8,
    pub player_y: u8,
    pub facing: CardinalDirection,
    pub steps_taken: u32,
    pub tiles: Vec<GridTileViewDto>,
    pub corridor_slices: Vec<etheris_core::FirstPersonSlice>,
    pub active_dialogue: Option<ActiveDialogueDto>,
    pub nearby_poi: Option<GridPoiSummaryDto>,
}

#[derive(Serialize)]
pub struct CombatLogLineDto {
    pub turn: u32,
    pub kind: CombatLogKind,
    pub text: String,
}

#[derive(Serialize)]
pub struct StatusEffectDto {
    pub kind: String,
    pub display_name: String,
    pub potency: i32,
    pub remaining_turns: u8,
}

#[derive(Serialize)]
pub struct BattleFighterDto {
    pub id: String,
    pub name: String,
    pub is_ally: bool,
    pub slot: u8,
    pub origin: Option<&'static str>,
    pub row: PartyRow,
    pub style: CombatStyle,
    pub resistance: StatAttributeDto,
    pub vitality: StatAttributeDto,
    pub ether: StatAttributeDto,
    pub barrier: StatAttributeDto,
    pub overload: i32,
    pub balance: i32,
    pub composure: String,
    pub attack_power: i32,
    pub defense: i32,
    pub skills: Vec<String>,
    pub skill_labels: Vec<String>,
    pub blessings: Vec<String>,
    pub statuses: Vec<StatusEffectDto>,
    pub guarding: bool,
    pub intent_hint: Option<String>,
    pub sprite_key: String,
    pub sprite_url: String,
    pub status: PartyMemberStatus,
}

#[derive(Serialize)]
pub struct PartyComboDto {
    pub key: String,
    pub display_name: String,
    pub description: String,
}

#[derive(Serialize)]
pub struct BattleRewardSummaryDto {
    pub orbs: i64,
    pub xp: u32,
    pub items: Vec<(String, usize)>,
    pub boss_defeated: Option<String>,
    pub enemy_ids_defeated: Vec<String>,
}

#[derive(Serialize)]
pub struct DungeonWaveProgressDto {
    pub current: usize,
    pub total: usize,
}

#[derive(Serialize)]
pub struct BattleSessionDto {
    pub session_id: String,
    pub kind: String,
    pub kind_label: String,
    pub dungeon_wave: Option<DungeonWaveProgressDto>,
    pub turn: u32,
    pub status: BattleSessionStatus,
    pub has_consequences: bool,
    pub anomalies: Vec<String>,
    pub allies: Vec<BattleFighterDto>,
    pub enemies: Vec<BattleFighterDto>,
    pub log: Vec<CombatLogLineDto>,
    pub last_combo: Option<PartyComboDto>,
    pub reward_summary: Option<BattleRewardSummaryDto>,
    pub risk_life_used: bool,
}

#[derive(Serialize)]
pub struct NarrativeLogEntryDto {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub kind: &'static str,
    pub text: String,
}

#[derive(Serialize)]
pub struct CombatStylesLevelDto {
    pub melee_level: u32,
    pub ranged_level: u32,
    pub ether_level: u32,
}

#[derive(Serialize)]
pub struct CockpitCharacterDto {
    #[serde(flatten)]
    pub overview: CharacterOverviewDto,
    pub provisions: u32,
    pub active_style: CombatStyle,
    pub combat_styles: CombatStylesLevelDto,
    pub active_blessings: Vec<String>,
    pub equipped_skills: Vec<String>,
    pub learned_skills: Vec<String>,
    pub personalities: Vec<String>,
    pub mental_level: String,
    pub potential: f64,
    pub karma: i32,
    pub strength_xp: u32,
    pub health_xp: u32,
    pub intelligence_xp: u32,
    pub knowledge_xp: u32,
    pub is_city: bool,
    pub scene_asset_key: String,
    pub equipped_slots: Vec<EquipmentSlotDto>,
}

#[derive(Serialize)]
pub struct ActiveSlayerContractDto {
    pub enemy_id: String,
    pub enemy_name: String,
    pub tier: String,
    pub region: String,
    pub region_name: String,
    pub required_kills: u32,
    pub progress: u32,
    pub coin_reward: u64,
    pub xp_reward: u64,
    pub hazard: Option<String>,
}

#[derive(Serialize)]
pub struct SlayerSummaryDto {
    pub level: u32,
    pub coins: u64,
    pub active_contract: Option<ActiveSlayerContractDto>,
}

#[derive(Serialize)]
pub struct CockpitResponse {
    pub server_time: DateTime<Utc>,
    pub account: AccountOverviewDto,
    pub character: Option<CockpitCharacterDto>,
    pub inventory: Vec<CockpitInventoryItemDto>,
    pub battle_inventory: Vec<BattleAllocatedItemDto>,
    pub party: Option<PartyStateDto>,
    pub grid: Option<GridSessionDto>,
    pub battle: Option<BattleSessionDto>,
    pub narrative_log: Vec<NarrativeLogEntryDto>,
    pub slayer_summary: Option<SlayerSummaryDto>,
    pub active_quests_count: usize,
    pub can_claim_daily: bool,
    pub daily_cooldown_remaining_secs: i64,
}

fn origin_key(origin: &PartyMemberOrigin) -> &'static str {
    match origin {
        PartyMemberOrigin::Hero => "hero",
        PartyMemberOrigin::Companion { .. } => "companion",
        PartyMemberOrigin::LineageEcho { .. } => "lineage_echo",
    }
}

fn origin_ref_id(origin: &PartyMemberOrigin) -> Option<String> {
    match origin {
        PartyMemberOrigin::Hero => None,
        PartyMemberOrigin::Companion { companion_id } => Some(companion_id.clone()),
        PartyMemberOrigin::LineageEcho {
            fallen_character_id,
            ..
        } => Some(fallen_character_id.clone()),
    }
}

fn member_portrait_url(
    origin: &PartyMemberOrigin,
    portrait_key: Option<&str>,
    character_version: u64,
) -> String {
    match origin {
        PartyMemberOrigin::Hero | PartyMemberOrigin::LineageEcho { .. } => {
            format!("/api/me/avatar.png?v={character_version}")
        }
        PartyMemberOrigin::Companion { companion_id } => {
            let key = portrait_key.unwrap_or(companion_id);
            format!("/assets/portraits/{key}.png")
        }
    }
}

fn build_cockpit_inventory(ch: &CharacterModel) -> Vec<CockpitInventoryItemDto> {
    let mut out = Vec::new();
    let mut seen_keys = HashSet::new();

    let mut alloc_qty_map = std::collections::BTreeMap::<String, usize>::new();
    for bi in &ch.battle_inventory {
        *alloc_qty_map.entry(bi.identifier.clone()).or_insert(0) += bi.quantity;
    }

    let max_res_vit = ch.stats.vitality.max + ch.stats.resistance.max;
    let max_ether = ch.stats.ether.max;

    for relic in &ch.relic_bag {
        let query_key = relic.id.clone();
        seen_keys.insert(query_key.clone());
        let delta_lines = compare_item_with_loadout(ch, &relic.id)
            .map(|r| r.delta.format_lines())
            .unwrap_or_default();
        out.push(CockpitInventoryItemDto {
            item_id: relic.item_identifier.clone(),
            query_key,
            display_name: relic.display_name.clone(),
            category: "apparel",
            quantity: 1,
            stackable: false,
            slot_key: Some(relic.slot.key().to_string()),
            slot_name: Some(relic.slot.display_name().to_string()),
            tier: 5,
            refine_level: 0,
            enchantment: None,
            is_equipable: true,
            usable_out_of_battle: false,
            usable_in_battle: false,
            is_lore: false,
            heal_amount: 0,
            ether_amount: 0,
            sell_price: 0,
            battle_allocated_qty: 0,
            description: relic.passive_description.clone(),
            delta_lines,
            stats: Some(relic.stats),
        });
    }

    for gear in &ch.upgraded_gear {
        let Some(def) = gear.definition() else {
            continue;
        };
        let query_key = if seen_keys.contains(&gear.item_id) {
            gear.display_label()
        } else {
            gear.item_id.clone()
        };
        seen_keys.insert(query_key.clone());
        let category = items::get_item(&gear.item_id)
            .map(|i| ui_category_key(ui_category(&i)))
            .unwrap_or("armor");
        let delta_lines = compare_item_with_loadout(ch, &gear.item_id)
            .map(|r| r.delta.format_lines())
            .unwrap_or_default();
        out.push(CockpitInventoryItemDto {
            item_id: gear.item_id.clone(),
            query_key,
            display_name: gear.display_label(),
            category,
            quantity: 1,
            stackable: false,
            slot_key: Some(def.slot.key().to_string()),
            slot_name: Some(def.slot.display_name().to_string()),
            tier: def.tier,
            refine_level: gear.refine_level,
            enchantment: gear.enchantment.map(|e| e.display_name().to_string()),
            is_equipable: true,
            usable_out_of_battle: false,
            usable_in_battle: false,
            is_lore: false,
            heal_amount: 0,
            ether_amount: 0,
            sell_price: 0,
            battle_allocated_qty: 0,
            description: format!("Equipamento aprimorado ({}).", def.slot.display_name()),
            delta_lines,
            stats: Some(gear.effective_stats()),
        });
    }

    for (idx, inv) in ch.inventory.iter().enumerate() {
        if inv.quantity == 0 {
            continue;
        }
        let Some(item) = items::get_item(&inv.identifier) else {
            continue;
        };
        let eq_def = get_equipment(item.identifier);
        let is_equipable = eq_def.is_some();
        let query_key = if seen_keys.contains(item.identifier) {
            format!("{}__{idx}", item.identifier)
        } else {
            item.identifier.to_string()
        };
        seen_keys.insert(query_key.clone());

        let delta_lines = if is_equipable {
            compare_item_with_loadout(ch, item.identifier)
                .map(|r| r.delta.format_lines())
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        let (heal_amount, ether_amount) = match item.consumption_properties {
            Some(props) => (
                if props.health_regenation > 0 {
                    math::calculate_health_regeneration(props, 1, max_res_vit)
                } else {
                    0
                },
                if props.ether_regeneration > 0 {
                    math::calculate_ether_regeneration(props, 1, max_ether)
                } else {
                    0
                },
            ),
            None => (0, 0),
        };

        let is_lore = !item.pages.is_empty() || !inv.values.recipes().is_empty();
        let usable_out_of_battle = item.consumption_properties.is_some()
            || matches!(
                item.identifier,
                "intelligence_crystal" | "invigorating_crystal"
            );
        let usable_in_battle = item.useable_in_battle() || item.tags.contains(&ItemTag::Crystal);

        let display_name = inv
            .values
            .alternative_names()
            .first()
            .cloned()
            .unwrap_or_else(|| item.display_name.to_string());

        out.push(CockpitInventoryItemDto {
            item_id: item.identifier.to_string(),
            query_key,
            display_name,
            category: ui_category_key(ui_category(&item)),
            quantity: inv.quantity,
            stackable: item.stackable,
            slot_key: eq_def.map(|d| d.slot.key().to_string()),
            slot_name: eq_def.map(|d| d.slot.display_name().to_string()),
            tier: eq_def.map(|d| d.tier).unwrap_or(0),
            refine_level: 0,
            enchantment: None,
            is_equipable,
            usable_out_of_battle,
            usable_in_battle,
            is_lore,
            heal_amount,
            ether_amount,
            sell_price: if item.purchase_properties.is_sellable {
                item.purchase_properties.base_sell_price
            } else {
                0
            },
            battle_allocated_qty: alloc_qty_map.get(item.identifier).copied().unwrap_or(0),
            description: describe_item(&item),
            delta_lines,
            stats: eq_def.map(|d| d.base_stats),
        });
    }

    out
}

fn build_battle_inventory(ch: &CharacterModel) -> Vec<BattleAllocatedItemDto> {
    let max_res_vit = ch.stats.vitality.max + ch.stats.resistance.max;
    let max_ether = ch.stats.ether.max;

    ch.battle_inventory
        .iter()
        .filter(|bi| bi.quantity > 0)
        .filter_map(|bi| {
            let item = items::get_item(&bi.identifier)?;
            let (heal_amount, ether_amount) = match item.consumption_properties {
                Some(props) => (
                    if props.health_regenation > 0 {
                        math::calculate_health_regeneration(props, 1, max_res_vit)
                    } else {
                        0
                    },
                    if props.ether_regeneration > 0 {
                        math::calculate_ether_regeneration(props, 1, max_ether)
                    } else {
                        0
                    },
                ),
                None => (0, 0),
            };
            Some(BattleAllocatedItemDto {
                item_id: item.identifier.to_string(),
                display_name: item.display_name.to_string(),
                quantity: bi.quantity,
                heal_amount,
                ether_amount,
            })
        })
        .collect()
}

pub fn build_party_state_dto(ch: &CharacterModel) -> PartyStateDto {
    let mut members: Vec<PartyMemberState> = if ch.party.members.is_empty() {
        vec![ch.to_hero_party_member()]
    } else {
        ch.party.members.clone()
    };
    if !members
        .iter()
        .any(|m| matches!(m.origin, PartyMemberOrigin::Hero))
    {
        members.insert(0, ch.to_hero_party_member());
    }
    members.sort_by_key(|m| m.slot);

    let frontline_stands = etheris_core::has_living_frontline(&members);
    let active_combo_hint = detect_party_combo(&members, false, 1.0, false).map(|c| {
        format!(
            "{} {} — {}",
            c.kind.emoji(),
            c.kind.display_name(),
            c.description
        )
    });

    let hero_weapon_id = ch.equipment.main_hand.as_ref().map(|eq| match eq {
        EquippedItem::Standard(g) => g.item_id.clone(),
        EquippedItem::Relic(r) => r.item_identifier.clone(),
    });

    let member_dtos = members
        .into_iter()
        .map(|m| {
            let title = match &m.origin {
                PartyMemberOrigin::Hero => Some("Herói".to_string()),
                PartyMemberOrigin::Companion { companion_id } => {
                    get_companion(companion_id).map(|c| c.title.to_string())
                }
                PartyMemberOrigin::LineageEcho { generation, .. } => {
                    Some(format!("Eco Gen #{generation}"))
                }
            };
            let generation = match &m.origin {
                PartyMemberOrigin::Hero => Some(ch.generation),
                PartyMemberOrigin::LineageEcho { generation, .. } => Some(*generation),
                PartyMemberOrigin::Companion { .. } => None,
            };
            let skill_labels = m
                .skills
                .iter()
                .map(|sk| skill_metadata(sk).display_name)
                .collect();
            let portrait_url =
                member_portrait_url(&m.origin, m.portrait_key.as_deref(), ch.version);

            PartyMemberDto {
                slot: m.slot,
                id: m.id,
                name: m.name,
                title,
                origin: origin_key(&m.origin),
                origin_ref_id: origin_ref_id(&m.origin),
                generation,
                row: m.row,
                status: m.status,
                style: m.style,
                level: m.level,
                resistance: m.resistance.into(),
                vitality: m.vitality.into(),
                ether: m.ether.into(),
                attack_power: m.attack_power,
                defense: m.defense,
                skills: m.skills,
                skill_labels,
                portrait_url,
                portrait_key: m.portrait_key,
                equipped_weapon_id: if matches!(m.origin, PartyMemberOrigin::Hero) {
                    hero_weapon_id.clone()
                } else {
                    None
                },
                last_damage_taken: None,
            }
        })
        .collect();

    PartyStateDto {
        max_size: MAX_PARTY_SIZE,
        hero_slot: ch.party.hero_slot,
        frontline_stands,
        active_combo_hint,
        members: member_dtos,
    }
}

fn poi_action_label(poi: &GridPoi) -> &'static str {
    match poi.kind {
        GridTileKind::Chest => "Abrir Baú",
        GridTileKind::Campfire => "Descansar na Fogueira",
        GridTileKind::Npc => "Conversar",
        GridTileKind::Encounter => "Enfrentar Patrulha",
        GridTileKind::BossLair => "Desafiar Boss",
        GridTileKind::DungeonEntrance => "Entrar na Dungeon",
        GridTileKind::Exit => "Sair da Área",
        _ => "Interagir",
    }
}

pub fn build_grid_session_dto(grid: &ActiveGridSession) -> GridSessionDto {
    let (mode, mode_key) = match &grid.mode {
        GridSessionMode::Region(r) => ("region", format!("{:?}", core_region_to_world(*r))),
        GridSessionMode::Dungeon(id) => ("dungeon", id.clone()),
    };

    let mut tiles = Vec::with_capacity((grid.width as usize) * (grid.height as usize));
    for y in 0..grid.height {
        for x in 0..grid.width {
            let discovered = grid.is_discovered(x, y);
            let poi = grid.poi_at(x, y);
            tiles.push(GridTileViewDto {
                x,
                y,
                kind: if discovered {
                    grid.tile_at(x, y)
                } else {
                    GridTileKind::Void
                },
                discovered,
                poi_label: if discovered {
                    poi.map(|p| p.label.clone())
                } else {
                    None
                },
                poi_consumed: poi.is_some_and(|p| grid.is_poi_consumed(&p.id)),
            });
        }
    }

    let corridor_slices = first_person_corridor_slices(grid, 3);
    let active_dialogue = grid.active_dialogue.as_ref().map(|d| ActiveDialogueDto {
        poi_id: d.poi_id.clone(),
        npc_id: d.npc_id.clone(),
        npc_name: d.npc_name.clone(),
        faction: d.faction.map(|f| f.key()),
        faction_name: d.faction.map(|f| f.display_name().to_string()),
        node_id: d.node_id.clone(),
        text: d.text.clone(),
        choices: d
            .choices
            .iter()
            .map(|c| DialogueChoiceDto {
                id: c.id.clone(),
                label: c.label.clone(),
                faction_hint: c
                    .faction_delta
                    .map(|(f, delta)| format!("{:+} {}", delta, f.display_name())),
                starts_battle: c.start_battle_enemy.is_some(),
                heals_party: c.heal_party,
            })
            .collect(),
    });

    let (dx, dy) = grid.facing.delta();
    let front_coords = {
        let nx = grid.player_x as i32 + dx;
        let ny = grid.player_y as i32 + dy;
        (nx >= 0 && ny >= 0).then_some((nx as u8, ny as u8))
    };
    let nearby_poi = grid
        .poi_at(grid.player_x, grid.player_y)
        .or_else(|| front_coords.and_then(|(fx, fy)| grid.poi_at(fx, fy)))
        .map(|poi| GridPoiSummaryDto {
            id: poi.id.clone(),
            kind: poi.kind,
            label: poi.label.clone(),
            consumed: grid.is_poi_consumed(&poi.id),
            dungeon_id: poi.dungeon_id.clone(),
            action_label: Some(format!("{}: {}", poi_action_label(poi), poi.label)),
        });

    GridSessionDto {
        blueprint_id: grid.blueprint_id.clone(),
        title: grid.title.clone(),
        mode,
        mode_key,
        scene_asset_key: grid.scene_asset_key.clone(),
        width: grid.width,
        height: grid.height,
        player_x: grid.player_x,
        player_y: grid.player_y,
        facing: grid.facing,
        steps_taken: grid.steps_taken,
        tiles,
        corridor_slices,
        active_dialogue,
        nearby_poi,
    }
}

fn map_battle_fighter_dto(f: &BattleFighterSnapshot, character_version: u64) -> BattleFighterDto {
    let skill_labels = f
        .skills
        .iter()
        .map(|sk| skill_metadata(sk).display_name)
        .collect();
    let sprite_url = if f.is_ally {
        match &f.origin {
            Some(PartyMemberOrigin::Companion { companion_id }) => {
                format!("/assets/portraits/{companion_id}.png")
            }
            _ => format!("/api/me/avatar.png?v={character_version}"),
        }
    } else if matches!(
        f.sprite_key.as_str(),
        "lyra_vanguard"
            | "kaelen_stalker"
            | "yvesa_arcanist"
            | "drson_breaker"
            | "mirela_herbalist"
            | "tharek_nomad"
            | "seraphina_knight"
            | "nyx_apostate"
    ) {
        format!("/assets/portraits/{}.png", f.sprite_key)
    } else if f.sprite_key == "hero" {
        "/assets/enemies/bandit.png".to_string()
    } else {
        format!("/assets/enemies/{}.png", f.sprite_key)
    };

    BattleFighterDto {
        id: f.id.clone(),
        name: f.name.clone(),
        is_ally: f.is_ally,
        slot: f.slot,
        origin: f.origin.as_ref().map(origin_key),
        row: f.row,
        style: f.style,
        resistance: f.resistance.into(),
        vitality: f.vitality.into(),
        ether: f.ether.into(),
        barrier: f.barrier.into(),
        overload: f.overload,
        balance: f.balance,
        composure: f.composure.display_name().to_string(),
        attack_power: f.attack_power,
        defense: f.defense,
        skills: f.skills.clone(),
        skill_labels,
        blessings: f
            .blessings
            .iter()
            .map(|b| b.display_name().to_string())
            .collect(),
        statuses: f
            .statuses
            .iter()
            .map(|s| StatusEffectDto {
                kind: format!("{:?}", s.kind),
                display_name: s.kind.display_name().to_string(),
                potency: s.potency,
                remaining_turns: s.remaining_turns,
            })
            .collect(),
        guarding: f.guarding,
        intent_hint: f.intent_hint.map(|h| h.to_string()),
        sprite_key: f.sprite_key.clone(),
        sprite_url,
        status: f.status,
    }
}

pub fn build_battle_session_dto(
    b: &ActiveBattleSession,
    character_version: u64,
    swap_sides_for_pvp_p2: bool,
) -> BattleSessionDto {
    let (kind, kind_label, dungeon_wave) = match &b.kind {
        BattleSessionKind::WildEncounter => {
            ("wild".to_string(), "Encontro Selvagem".to_string(), None)
        }
        BattleSessionKind::DungeonWave {
            wave_index,
            total_waves,
            ..
        } => (
            "dungeon_wave".to_string(),
            format!("Onda {}/{}", wave_index + 1, total_waves),
            Some(DungeonWaveProgressDto {
                current: wave_index + 1,
                total: *total_waves,
            }),
        ),
        BattleSessionKind::BossFight { boss_key } => {
            ("boss".to_string(), format!("Boss: {boss_key}"), None)
        }
        BattleSessionKind::PvpDuel { .. } => ("pvp".to_string(), "Duelo PvP".to_string(), None),
    };

    let (raw_allies, raw_enemies) = if swap_sides_for_pvp_p2 {
        (&b.enemies, &b.allies)
    } else {
        (&b.allies, &b.enemies)
    };

    let allies = raw_allies
        .iter()
        .map(|f| map_battle_fighter_dto(f, character_version))
        .collect();
    let enemies = raw_enemies
        .iter()
        .map(|f| map_battle_fighter_dto(f, character_version))
        .collect();

    let log = b
        .log
        .iter()
        .map(|line| CombatLogLineDto {
            turn: line.turn,
            kind: line.kind,
            text: line.text.clone(),
        })
        .collect();

    let last_combo = b.last_combo.map(|c| PartyComboDto {
        key: format!("{c:?}"),
        display_name: c.display_name().to_string(),
        description: combo_description(c).to_string(),
    });

    let reward_summary = if b.status != BattleSessionStatus::Ongoing
        || b.reward_summary.orbs > 0
        || b.reward_summary.xp > 0
        || !b.reward_summary.items.is_empty()
    {
        Some(BattleRewardSummaryDto {
            orbs: b.reward_summary.orbs,
            xp: b.reward_summary.xp,
            items: b.reward_summary.items.clone(),
            boss_defeated: b.reward_summary.boss_defeated.clone(),
            enemy_ids_defeated: b.reward_summary.enemy_ids_defeated.clone(),
        })
    } else {
        None
    };

    BattleSessionDto {
        session_id: b.session_id.clone(),
        kind,
        kind_label,
        dungeon_wave,
        turn: b.turn,
        status: b.status,
        has_consequences: b.has_consequences,
        anomalies: b
            .anomalies
            .iter()
            .map(|a| format!("{} {}", a.emoji(), a.display_name()))
            .collect(),
        allies,
        enemies,
        log,
        last_combo,
        reward_summary,
        risk_life_used: b.risk_life_used,
    }
}

pub fn build_active_contract_dto(
    c: &etheris_core::ActiveSlayerContract,
) -> ActiveSlayerContractDto {
    ActiveSlayerContractDto {
        enemy_id: c.enemy_id.clone(),
        enemy_name: c.enemy_name.clone(),
        tier: c.tier.display_name().to_string(),
        region: format!("{:?}", core_region_to_world(c.region)),
        region_name: c.region.display_name().to_string(),
        required_kills: c.required_kills,
        progress: c.progress,
        coin_reward: c.coin_reward,
        xp_reward: c.xp_reward,
        hazard: c.hazard.map(|h| h.to_string()),
    }
}

fn build_narrative_log(
    account: &AccountState,
    battle: Option<&ActiveBattleSession>,
) -> Vec<NarrativeLogEntryDto> {
    let mut entries = Vec::new();
    for (idx, ev) in account
        .event_log
        .entries()
        .iter()
        .rev()
        .take(20)
        .rev()
        .enumerate()
    {
        let kind = match ev.kind {
            EventLogKind::Combat => "hit",
            EventLogKind::Idle => "idle",
            EventLogKind::Lineage => "xp",
            EventLogKind::Death => "death",
            EventLogKind::Quest => "quest",
            EventLogKind::Relic => "loot",
            EventLogKind::System => "system",
        };
        entries.push(NarrativeLogEntryDto {
            id: format!("acc-{}-{}", ev.timestamp.timestamp_millis(), idx),
            timestamp: ev.timestamp,
            kind,
            text: ev.message.clone(),
        });
    }

    if let Some(b) = battle {
        let now = Utc::now();
        for (idx, line) in b.log.iter().rev().take(20).rev().enumerate() {
            let kind = match line.kind {
                CombatLogKind::Damage => "damage",
                CombatLogKind::Heal => "heal",
                CombatLogKind::Status => "status",
                CombatLogKind::Combo => "combo",
                CombatLogKind::Xp => "xp",
                CombatLogKind::Loot => "loot",
                CombatLogKind::Quest => "quest",
                CombatLogKind::Dialogue => "dialogue",
                CombatLogKind::System => "system",
            };
            entries.push(NarrativeLogEntryDto {
                id: format!("bat-{}-t{}-{}", b.session_id, line.turn, idx),
                timestamp: now,
                kind,
                text: line.text.clone(),
            });
        }
    }

    if entries.len() > 35 {
        let drain = entries.len() - 35;
        entries.drain(0..drain);
    }
    entries
}

pub fn build_cockpit_response(
    account: &AccountState,
    character_opt: Option<&CharacterModel>,
    daily_cooldown_remaining_secs: i64,
) -> CockpitResponse {
    let account_dto = build_account_overview_dto(account);
    let now = Utc::now();

    let Some(ch) = character_opt.filter(|c| c.alive) else {
        return CockpitResponse {
            server_time: now,
            account: account_dto,
            character: None,
            inventory: Vec::new(),
            battle_inventory: Vec::new(),
            party: None,
            grid: None,
            battle: None,
            narrative_log: build_narrative_log(account, None),
            slayer_summary: None,
            active_quests_count: 0,
            can_claim_daily: daily_cooldown_remaining_secs <= 0,
            daily_cooldown_remaining_secs: daily_cooldown_remaining_secs.max(0),
        };
    };

    let core_region = world_region_to_core(ch.region);
    let char_dto = CockpitCharacterDto {
        overview: build_character_overview_dto(ch),
        provisions: ch.provisions,
        active_style: ch.active_combat_style(),
        combat_styles: CombatStylesLevelDto {
            melee_level: ch.combat_styles.level(CombatStyle::Melee),
            ranged_level: ch.combat_styles.level(CombatStyle::Ranged),
            ether_level: ch.combat_styles.level(CombatStyle::Ether),
        },
        active_blessings: ch
            .active_blessings
            .active
            .iter()
            .map(|b| b.key().to_string())
            .collect(),
        equipped_skills: ch
            .skills
            .iter()
            .map(skill_kind_to_key)
            .map(str::to_string)
            .collect(),
        learned_skills: ch
            .learned_skills
            .iter()
            .map(skill_kind_to_key)
            .map(str::to_string)
            .collect(),
        personalities: ch.personalities.iter().map(|p| p.to_string()).collect(),
        mental_level: ch.mental_level.to_string(),
        potential: ch.potential,
        karma: ch.karma,
        strength_xp: ch.strength_xp,
        health_xp: ch.health_xp,
        intelligence_xp: ch.intelligence_xp,
        knowledge_xp: ch.knowledge_xp,
        is_city: ch.region.city().is_some(),
        scene_asset_key: core_region.scene_asset_key().to_string(),
        equipped_slots: build_equipment_slots_dto(ch),
    };

    let grid_owned;
    let grid_ref = if let Some(existing) = ch.active_grid.as_ref() {
        existing
    } else {
        let mut clone = ch.clone();
        let (ensured, _) = apply_ensure_grid_session(&mut clone);
        grid_owned = ensured;
        &grid_owned
    };

    let active_battle = ch.active_battle.as_ref();

    CockpitResponse {
        server_time: now,
        account: account_dto,
        character: Some(char_dto),
        inventory: build_cockpit_inventory(ch),
        battle_inventory: build_battle_inventory(ch),
        party: Some(build_party_state_dto(ch)),
        grid: Some(build_grid_session_dto(grid_ref)),
        battle: active_battle.map(|b| build_battle_session_dto(b, ch.version, false)),
        narrative_log: build_narrative_log(account, active_battle),
        slayer_summary: Some(SlayerSummaryDto {
            level: ch.slayer.level(),
            coins: ch.slayer.coins,
            active_contract: ch
                .slayer
                .active_contract
                .as_ref()
                .map(build_active_contract_dto),
        }),
        active_quests_count: ch.quests.active_entries().len(),
        can_claim_daily: daily_cooldown_remaining_secs <= 0,
        daily_cooldown_remaining_secs: daily_cooldown_remaining_secs.max(0),
    }
}

pub async fn get_cockpit(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<CockpitResponse>, ApiError> {
    let cockpit = load_cockpit_for_user(&state.db, &user.user_id).await?;
    Ok(Json(cockpit))
}

#[derive(Serialize)]
pub struct StateVersionResponse {
    pub version: u64,
    pub account_version: u64,
    pub character_id: Option<String>,
    pub timestamp: DateTime<Utc>,
}

pub async fn get_state_version(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<StateVersionResponse>, ApiError> {
    let account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;
    let character = state
        .db
        .characters()
        .get_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;

    Ok(Json(StateVersionResponse {
        version: character.as_ref().map(|c| c.version).unwrap_or(0),
        account_version: account.version,
        character_id: character.as_ref().map(|c| c.id.to_hex()),
        timestamp: Utc::now(),
    }))
}

#[derive(Serialize)]
pub struct StateStreamEventPayload {
    pub version: u64,
    pub character_id: Option<String>,
    pub reason: &'static str,
    pub timestamp: DateTime<Utc>,
}

pub async fn get_state_stream(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Sse<ReceiverStream<Result<Event, Infallible>>> {
    let (tx, rx) = tokio::sync::mpsc::channel::<Result<Event, Infallible>>(16);
    let db = state.db.clone();
    let user_id = user.user_id;

    tokio::spawn(async move {
        let mut last_snapshot: Option<(Option<String>, u64, u64)> = None;
        let mut ticker = tokio::time::interval(Duration::from_millis(1600));

        loop {
            ticker.tick().await;

            let acc_res = db.accounts().get_by_user(&user_id).await;
            let char_res = db.characters().get_by_user(&user_id).await;

            let (acc_version, char_id, char_version) = match (acc_res, char_res) {
                (Ok(acc_opt), Ok(ch_opt)) => (
                    acc_opt.map(|a| a.version).unwrap_or(0),
                    ch_opt.as_ref().map(|c| c.id.to_hex()),
                    ch_opt.as_ref().map(|c| c.version).unwrap_or(0),
                ),
                _ => continue,
            };

            let current = (char_id.clone(), char_version, acc_version);
            if last_snapshot.as_ref() != Some(&current) {
                let reason = if last_snapshot.is_none() {
                    "initial"
                } else {
                    "state_changed"
                };
                last_snapshot = Some(current);
                let payload = StateStreamEventPayload {
                    version: char_version,
                    character_id: char_id,
                    reason,
                    timestamp: Utc::now(),
                };
                if let Ok(event) = Event::default().event("state_update").json_data(&payload) {
                    if tx.send(Ok(event)).await.is_err() {
                        break;
                    }
                }
            } else if tx.is_closed() {
                break;
            }
        }
    });

    Sse::new(ReceiverStream::new(rx)).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keepalive"),
    )
}
