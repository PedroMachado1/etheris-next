use std::{collections::VecDeque, fmt::Display};

use etheris_common::clear_string;
use serde::{Deserialize, Serialize};

use crate::{
    dungeons::get_dungeon,
    factions::{region_faction, FactionId},
    world::RegionId,
};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum CardinalDirection {
    #[default]
    North,
    East,
    South,
    West,
}

impl CardinalDirection {
    pub const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    pub const fn turn_left(self) -> Self {
        match self {
            Self::North => Self::West,
            Self::West => Self::South,
            Self::South => Self::East,
            Self::East => Self::North,
        }
    }

    pub const fn turn_right(self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
        }
    }

    pub const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
            Self::East => Self::West,
            Self::West => Self::East,
        }
    }

    pub const fn delta(self) -> (i32, i32) {
        match self {
            Self::North => (0, -1),
            Self::East => (1, 0),
            Self::South => (0, 1),
            Self::West => (-1, 0),
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::North => "Norte",
            Self::East => "Leste",
            Self::South => "Sul",
            Self::West => "Oeste",
        }
    }

    pub const fn arrow(self) -> char {
        match self {
            Self::North => '^',
            Self::East => '>',
            Self::South => 'v',
            Self::West => '<',
        }
    }
}

impl Display for CardinalDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GridMoveCommand {
    Forward,
    Backward,
    StrafeLeft,
    StrafeRight,
    TurnLeft,
    TurnRight,
}

impl GridMoveCommand {
    pub fn from_str_flexible(input: &str) -> Option<Self> {
        let norm = clear_string(input.trim()).replace(['-', '_'], " ");
        match norm.as_str() {
            "w" | "up" | "forward" | "avancar" | "frente" => Some(Self::Forward),
            "s" | "down" | "backward" | "back" | "recuar" | "tras" => Some(Self::Backward),
            "a" | "strafe left" | "strafeleft" | "deslizar esquerda" => Some(Self::StrafeLeft),
            "d" | "strafe right" | "straferight" | "deslizar direita" => Some(Self::StrafeRight),
            "q" | "left" | "turn left" | "turnleft" | "girar esquerda" | "esquerda" => {
                Some(Self::TurnLeft)
            }
            "e" | "right" | "turn right" | "turnright" | "girar direita" | "direita" => {
                Some(Self::TurnRight)
            }
            _ => None,
        }
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum GridTileKind {
    #[default]
    Void,
    Floor,
    Door,
    Chest,
    Campfire,
    Trap,
    Npc,
    Encounter,
    DungeonEntrance,
    BossLair,
    Exit,
}

impl GridTileKind {
    pub const fn is_walkable(self) -> bool {
        !matches!(self, Self::Void)
    }

    pub const fn symbol(self) -> char {
        match self {
            Self::Void => '#',
            Self::Floor => '.',
            Self::Door => '+',
            Self::Chest => 'C',
            Self::Campfire => 'F',
            Self::Trap => 'T',
            Self::Npc => 'N',
            Self::Encounter => 'E',
            Self::DungeonEntrance => 'D',
            Self::BossLair => 'B',
            Self::Exit => 'X',
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Void => "Parede",
            Self::Floor => "Corredor",
            Self::Door => "Porta",
            Self::Chest => "Baú",
            Self::Campfire => "Fogueira",
            Self::Trap => "Armadilha",
            Self::Npc => "Personagem",
            Self::Encounter => "Encontro",
            Self::DungeonEntrance => "Entrada de Dungeon",
            Self::BossLair => "Covil do Boss",
            Self::Exit => "Saída",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogueChoice {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub next_node_id: Option<String>,
    #[serde(default)]
    pub faction_delta: Option<(FactionId, i32)>,
    #[serde(default)]
    pub quest_flag: Option<(String, String)>,
    #[serde(default)]
    pub start_battle_enemy: Option<String>,
    #[serde(default)]
    pub heal_party: bool,
    #[serde(default)]
    pub grant_orbs: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogueNode {
    pub node_id: String,
    pub text: String,
    pub choices: Vec<DialogueChoice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveDialogueState {
    pub poi_id: String,
    pub npc_id: String,
    pub npc_name: String,
    #[serde(default)]
    pub faction: Option<FactionId>,
    pub node_id: String,
    pub text: String,
    pub choices: Vec<DialogueChoice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogueChoiceOutcome {
    pub choice_id: String,
    pub closed: bool,
    pub next_dialogue: Option<ActiveDialogueState>,
    pub faction_delta: Option<(FactionId, i32)>,
    pub quest_flag: Option<(String, String)>,
    pub start_battle_enemy: Option<String>,
    pub heal_party: bool,
    pub grant_orbs: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridPoi {
    pub id: String,
    pub x: u8,
    pub y: u8,
    pub kind: GridTileKind,
    pub label: String,
    #[serde(default)]
    pub faction: Option<FactionId>,
    #[serde(default)]
    pub npc_id: Option<String>,
    #[serde(default)]
    pub enemy_ids: Vec<String>,
    #[serde(default)]
    pub dungeon_id: Option<String>,
    #[serde(default)]
    pub dialogue_nodes: Vec<DialogueNode>,
    #[serde(default)]
    pub loot_orbs: i64,
    #[serde(default)]
    pub loot_items: Vec<(String, usize)>,
    #[serde(default)]
    pub trap_damage: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GridSessionMode {
    Region(RegionId),
    Dungeon(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridMapBlueprint {
    pub id: String,
    pub title: String,
    pub mode: GridSessionMode,
    pub scene_asset_key: String,
    pub width: u8,
    pub height: u8,
    pub start_x: u8,
    pub start_y: u8,
    pub start_dir: CardinalDirection,
    pub tiles: Vec<GridTileKind>,
    pub pois: Vec<GridPoi>,
}

impl GridMapBlueprint {
    pub fn tile_at(&self, x: u8, y: u8) -> GridTileKind {
        if x >= self.width || y >= self.height {
            return GridTileKind::Void;
        }
        self.tiles[(y as usize) * (self.width as usize) + (x as usize)]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveGridSession {
    pub blueprint_id: String,
    pub title: String,
    pub mode: GridSessionMode,
    pub scene_asset_key: String,
    pub width: u8,
    pub height: u8,
    pub player_x: u8,
    pub player_y: u8,
    pub facing: CardinalDirection,
    pub tiles: Vec<GridTileKind>,
    pub pois: Vec<GridPoi>,
    pub discovered_tiles: Vec<bool>,
    pub triggered_poi_ids: Vec<String>,
    #[serde(default)]
    pub active_dialogue: Option<ActiveDialogueState>,
    #[serde(default)]
    pub steps_taken: u32,
}

impl ActiveGridSession {
    pub fn from_blueprint(bp: GridMapBlueprint) -> Self {
        let len = (bp.width as usize) * (bp.height as usize);
        let mut session = Self {
            blueprint_id: bp.id,
            title: bp.title,
            mode: bp.mode,
            scene_asset_key: bp.scene_asset_key,
            width: bp.width,
            height: bp.height,
            player_x: bp.start_x,
            player_y: bp.start_y,
            facing: bp.start_dir,
            tiles: bp.tiles,
            pois: bp.pois,
            discovered_tiles: vec![false; len],
            triggered_poi_ids: Vec::new(),
            active_dialogue: None,
            steps_taken: 0,
        };
        reveal_around(&mut session, 1);
        session
    }

    pub fn tile_at(&self, x: u8, y: u8) -> GridTileKind {
        if x >= self.width || y >= self.height {
            return GridTileKind::Void;
        }
        self.tiles[(y as usize) * (self.width as usize) + (x as usize)]
    }

    pub fn is_discovered(&self, x: u8, y: u8) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        self.discovered_tiles[(y as usize) * (self.width as usize) + (x as usize)]
    }

    pub fn poi_at(&self, x: u8, y: u8) -> Option<&GridPoi> {
        self.pois.iter().find(|p| p.x == x && p.y == y)
    }

    pub fn is_poi_consumed(&self, poi_id: &str) -> bool {
        self.triggered_poi_ids.iter().any(|id| id == poi_id)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GridStepEvent {
    Moved {
        x: u8,
        y: u8,
    },
    Turned {
        facing: CardinalDirection,
    },
    BlockedWall,
    DiscoveredTiles(usize),
    OpenedChest {
        poi_id: String,
        orbs: i64,
        items: Vec<(String, usize)>,
    },
    RestedAtCampfire {
        poi_id: String,
        label: String,
    },
    TriggeredTrap {
        poi_id: String,
        damage: i32,
    },
    TriggeredEncounter {
        poi_id: String,
        label: String,
        enemy_ids: Vec<String>,
    },
    EnteredBossLair {
        poi_id: String,
        label: String,
        enemy_ids: Vec<String>,
    },
    ReachedDungeonEntrance {
        dungeon_id: String,
        label: String,
    },
    ReachedExit,
    StartedDialogue {
        npc_id: String,
        npc_name: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridStepResult {
    pub moved: bool,
    pub turned: bool,
    pub player_x: u8,
    pub player_y: u8,
    pub facing: CardinalDirection,
    pub events: Vec<GridStepEvent>,
}

fn reveal_around(session: &mut ActiveGridSession, radius: i32) -> usize {
    let mut newly = 0usize;
    let px = session.player_x as i32;
    let py = session.player_y as i32;

    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let nx = px + dx;
            let ny = py + dy;
            if nx >= 0 && ny >= 0 && nx < session.width as i32 && ny < session.height as i32 {
                let idx = (ny as usize) * (session.width as usize) + (nx as usize);
                if !session.discovered_tiles[idx] {
                    session.discovered_tiles[idx] = true;
                    newly += 1;
                }
            }
        }
    }

    // Reveal 2 steps ahead in facing direction so corridors show clearly
    let (fdx, fdy) = session.facing.delta();
    for step in 1..=2 {
        let nx = px + fdx * step;
        let ny = py + fdy * step;
        if nx < 0 || ny < 0 || nx >= session.width as i32 || ny >= session.height as i32 {
            break;
        }
        let idx = (ny as usize) * (session.width as usize) + (nx as usize);
        if !session.discovered_tiles[idx] {
            session.discovered_tiles[idx] = true;
            newly += 1;
        }
        if !session.tiles[idx].is_walkable() {
            break;
        }
    }

    newly
}

pub fn step_grid_session(session: &mut ActiveGridSession, cmd: GridMoveCommand) -> GridStepResult {
    let mut events = Vec::new();
    let mut moved = false;
    let mut turned = false;

    let move_delta = match cmd {
        GridMoveCommand::TurnLeft => {
            session.facing = session.facing.turn_left();
            turned = true;
            events.push(GridStepEvent::Turned {
                facing: session.facing,
            });
            None
        }
        GridMoveCommand::TurnRight => {
            session.facing = session.facing.turn_right();
            turned = true;
            events.push(GridStepEvent::Turned {
                facing: session.facing,
            });
            None
        }
        GridMoveCommand::Forward => Some(session.facing.delta()),
        GridMoveCommand::Backward => Some(session.facing.opposite().delta()),
        GridMoveCommand::StrafeLeft => Some(session.facing.turn_left().delta()),
        GridMoveCommand::StrafeRight => Some(session.facing.turn_right().delta()),
    };

    if let Some((dx, dy)) = move_delta {
        let nx = session.player_x as i32 + dx;
        let ny = session.player_y as i32 + dy;
        if nx < 0
            || ny < 0
            || nx >= session.width as i32
            || ny >= session.height as i32
            || !session.tile_at(nx as u8, ny as u8).is_walkable()
        {
            events.push(GridStepEvent::BlockedWall);
        } else {
            session.player_x = nx as u8;
            session.player_y = ny as u8;
            session.steps_taken = session.steps_taken.saturating_add(1);
            session.active_dialogue = None;
            moved = true;
            events.push(GridStepEvent::Moved {
                x: session.player_x,
                y: session.player_y,
            });
        }
    }

    let discovered = reveal_around(session, 1);
    if discovered > 0 {
        events.push(GridStepEvent::DiscoveredTiles(discovered));
    }

    if moved {
        if let Some(poi) = session.poi_at(session.player_x, session.player_y).cloned() {
            let consumed = session.is_poi_consumed(&poi.id);
            match poi.kind {
                GridTileKind::Chest if !consumed => {
                    session.triggered_poi_ids.push(poi.id.clone());
                    events.push(GridStepEvent::OpenedChest {
                        poi_id: poi.id,
                        orbs: poi.loot_orbs,
                        items: poi.loot_items,
                    });
                }
                GridTileKind::Trap if !consumed => {
                    session.triggered_poi_ids.push(poi.id.clone());
                    events.push(GridStepEvent::TriggeredTrap {
                        poi_id: poi.id,
                        damage: poi.trap_damage.max(10),
                    });
                }
                GridTileKind::Encounter if !consumed => {
                    session.triggered_poi_ids.push(poi.id.clone());
                    events.push(GridStepEvent::TriggeredEncounter {
                        poi_id: poi.id,
                        label: poi.label,
                        enemy_ids: poi.enemy_ids,
                    });
                }
                GridTileKind::BossLair if !consumed => {
                    session.triggered_poi_ids.push(poi.id.clone());
                    events.push(GridStepEvent::EnteredBossLair {
                        poi_id: poi.id,
                        label: poi.label,
                        enemy_ids: poi.enemy_ids,
                    });
                }
                GridTileKind::Campfire => {
                    events.push(GridStepEvent::RestedAtCampfire {
                        poi_id: poi.id,
                        label: poi.label,
                    });
                }
                GridTileKind::DungeonEntrance => {
                    if let Some(dungeon_id) = poi.dungeon_id {
                        events.push(GridStepEvent::ReachedDungeonEntrance {
                            dungeon_id,
                            label: poi.label,
                        });
                    }
                }
                GridTileKind::Exit => {
                    events.push(GridStepEvent::ReachedExit);
                }
                GridTileKind::Npc => {
                    if let Some(root) = poi.dialogue_nodes.first() {
                        let npc_id = poi.npc_id.clone().unwrap_or_else(|| poi.id.clone());
                        session.active_dialogue = Some(ActiveDialogueState {
                            poi_id: poi.id.clone(),
                            npc_id: npc_id.clone(),
                            npc_name: poi.label.clone(),
                            faction: poi.faction,
                            node_id: root.node_id.clone(),
                            text: root.text.clone(),
                            choices: root.choices.clone(),
                        });
                        events.push(GridStepEvent::StartedDialogue {
                            npc_id,
                            npc_name: poi.label,
                        });
                    }
                }
                _ => {}
            }
        }
    }

    GridStepResult {
        moved,
        turned,
        player_x: session.player_x,
        player_y: session.player_y,
        facing: session.facing,
        events,
    }
}

pub fn resolve_dialogue_choice(
    session: &mut ActiveGridSession,
    choice_id: &str,
) -> Option<DialogueChoiceOutcome> {
    let active = session.active_dialogue.clone()?;
    let choice = active.choices.iter().find(|c| c.id == choice_id)?.clone();

    let next_dialogue = if let Some(next_id) = &choice.next_node_id {
        let poi = session.pois.iter().find(|p| p.id == active.poi_id)?;
        poi.dialogue_nodes
            .iter()
            .find(|n| n.node_id == *next_id)
            .map(|node| ActiveDialogueState {
                poi_id: active.poi_id.clone(),
                npc_id: active.npc_id.clone(),
                npc_name: active.npc_name.clone(),
                faction: active.faction,
                node_id: node.node_id.clone(),
                text: node.text.clone(),
                choices: node.choices.clone(),
            })
    } else {
        None
    };

    let closed = next_dialogue.is_none();
    session.active_dialogue = next_dialogue.clone();

    Some(DialogueChoiceOutcome {
        choice_id: choice.id,
        closed,
        next_dialogue,
        faction_delta: choice.faction_delta,
        quest_flag: choice.quest_flag,
        start_battle_enemy: choice.start_battle_enemy,
        heal_party: choice.heal_party,
        grant_orbs: choice.grant_orbs,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisibleTileView {
    pub x: u8,
    pub y: u8,
    pub rel_x: i8,
    pub rel_y: i8,
    pub kind: GridTileKind,
    pub discovered: bool,
    #[serde(default)]
    pub poi_label: Option<String>,
    pub poi_consumed: bool,
}

pub fn visible_tiles_around(session: &ActiveGridSession, radius: u8) -> Vec<VisibleTileView> {
    let r = radius as i32;
    let px = session.player_x as i32;
    let py = session.player_y as i32;
    let mut out = Vec::new();

    for dy in -r..=r {
        for dx in -r..=r {
            let nx = px + dx;
            let ny = py + dy;
            if nx < 0 || ny < 0 || nx >= session.width as i32 || ny >= session.height as i32 {
                continue;
            }
            let ux = nx as u8;
            let uy = ny as u8;
            let discovered = session.is_discovered(ux, uy);
            let poi = session.poi_at(ux, uy);
            out.push(VisibleTileView {
                x: ux,
                y: uy,
                rel_x: dx as i8,
                rel_y: dy as i8,
                kind: if discovered {
                    session.tile_at(ux, uy)
                } else {
                    GridTileKind::Void
                },
                discovered,
                poi_label: if discovered {
                    poi.map(|p| p.label.clone())
                } else {
                    None
                },
                poi_consumed: poi.is_some_and(|p| session.is_poi_consumed(&p.id)),
            });
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FirstPersonSlice {
    pub depth: u8,
    pub center_tile: GridTileKind,
    pub left_wall: bool,
    pub right_wall: bool,
    pub poi_label: Option<String>,
    pub poi_consumed: bool,
}

pub fn first_person_corridor_slices(
    session: &ActiveGridSession,
    max_depth: u8,
) -> Vec<FirstPersonSlice> {
    let mut out = Vec::new();
    let (fdx, fdy) = session.facing.delta();
    let (ldx, ldy) = session.facing.turn_left().delta();
    let (rdx, rdy) = session.facing.turn_right().delta();

    for depth in 1..=max_depth {
        let cx = session.player_x as i32 + fdx * (depth as i32);
        let cy = session.player_y as i32 + fdy * (depth as i32);
        if cx < 0 || cy < 0 || cx >= session.width as i32 || cy >= session.height as i32 {
            out.push(FirstPersonSlice {
                depth,
                center_tile: GridTileKind::Void,
                left_wall: true,
                right_wall: true,
                poi_label: None,
                poi_consumed: false,
            });
            break;
        }
        let ux = cx as u8;
        let uy = cy as u8;
        let center_tile = session.tile_at(ux, uy);
        let lx = cx + ldx;
        let ly = cy + ldy;
        let rx = cx + rdx;
        let ry = cy + rdy;
        let left_wall = lx < 0
            || ly < 0
            || lx >= session.width as i32
            || ly >= session.height as i32
            || !session.tile_at(lx as u8, ly as u8).is_walkable();
        let right_wall = rx < 0
            || ry < 0
            || rx >= session.width as i32
            || ry >= session.height as i32
            || !session.tile_at(rx as u8, ry as u8).is_walkable();
        let poi = session.poi_at(ux, uy);
        out.push(FirstPersonSlice {
            depth,
            center_tile,
            left_wall,
            right_wall,
            poi_label: poi.map(|p| p.label.clone()),
            poi_consumed: poi.is_some_and(|p| session.is_poi_consumed(&p.id)),
        });
        if !center_tile.is_walkable() {
            break;
        }
    }
    out
}

pub fn render_ascii_minimap(session: &ActiveGridSession) -> String {
    let mut lines = Vec::with_capacity(session.height as usize);
    for y in 0..session.height {
        let mut row = String::with_capacity(session.width as usize);
        for x in 0..session.width {
            if x == session.player_x && y == session.player_y {
                row.push(session.facing.arrow());
            } else if !session.is_discovered(x, y) {
                row.push('?');
            } else {
                let tile = session.tile_at(x, y);
                if let Some(poi) = session.poi_at(x, y) {
                    if session.is_poi_consumed(&poi.id)
                        && matches!(
                            poi.kind,
                            GridTileKind::Chest
                                | GridTileKind::Trap
                                | GridTileKind::Encounter
                                | GridTileKind::BossLair
                        )
                    {
                        row.push('.');
                    } else {
                        row.push(tile.symbol());
                    }
                } else {
                    row.push(tile.symbol());
                }
            }
        }
        lines.push(row);
    }
    lines.join("\n")
}

fn carve_path(tiles: &mut [GridTileKind], width: u8, from: (u8, u8), to: (u8, u8)) {
    let mut cx = from.0 as i32;
    let mut cy = from.1 as i32;
    let tx = to.0 as i32;
    let ty = to.1 as i32;
    while cx != tx {
        let idx = (cy as usize) * (width as usize) + (cx as usize);
        if tiles[idx] == GridTileKind::Void {
            tiles[idx] = GridTileKind::Floor;
        }
        cx += if tx > cx { 1 } else { -1 };
    }
    while cy != ty {
        let idx = (cy as usize) * (width as usize) + (cx as usize);
        if tiles[idx] == GridTileKind::Void {
            tiles[idx] = GridTileKind::Floor;
        }
        cy += if ty > cy { 1 } else { -1 };
    }
    let idx = (ty as usize) * (width as usize) + (tx as usize);
    if tiles[idx] == GridTileKind::Void {
        tiles[idx] = GridTileKind::Floor;
    }
}

fn carve_rect(tiles: &mut [GridTileKind], width: u8, x0: u8, y0: u8, x1: u8, y1: u8) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            let idx = (y as usize) * (width as usize) + (x as usize);
            if tiles[idx] == GridTileKind::Void {
                tiles[idx] = GridTileKind::Floor;
            }
        }
    }
}

fn place_poi(tiles: &mut [GridTileKind], pois: &mut Vec<GridPoi>, width: u8, poi: GridPoi) {
    let idx = (poi.y as usize) * (width as usize) + (poi.x as usize);
    tiles[idx] = poi.kind;
    pois.push(poi);
}

fn region_npc_dialogue(region: RegionId) -> (String, String, Option<FactionId>, Vec<DialogueNode>) {
    let faction = region_faction(region);
    match region {
        RegionId::Metrolis | RegionId::SwordTown => (
            "order_captain".into(),
            "Capitã Isolde da Ordem".into(),
            Some(FactionId::MetrolisOrder),
            vec![
                DialogueNode {
                    node_id: "root".into(),
                    text: "A Ordem de Metrolis mantém as rotas livres dos Retalhadores. Deseja firmar juramento ou patrulhar os arredores?".into(),
                    choices: vec![
                        DialogueChoice {
                            id: "pledge".into(),
                            label: "Alistar-se na Vigília (+40 Reputação Ordem)".into(),
                            next_node_id: Some("enlisted".into()),
                            faction_delta: Some((FactionId::MetrolisOrder, 40)),
                            quest_flag: Some(("metrolis_order_vigil".into(), "order_enlisted".into())),
                            start_battle_enemy: None,
                            heal_party: false,
                            grant_orbs: 0,
                        },
                        DialogueChoice {
                            id: "supply".into(),
                            label: "Solicitar suprimentos de campo (Cura grupo)".into(),
                            next_node_id: None,
                            faction_delta: Some((FactionId::MetrolisOrder, 10)),
                            quest_flag: None,
                            start_battle_enemy: None,
                            heal_party: true,
                            grant_orbs: 40,
                        },
                    ],
                },
                DialogueNode {
                    node_id: "enlisted".into(),
                    text: "Seu selo da Ordem está gravado. Que sua vanguarda não ceda diante da Fenda!".into(),
                    choices: vec![DialogueChoice {
                        id: "close".into(),
                        label: "Partir em missão".into(),
                        next_node_id: None,
                        faction_delta: None,
                        quest_flag: None,
                        start_battle_enemy: None,
                        heal_party: false,
                        grant_orbs: 0,
                    }],
                },
            ],
        ),
        RegionId::Gloomwood | RegionId::Mudland => (
            "shredder_broker".into(),
            "Corretor dos Retalhadores".into(),
            Some(FactionId::Shredders),
            vec![
                DialogueNode {
                    node_id: "root".into(),
                    text: "Você ousa pisar no território de Garhyan. Pague respeito ao sindicato ou saque sua arma!".into(),
                    choices: vec![
                        DialogueChoice {
                            id: "cooperate".into(),
                            label: "Negociar informações (+45 Reputação Retalhadores)".into(),
                            next_node_id: Some("deal".into()),
                            faction_delta: Some((FactionId::Shredders, 45)),
                            quest_flag: Some(("shredders_pact".into(), "shredders_met".into())),
                            start_battle_enemy: None,
                            heal_party: false,
                            grant_orbs: 60,
                        },
                        DialogueChoice {
                            id: "defy".into(),
                            label: "Desafiar o sindicato (+25 Ordem, combate!)".into(),
                            next_node_id: None,
                            faction_delta: Some((FactionId::MetrolisOrder, 25)),
                            quest_flag: Some(("shredders_pact".into(), "shredders_trial_done".into())),
                            start_battle_enemy: Some("weak_shredder".into()),
                            heal_party: false,
                            grant_orbs: 0,
                        },
                    ],
                },
                DialogueNode {
                    node_id: "deal".into(),
                    text: "Inteligente. Os túneis subterrâneos pertencem a quem sabe o preço do silêncio.".into(),
                    choices: vec![DialogueChoice {
                        id: "close".into(),
                        label: "Seguir adiante".into(),
                        next_node_id: None,
                        faction_delta: None,
                        quest_flag: None,
                        start_battle_enemy: None,
                        heal_party: false,
                        grant_orbs: 0,
                    }],
                },
            ],
        ),
        RegionId::Ethergrove | RegionId::Starbreeze => (
            "ether_archivist".into(),
            "Arquivista Selene dos Guardiões".into(),
            Some(FactionId::EtherGuardians),
            vec![DialogueNode {
                node_id: "root".into(),
                text: "As marés de éter aqui oscilam em ressonância. Os Guardiões do Éter buscam aliados capazes de conter a sobrecarga.".into(),
                choices: vec![
                    DialogueChoice {
                        id: "attune".into(),
                        label: "Sintonizar pilares astrais (+45 Guardiões, restaura grupo)".into(),
                        next_node_id: None,
                        faction_delta: Some((FactionId::EtherGuardians, 45)),
                        quest_flag: None,
                        start_battle_enemy: None,
                        heal_party: true,
                        grant_orbs: 80,
                    },
                    DialogueChoice {
                        id: "leave".into(),
                        label: "Observar o horizonte astral".into(),
                        next_node_id: None,
                        faction_delta: None,
                        quest_flag: None,
                        start_battle_enemy: None,
                        heal_party: false,
                        grant_orbs: 0,
                    },
                ],
            }],
        ),
        RegionId::AbnegationVeil | RegionId::Icefields => (
            "corlyn_herald".into(),
            "Corlyn, Arauto do Véu".into(),
            Some(FactionId::AbnegationCult),
            vec![DialogueNode {
                node_id: "root".into(),
                text: "Além da geada repousa a Era da Abnegação. Aceita ouvir a profecia de Yiuricat?".into(),
                choices: vec![
                    DialogueChoice {
                        id: "accept".into(),
                        label: "Ouvir a profecia (+45 Culto da Abnegação)".into(),
                        next_node_id: None,
                        faction_delta: Some((FactionId::AbnegationCult, 45)),
                        quest_flag: Some(("corlyn_abnegation".into(), "corlyn_accepted".into())),
                        start_battle_enemy: None,
                        heal_party: false,
                        grant_orbs: 100,
                    },
                    DialogueChoice {
                        id: "resist".into(),
                        label: "Rejeitar o Véu (+30 Guardiões do Éter)".into(),
                        next_node_id: None,
                        faction_delta: Some((FactionId::EtherGuardians, 30)),
                        quest_flag: None,
                        start_battle_enemy: None,
                        heal_party: false,
                        grant_orbs: 0,
                    },
                ],
            }],
        ),
        _ => (
            "vinizi_wanderer".into(),
            "Vinizi, o Viajante Errante".into(),
            faction,
            vec![DialogueNode {
                node_id: "root".into(),
                text: format!(
                    "Saudações em {}! Os caminhos deste bioma escondem relíquias e perigos proporcionais ao seu grupo.",
                    region.display_name()
                ),
                choices: vec![
                    DialogueChoice {
                        id: "mark".into(),
                        label: "Escutar relato sobre a região (+35 Orbs e descanso)".into(),
                        next_node_id: None,
                        faction_delta: faction.map(|f| (f, 20)),
                        quest_flag: Some(("vinizi_mark".into(), "vinizi_met".into())),
                        start_battle_enemy: None,
                        heal_party: true,
                        grant_orbs: 35,
                    },
                    DialogueChoice {
                        id: "close".into(),
                        label: "Continuar exploração".into(),
                        next_node_id: None,
                        faction_delta: None,
                        quest_flag: None,
                        start_battle_enemy: None,
                        heal_party: false,
                        grant_orbs: 0,
                    },
                ],
            }],
        ),
    }
}

fn region_enemies_and_dungeon(
    region: RegionId,
) -> (
    Vec<&'static str>,
    Option<&'static str>,
    Option<(&'static str, &'static str)>,
) {
    match region {
        RegionId::Greenagis => (
            vec!["giant_rat", "greenagis_mutant"],
            Some("rat_catacombs"),
            None,
        ),
        RegionId::Emerelis => (vec!["novice_bandit", "newbie_hunter"], None, None),
        RegionId::Gloomwood => (vec!["beginner_looter", "forest_guardian"], None, None),
        RegionId::Metrolis => (vec!["weak_thief"], None, None),
        RegionId::Mudland => (vec!["mud_golem", "weak_shredder"], None, None),
        RegionId::Murkswamp => (
            vec!["marsh_marauder", "swamp_master"],
            Some("sunken_bastion"),
            None,
        ),
        RegionId::Sunreach => (
            vec!["conscious_beast", "desert_coward"],
            None,
            Some(("Arena de Agorath", "agorath")),
        ),
        RegionId::Tenypt => (
            vec!["small_scorpion", "desert_raider"],
            Some("sunscar_citadel"),
            None,
        ),
        RegionId::SwordTown => (vec!["trained_thief"], None, None),
        RegionId::Sandywater => (
            vec!["cactoid", "mummified_swordsman"],
            None,
            Some(("Templo de Ethria", "ethria")),
        ),
        RegionId::Midgrass => (vec!["midgrass_centaur", "thornbeast"], None, None),
        RegionId::Wornpeaks => (
            vec!["mountain_goat", "mountain_hermit"],
            None,
            Some(("Forja de Orsinium", "orsinium")),
        ),
        RegionId::Ethergrove => (
            vec!["ethereal_hunter", "wood_golem"],
            Some("ethereal_abyss"),
            None,
        ),
        RegionId::Icefields => (
            vec!["ice_warrior", "frost_shaman"],
            Some("glacial_sanctum"),
            None,
        ),
        RegionId::Starbreeze => (
            vec!["corrupt_monk", "etherking"],
            None,
            Some(("Trono Celeste de Vastorránt", "macrolord_vastorrant")),
        ),
        RegionId::AmeliaCitadel => (
            vec!["stone_golem", "echo_mimic"],
            Some("amelia_shattered_citadel"),
            Some(("Câmara da Coroa de Amelia", "amelia_echo")),
        ),
        RegionId::AbnegationVeil => (
            vec!["abominable_maquiran", "frost_shaman"],
            Some("abnegation_altar"),
            Some(("Santuário de Yiuricat", "yiuricat")),
        ),
        RegionId::PrimordialRift => (
            vec!["mad_scientist", "etherking"],
            None,
            Some(("Núcleo da Convergência", "yiuricat")),
        ),
    }
}

pub fn build_region_grid(region: RegionId) -> GridMapBlueprint {
    let width = 9u8;
    let height = 9u8;
    let mut tiles = vec![GridTileKind::Void; (width as usize) * (height as usize)];
    let mut pois = Vec::new();

    // Base structural layout varied cleanly by biome while remaining 100% connected
    let start = (4u8, 8u8);
    if region.is_city() {
        carve_rect(&mut tiles, width, 1, 1, 7, 7);
        tiles[(3 * width as usize) + 3] = GridTileKind::Void;
        tiles[(3 * width as usize) + 5] = GridTileKind::Void;
        tiles[(5 * width as usize) + 3] = GridTileKind::Void;
        tiles[(5 * width as usize) + 5] = GridTileKind::Void;
    } else {
        carve_rect(&mut tiles, width, 3, 6, 5, 8);
        carve_rect(&mut tiles, width, 1, 3, 3, 5);
        carve_rect(&mut tiles, width, 5, 3, 7, 5);
        carve_rect(&mut tiles, width, 3, 0, 5, 2);
        carve_path(&mut tiles, width, start, (4, 4));
        carve_path(&mut tiles, width, (2, 4), (6, 4));
        carve_path(&mut tiles, width, (4, 4), (4, 1));
        carve_path(&mut tiles, width, (2, 4), (2, 1));
        carve_path(&mut tiles, width, (6, 4), (6, 1));
        carve_path(&mut tiles, width, (2, 1), (6, 1));
    }
    // Ensure spawn is carved
    carve_path(&mut tiles, width, start, (4, 7));

    place_poi(
        &mut tiles,
        &mut pois,
        width,
        GridPoi {
            id: format!("region_{:?}_exit", region),
            x: start.0,
            y: start.1,
            kind: GridTileKind::Exit,
            label: format!("Saída de {}", region.display_name()),
            faction: None,
            npc_id: None,
            enemy_ids: Vec::new(),
            dungeon_id: None,
            dialogue_nodes: Vec::new(),
            loot_orbs: 0,
            loot_items: Vec::new(),
            trap_damage: 0,
        },
    );

    let (npc_id, npc_name, npc_faction, dialogue_nodes) = region_npc_dialogue(region);
    place_poi(
        &mut tiles,
        &mut pois,
        width,
        GridPoi {
            id: format!("region_{:?}_npc", region),
            x: 2,
            y: 4,
            kind: GridTileKind::Npc,
            label: npc_name,
            faction: npc_faction,
            npc_id: Some(npc_id),
            enemy_ids: Vec::new(),
            dungeon_id: None,
            dialogue_nodes,
            loot_orbs: 0,
            loot_items: Vec::new(),
            trap_damage: 0,
        },
    );

    place_poi(
        &mut tiles,
        &mut pois,
        width,
        GridPoi {
            id: format!("region_{:?}_campfire", region),
            x: 6,
            y: 4,
            kind: GridTileKind::Campfire,
            label: "Fogueira de Acampamento".into(),
            faction: None,
            npc_id: None,
            enemy_ids: Vec::new(),
            dungeon_id: None,
            dialogue_nodes: Vec::new(),
            loot_orbs: 0,
            loot_items: Vec::new(),
            trap_damage: 0,
        },
    );

    let pl_scale = (region.recommended_pl() / 10).max(1);
    place_poi(
        &mut tiles,
        &mut pois,
        width,
        GridPoi {
            id: format!("region_{:?}_chest", region),
            x: 2,
            y: 1,
            kind: GridTileKind::Chest,
            label: format!("Baú de {}", region.display_name()),
            faction: None,
            npc_id: None,
            enemy_ids: Vec::new(),
            dungeon_id: None,
            dialogue_nodes: Vec::new(),
            loot_orbs: 60 * pl_scale,
            loot_items: vec![("camp_ration".into(), 1)],
            trap_damage: 0,
        },
    );

    let (enemies, dungeon_opt, boss_opt) = region_enemies_and_dungeon(region);

    if !region.is_city() {
        place_poi(
            &mut tiles,
            &mut pois,
            width,
            GridPoi {
                id: format!("region_{:?}_trap", region),
                x: 6,
                y: 1,
                kind: GridTileKind::Trap,
                label: "Armadilha Oculta".into(),
                faction: None,
                npc_id: None,
                enemy_ids: Vec::new(),
                dungeon_id: None,
                dialogue_nodes: Vec::new(),
                loot_orbs: 0,
                loot_items: Vec::new(),
                trap_damage: (15 + pl_scale * 2) as i32,
            },
        );
    }

    place_poi(
        &mut tiles,
        &mut pois,
        width,
        GridPoi {
            id: format!("region_{:?}_encounter", region),
            x: 4,
            y: 3,
            kind: GridTileKind::Encounter,
            label: format!("Patrulha de {}", region.display_name()),
            faction: None,
            npc_id: None,
            enemy_ids: enemies.into_iter().map(str::to_string).collect(),
            dungeon_id: None,
            dialogue_nodes: Vec::new(),
            loot_orbs: 0,
            loot_items: Vec::new(),
            trap_damage: 0,
        },
    );

    if let Some(dungeon_id) = dungeon_opt {
        let label = get_dungeon(dungeon_id)
            .map(|d| format!("Entrada: {}", d.display_name))
            .unwrap_or_else(|| format!("Dungeon {dungeon_id}"));
        place_poi(
            &mut tiles,
            &mut pois,
            width,
            GridPoi {
                id: format!("region_{:?}_dungeon", region),
                x: 4,
                y: 0,
                kind: GridTileKind::DungeonEntrance,
                label,
                faction: None,
                npc_id: None,
                enemy_ids: Vec::new(),
                dungeon_id: Some(dungeon_id.to_string()),
                dialogue_nodes: Vec::new(),
                loot_orbs: 0,
                loot_items: Vec::new(),
                trap_damage: 0,
            },
        );
    } else if let Some((boss_label, boss_key)) = boss_opt {
        place_poi(
            &mut tiles,
            &mut pois,
            width,
            GridPoi {
                id: format!("region_{:?}_boss", region),
                x: 4,
                y: 0,
                kind: GridTileKind::BossLair,
                label: boss_label.to_string(),
                faction: None,
                npc_id: None,
                enemy_ids: vec![boss_key.to_string()],
                dungeon_id: None,
                dialogue_nodes: Vec::new(),
                loot_orbs: 0,
                loot_items: Vec::new(),
                trap_damage: 0,
            },
        );
    }

    GridMapBlueprint {
        id: format!("region:{}", region.display_name()),
        title: format!(
            "{} — {}",
            region.display_name(),
            region.biome().display_name()
        ),
        mode: GridSessionMode::Region(region),
        scene_asset_key: region.scene_asset_key().to_string(),
        width,
        height,
        start_x: start.0,
        start_y: start.1,
        start_dir: CardinalDirection::North,
        tiles,
        pois,
    }
}

pub fn build_dungeon_grid(dungeon_id: &str) -> Option<GridMapBlueprint> {
    let dungeon = get_dungeon(dungeon_id)?;
    let is_large = dungeon.tier >= 4;
    let width: u8 = if is_large { 11 } else { 9 };
    let height: u8 = if is_large { 11 } else { 9 };
    let mut tiles = vec![GridTileKind::Void; (width as usize) * (height as usize)];
    let mut pois = Vec::new();

    let mid_x = width / 2;
    let start = (mid_x, height - 1);

    // Carve connected dungeon chambers & corridors
    carve_rect(
        &mut tiles,
        width,
        mid_x - 1,
        height - 3,
        mid_x + 1,
        height - 1,
    );
    carve_rect(
        &mut tiles,
        width,
        1,
        height / 2 - 1,
        width - 2,
        height / 2 + 1,
    );
    carve_rect(&mut tiles, width, mid_x - 1, 0, mid_x + 1, 2);
    carve_path(&mut tiles, width, start, (mid_x, 0));
    carve_path(&mut tiles, width, (1, height / 2), (1, 2));
    carve_path(&mut tiles, width, (1, 2), (mid_x, 2));
    carve_path(&mut tiles, width, (width - 2, height / 2), (width - 2, 2));
    carve_path(&mut tiles, width, (width - 2, 2), (mid_x, 2));

    // Place decorative door ahead of boss lair
    let door_idx = 2usize * (width as usize) + (mid_x as usize);
    tiles[door_idx] = GridTileKind::Door;

    place_poi(
        &mut tiles,
        &mut pois,
        width,
        GridPoi {
            id: format!("dungeon_{dungeon_id}_exit"),
            x: start.0,
            y: start.1,
            kind: GridTileKind::Exit,
            label: format!("Saída de {}", dungeon.display_name),
            faction: None,
            npc_id: None,
            enemy_ids: Vec::new(),
            dungeon_id: Some(dungeon.id.to_string()),
            dialogue_nodes: Vec::new(),
            loot_orbs: 0,
            loot_items: Vec::new(),
            trap_damage: 0,
        },
    );

    // Wave encounters along the route before boss
    let wave_coords = [
        (mid_x, height - 3),
        (1, height / 2),
        (width - 2, height / 2),
        (1, 2),
    ];
    let non_boss_waves = dungeon.waves.len().saturating_sub(1);
    for (idx, wave) in dungeon.waves.iter().take(non_boss_waves).enumerate() {
        let (wx, wy) = wave_coords[idx % wave_coords.len()];
        place_poi(
            &mut tiles,
            &mut pois,
            width,
            GridPoi {
                id: format!("dungeon_{dungeon_id}_wave_{idx}"),
                x: wx,
                y: wy,
                kind: GridTileKind::Encounter,
                label: format!("Onda {}: {}", idx + 1, wave.name),
                faction: None,
                npc_id: None,
                enemy_ids: wave.enemy_ids.iter().map(|s| (*s).to_string()).collect(),
                dungeon_id: Some(dungeon.id.to_string()),
                dialogue_nodes: Vec::new(),
                loot_orbs: 0,
                loot_items: Vec::new(),
                trap_damage: 0,
            },
        );
    }

    // Mid-dungeon campfire & chest & trap
    place_poi(
        &mut tiles,
        &mut pois,
        width,
        GridPoi {
            id: format!("dungeon_{dungeon_id}_campfire"),
            x: mid_x,
            y: height / 2,
            kind: GridTileKind::Campfire,
            label: "Altar de Descanso".into(),
            faction: None,
            npc_id: None,
            enemy_ids: Vec::new(),
            dungeon_id: Some(dungeon.id.to_string()),
            dialogue_nodes: Vec::new(),
            loot_orbs: 0,
            loot_items: Vec::new(),
            trap_damage: 0,
        },
    );

    place_poi(
        &mut tiles,
        &mut pois,
        width,
        GridPoi {
            id: format!("dungeon_{dungeon_id}_chest"),
            x: width - 2,
            y: 2,
            kind: GridTileKind::Chest,
            label: format!("Relicário de {}", dungeon.display_name),
            faction: None,
            npc_id: None,
            enemy_ids: Vec::new(),
            dungeon_id: Some(dungeon.id.to_string()),
            dialogue_nodes: Vec::new(),
            loot_orbs: dungeon.chest_orbs.0 / 2,
            loot_items: dungeon
                .chest_drops
                .first()
                .map(|d| vec![(d.item_id.to_string(), d.min_qty)])
                .unwrap_or_default(),
            trap_damage: 0,
        },
    );

    place_poi(
        &mut tiles,
        &mut pois,
        width,
        GridPoi {
            id: format!("dungeon_{dungeon_id}_trap"),
            x: mid_x - 1,
            y: height / 2 + 1,
            kind: GridTileKind::Trap,
            label: "Runa Explosiva".into(),
            faction: None,
            npc_id: None,
            enemy_ids: Vec::new(),
            dungeon_id: Some(dungeon.id.to_string()),
            dialogue_nodes: Vec::new(),
            loot_orbs: 0,
            loot_items: Vec::new(),
            trap_damage: 25 * (dungeon.tier as i32),
        },
    );

    if let Some(boss_wave) = dungeon.waves.last() {
        place_poi(
            &mut tiles,
            &mut pois,
            width,
            GridPoi {
                id: format!("dungeon_{dungeon_id}_boss"),
                x: mid_x,
                y: 0,
                kind: GridTileKind::BossLair,
                label: boss_wave.name.to_string(),
                faction: None,
                npc_id: None,
                enemy_ids: boss_wave
                    .enemy_ids
                    .iter()
                    .map(|s| (*s).to_string())
                    .collect(),
                dungeon_id: Some(dungeon.id.to_string()),
                dialogue_nodes: Vec::new(),
                loot_orbs: 0,
                loot_items: Vec::new(),
                trap_damage: 0,
            },
        );
    }

    let scene_asset_key = match dungeon.id {
        "amelia_shattered_citadel" => "citadel",
        "ethereal_abyss" | "abnegation_altar" => "dungeon_rift",
        _ => "dungeon_crypt",
    }
    .to_string();

    Some(GridMapBlueprint {
        id: format!("dungeon:{dungeon_id}"),
        title: dungeon.display_name.to_string(),
        mode: GridSessionMode::Dungeon(dungeon.id.to_string()),
        scene_asset_key,
        width,
        height,
        start_x: start.0,
        start_y: start.1,
        start_dir: CardinalDirection::North,
        tiles,
        pois,
    })
}

pub fn start_grid_session(mode: GridSessionMode) -> Option<ActiveGridSession> {
    let bp = match mode {
        GridSessionMode::Region(region) => build_region_grid(region),
        GridSessionMode::Dungeon(ref id) => build_dungeon_grid(id)?,
    };
    Some(ActiveGridSession::from_blueprint(bp))
}

pub fn is_blueprint_fully_connected(bp: &GridMapBlueprint) -> bool {
    let len = (bp.width as usize) * (bp.height as usize);
    let mut visited = vec![false; len];
    let mut queue = VecDeque::new();
    let start_idx = (bp.start_y as usize) * (bp.width as usize) + (bp.start_x as usize);
    if !bp.tile_at(bp.start_x, bp.start_y).is_walkable() {
        return false;
    }
    visited[start_idx] = true;
    queue.push_back((bp.start_x, bp.start_y));

    while let Some((x, y)) = queue.pop_front() {
        for dir in CardinalDirection::ALL {
            let (dx, dy) = dir.delta();
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if nx < 0 || ny < 0 || nx >= bp.width as i32 || ny >= bp.height as i32 {
                continue;
            }
            let ux = nx as u8;
            let uy = ny as u8;
            let idx = (uy as usize) * (bp.width as usize) + (ux as usize);
            if !visited[idx] && bp.tile_at(ux, uy).is_walkable() {
                visited[idx] = true;
                queue.push_back((ux, uy));
            }
        }
    }

    for poi in &bp.pois {
        let idx = (poi.y as usize) * (bp.width as usize) + (poi.x as usize);
        if !visited[idx] {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeons::ALL_DUNGEONS;

    #[test]
    fn test_all_18_regions_and_7_dungeons_build_connected_grids() {
        for region in RegionId::ALL {
            let bp = build_region_grid(region);
            assert_eq!(bp.width, 9);
            assert_eq!(bp.height, 9);
            assert!(
                is_blueprint_fully_connected(&bp),
                "Region grid {:?} has unreachable POIs",
                region
            );
            assert!(!bp.pois.is_empty());
        }

        for dungeon in ALL_DUNGEONS {
            let bp = build_dungeon_grid(dungeon.id).expect("Dungeon blueprint missing");
            assert!(bp.width == 9 || bp.width == 11);
            assert!(
                is_blueprint_fully_connected(&bp),
                "Dungeon grid '{}' has unreachable POIs",
                dungeon.id
            );
            assert!(bp.pois.iter().any(|p| p.kind == GridTileKind::BossLair));
        }
    }

    #[test]
    fn test_grid_movement_fog_of_war_poi_triggers_and_dialogue() {
        let mut session = start_grid_session(GridSessionMode::Region(RegionId::Metrolis)).unwrap();
        let initial_discovered = session.discovered_tiles.iter().filter(|d| **d).count();
        assert!(initial_discovered >= 4);

        // Turn left & walk toward NPC at (2, 4) from (4, 8)
        let turn_res = step_grid_session(&mut session, GridMoveCommand::TurnLeft);
        assert!(turn_res.turned);
        assert_eq!(session.facing, CardinalDirection::West);

        // Turn back North, move forward to (4, 4), then left to (2, 4)
        step_grid_session(&mut session, GridMoveCommand::TurnRight);
        for _ in 0..4 {
            let r = step_grid_session(&mut session, GridMoveCommand::Forward);
            assert!(r.moved);
        }
        assert_eq!((session.player_x, session.player_y), (4, 4));

        step_grid_session(&mut session, GridMoveCommand::StrafeLeft);
        let npc_step = step_grid_session(&mut session, GridMoveCommand::StrafeLeft);
        assert_eq!((session.player_x, session.player_y), (2, 4));
        assert!(npc_step
            .events
            .iter()
            .any(|e| matches!(e, GridStepEvent::StartedDialogue { .. })));
        assert!(session.active_dialogue.is_some());

        let outcome = resolve_dialogue_choice(&mut session, "pledge").unwrap();
        assert!(!outcome.closed);
        assert_eq!(outcome.faction_delta, Some((FactionId::MetrolisOrder, 40)));
        let close_outcome = resolve_dialogue_choice(&mut session, "close").unwrap();
        assert!(close_outcome.closed);
        assert!(session.active_dialogue.is_none());

        let minimap = render_ascii_minimap(&session);
        assert!(minimap.contains('^'));
        assert!(!visible_tiles_around(&session, 2).is_empty());
        assert!(!first_person_corridor_slices(&session, 3).is_empty());
    }
}
