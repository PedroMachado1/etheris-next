use std::{collections::BTreeSet, fmt::Display, mem::discriminant};

use bson::oid::ObjectId;
use chrono::{DateTime, Duration, Utc};
use etheris_common::{clear_string, Attribute};
use etheris_core::{
    adjust_faction_reputation, compute_ending_lineage_bonuses, create_boss_relic,
    find_companion_flexible, pledge_faction, record_bestiary_victory, record_character_death,
    resolve_battle_turn, resolve_dialogue_choice, shop_discount_multiplier_for_region,
    start_grid_session, summon_lineage_echo, unlock_ending, AccountState, ActiveBattleSession,
    ActiveDungeonRun, ActiveGridSession, BattleAnomaly, BattleFighterSnapshot, BattleSessionError,
    BattleSessionKind, BattleSessionStatus, BattleTurnAction, BattleTurnResult, CombatLogLine,
    CombatStyle, DeathInheritanceReport, DialogueChoiceOutcome, DungeonError, EndingId,
    EndingUnlockReport, EquippedGear, EquippedItem, EtherBlessingKind, EventLogKind, FactionError,
    FactionId, FactionReputationReport, GridMoveCommand, GridSessionMode, GridStepEvent,
    GridStepResult, IdleSettleMode, PartyError, PartyMemberOrigin, PartyMemberState,
    PartyMemberStatus, PartyRow, PartyState, QuestProgressUpdate, RelicInstance, MAX_PARTY_SIZE,
};
use etheris_data::{
    appearance::CharacterAppearance,
    items::{
        self,
        recipes::{get_item_by_recipe, Ingredient, ALL_RECIPES},
        Item, ItemTag,
    },
    personality::Personality,
    util::translate,
    world::regions::{RegionKind, WorldRegion},
    ItemValue, ItemValues, ShopItem, SkillKind,
};
use etheris_discord::twilight_model::id::{marker::UserMarker, Id};
use etheris_util::{generate_random_character_appearance, math};
use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};

use crate::{
    account_model::AccountModel,
    character_model::{
        skill_kind_from_str, skill_kind_to_key, CharacterFlag, CharacterModel, DeathCause,
        DeathInfo, MentalLevel,
    },
    combat_v2_service::{
        abandon_character_dungeon, build_player_combat_snapshot, claim_dungeon_chest,
        record_character_slayer_kill, start_character_dungeon, toggle_character_blessing,
        unscale_stat_from_target_max, DungeonChestReport,
    },
    common::{ConcurrencyConflictError, DatabaseDateTime},
    equipment_service::{key_to_boss_kind, sync_legacy_weapon},
    idle_service::{settle_character_idle, world_region_to_core},
    pvp_model::{PvpChallengeModel, PvpChallengeStatus},
    quest_service::{
        ensure_legacy_tags_migrated, on_character_boss_defeated, on_character_dungeon_cleared,
        on_character_enemy_defeated, on_character_quest_event_flag, on_character_region_visited,
        record_character_lore_read,
    },
    EtherisDatabase,
};

const XP_REQUIRED_TO_LEVELUP: u32 = 100;
const KNOWLEDGE_XP_REQUIRED_TO_LEVELUP: u32 = 200;
const TRAVEL_AP_COST: u32 = 5;
const MAX_BATTLE_ALLOCATIONS: usize = 6;
const MAX_BATTLE_ITEM_AMOUNT: usize = 5;
const MAX_EQUIPPED_SKILLS: usize = 7;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionError {
    AlreadyHasCharacter,
    CharacterNotFound,
    CharacterDead,
    Conflict(String),
    CooldownActive {
        identifier: String,
        remaining_secs: i64,
    },
    InsufficientActionPoints {
        required: u32,
        available: u32,
    },
    InsufficientOrbs {
        required: i64,
        available: i64,
    },
    InsufficientProvisions,
    BattleInProgress,
    NoActiveBattle,
    BattleNotFinished,
    NoActiveGrid,
    NotInCity,
    InvalidInput(String),
    NotFound(String),
    Forbidden(String),
    Core(String),
    Database(String),
}

impl Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyHasCharacter => {
                write!(f, "Você já possui um personagem vivo registrado.")
            }
            Self::CharacterNotFound => {
                write!(f, "Nenhum personagem vivo encontrado para esta conta.")
            }
            Self::CharacterDead => write!(f, "Este personagem já caiu em combate."),
            Self::Conflict(msg) => write!(f, "Conflito de concorrência: {msg}"),
            Self::CooldownActive {
                identifier,
                remaining_secs,
            } => write!(
                f,
                "Ação `{identifier}` em recarga. Aguarde {remaining_secs}s."
            ),
            Self::InsufficientActionPoints {
                required,
                available,
            } => write!(
                f,
                "Pontos de ação insuficientes (necessário {required} AP, disponível {available} AP)."
            ),
            Self::InsufficientOrbs {
                required,
                available,
            } => write!(
                f,
                "Orbs insuficientes (necessário {required} ◎, disponível {available} ◎)."
            ),
            Self::InsufficientProvisions => {
                write!(f, "Sem provisões ou ração de campanha suficiente para acampar.")
            }
            Self::BattleInProgress => {
                write!(f, "Há um combate ativo em andamento. Conclua ou recue antes.")
            }
            Self::NoActiveBattle => write!(f, "Não há combate ativo no momento."),
            Self::BattleNotFinished => write!(f, "O combate ainda está em andamento."),
            Self::NoActiveGrid => write!(f, "Nenhuma sessão de exploração em grid ativa."),
            Self::NotInCity => {
                write!(f, "Você precisa estar em uma cidade para realizar esta ação.")
            }
            Self::InvalidInput(msg) => f.write_str(msg),
            Self::NotFound(msg) => f.write_str(msg),
            Self::Forbidden(msg) => f.write_str(msg),
            Self::Core(msg) => f.write_str(msg),
            Self::Database(msg) => write!(f, "Erro de persistência: {msg}"),
        }
    }
}

impl std::error::Error for SessionError {}

impl SessionError {
    pub fn from_anyhow(err: anyhow::Error) -> Self {
        if let Some(conflict) = err.downcast_ref::<ConcurrencyConflictError>() {
            Self::Conflict(conflict.to_string())
        } else {
            Self::Database(err.to_string())
        }
    }
}

impl From<PartyError> for SessionError {
    fn from(value: PartyError) -> Self {
        match value {
            PartyError::InsufficientOrbs {
                required,
                available,
            } => Self::InsufficientOrbs {
                required,
                available,
            },
            PartyError::CompanionNotFound(q) => {
                Self::NotFound(format!("Companheiro `{q}` não encontrado."))
            }
            PartyError::EchoNotFound(id) => Self::NotFound(format!("Eco `{id}` não encontrado.")),
            PartyError::MemberNotFound(id) => {
                Self::NotFound(format!("Membro `{id}` não encontrado."))
            }
            other => Self::Core(other.to_string()),
        }
    }
}

impl From<FactionError> for SessionError {
    fn from(value: FactionError) -> Self {
        Self::Core(value.to_string())
    }
}

impl From<DungeonError> for SessionError {
    fn from(value: DungeonError) -> Self {
        match value {
            DungeonError::InsufficientActionPoints {
                required,
                available,
            } => Self::InsufficientActionPoints {
                required,
                available,
            },
            DungeonError::UnknownDungeon(q) => {
                Self::NotFound(format!("Dungeon `{q}` não encontrada."))
            }
            other => Self::Core(other.to_string()),
        }
    }
}

impl From<BattleSessionError> for SessionError {
    fn from(value: BattleSessionError) -> Self {
        Self::Core(value.to_string())
    }
}

// --- DTO / Outcome Structs ---

#[derive(Debug, Clone)]
pub struct CreateCharacterInput {
    pub name: String,
    pub personalities: Vec<Personality>,
    pub combat_style: CombatStyle,
    pub appearance: Option<CharacterAppearance>,
}

#[derive(Debug, Clone)]
pub struct CreateCharacterOutcome {
    pub character: CharacterModel,
    pub account: AccountModel,
    pub starting_orbs: i64,
    pub inherited_recipes_count: usize,
    pub starter_weapon_id: &'static str,
}

#[derive(Debug, Clone)]
pub struct RestOutcome {
    pub character: CharacterModel,
    pub ap_spent: u32,
    pub revived_members: usize,
}

#[derive(Debug, Clone)]
pub struct MeditateOutcome {
    pub character: CharacterModel,
    pub won: bool,
    pub mental_level_before: MentalLevel,
    pub mental_level_after: MentalLevel,
    pub potential_after: f64,
    pub knowledge_xp_gained: u32,
    pub intelligence_xp_gained: u32,
    pub unlocked_control_power: bool,
    pub log_lines: Vec<CombatLogLine>,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainStat {
    Strength,
    Health,
}

#[derive(Debug, Clone)]
pub struct TrainOutcome {
    pub character: CharacterModel,
    pub stat: TrainStat,
    pub xp_gained: u32,
    pub levels_gained: u32,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct StudyOutcome {
    pub character: CharacterModel,
    pub intelligence_xp_gained: u32,
    pub intelligence_levels_gained: u32,
    pub knowledge_xp_gained: u32,
    pub knowledge_points_gained: u32,
    pub discovered_skills: Vec<SkillKind>,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct AllocateOutcome {
    pub character: CharacterModel,
    pub item_id: String,
    pub display_name: String,
    pub quantity_allocated: usize,
}

#[derive(Debug, Clone)]
pub struct DeallocateOutcome {
    pub character: CharacterModel,
    pub item_id: String,
    pub display_name: String,
    pub quantity_deallocated: usize,
}

#[derive(Debug, Clone)]
pub struct LearnSkillOutcome {
    pub character: CharacterModel,
    pub skill: SkillKind,
    pub skill_key: &'static str,
    pub knowledge_cost: u32,
    pub auto_equipped: bool,
}

#[derive(Debug, Clone)]
pub struct ToggleSkillOutcome {
    pub character: CharacterModel,
    pub skill: SkillKind,
    pub skill_key: &'static str,
    pub equipped: bool,
}

#[derive(Debug, Clone)]
pub struct ToggleBlessingOutcome {
    pub character: CharacterModel,
    pub blessing: EtherBlessingKind,
    pub active: bool,
}

#[derive(Debug, Clone)]
pub struct DailyOutcome {
    pub character: CharacterModel,
    pub revived_members: usize,
}

#[derive(Debug, Clone)]
pub struct GridStepOutcome {
    pub character: CharacterModel,
    pub account: AccountModel,
    pub step: GridStepResult,
    pub triggered_enemy_ids: Vec<String>,
    pub is_boss_lair: bool,
    pub dungeon_entrance: Option<String>,
    pub reached_exit: bool,
    pub hero_died: bool,
    pub death_report: Option<DeathInheritanceReport>,
    pub messages: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct DialogueOutcome {
    pub character: CharacterModel,
    pub account: AccountModel,
    pub outcome: DialogueChoiceOutcome,
    pub messages: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CampOutcome {
    pub character: CharacterModel,
    pub provisions_spent: u32,
    pub used_camp_ration: bool,
    pub free_campfire: bool,
    pub revived_members: usize,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct WaitOutcome {
    pub character: CharacterModel,
    pub resistance_recovered: i32,
    pub ether_recovered: i32,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct TravelOutcome {
    pub character: CharacterModel,
    pub account: AccountModel,
    pub from_region: WorldRegion,
    pub to_region: WorldRegion,
    pub price_paid: i64,
    pub quest_updates: Vec<QuestProgressUpdate>,
    pub idle_note: Option<String>,
}

#[derive(Debug, Clone)]
pub struct StartDungeonGridOutcome {
    pub character: CharacterModel,
    pub run: ActiveDungeonRun,
    pub grid: ActiveGridSession,
}

#[derive(Debug, Clone)]
pub struct AbandonDungeonGridOutcome {
    pub character: CharacterModel,
    pub abandoned: ActiveDungeonRun,
    pub grid: ActiveGridSession,
}

#[derive(Debug, Clone)]
pub struct BattleSettlementOutcome {
    pub status: BattleSessionStatus,
    pub orbs_gained: i64,
    pub xp_gained: u32,
    pub style_used: CombatStyle,
    pub style_level_before: u32,
    pub style_level_after: u32,
    pub items_gained: Vec<(String, usize)>,
    pub relics_gained: Vec<RelicInstance>,
    pub dungeon_chest: Option<DungeonChestReport>,
    pub newly_unlocked_autofarm: Vec<String>,
    pub quest_updates: Vec<QuestProgressUpdate>,
    pub death_report: Option<DeathInheritanceReport>,
    pub messages: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct BattleActionOutcome {
    pub character: CharacterModel,
    pub account: AccountModel,
    pub turn_result: BattleTurnResult,
    pub settlement: Option<BattleSettlementOutcome>,
}

#[derive(Debug, Clone)]
pub struct RecruitCompanionOutcome {
    pub character: CharacterModel,
    pub companion_id: String,
    pub companion_name: String,
    pub cost_paid: i64,
}

#[derive(Debug, Clone)]
pub struct RecruitEchoOutcome {
    pub character: CharacterModel,
    pub fallen_character_id: String,
    pub echo_member_id: String,
    pub row: PartyRow,
}

#[derive(Debug, Clone)]
pub struct HealPartyOutcome {
    pub character: CharacterModel,
    pub revived_members: usize,
    pub provisions_spent: u32,
    pub orbs_spent: i64,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct ConsumeItemOutcome {
    pub character: CharacterModel,
    pub item_id: String,
    pub display_name: String,
    pub quantity: usize,
    pub health_healed: i32,
    pub ether_healed: i32,
    pub revived_members: usize,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct LorePageView {
    pub title: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct ReadLoreOutcome {
    pub character: CharacterModel,
    pub account: AccountModel,
    pub item_id: String,
    pub title: String,
    pub pages: Vec<LorePageView>,
    pub newly_discovered: bool,
    pub translator_consumed: bool,
}

#[derive(Debug, Clone)]
pub struct CraftOutcome {
    pub character: CharacterModel,
    pub output_item_id: String,
    pub display_name: String,
    pub output_quantity: usize,
    pub consumed_ingredients: Vec<(String, usize)>,
}

#[derive(Debug, Clone)]
pub struct ShopBuyOutcome {
    pub character: CharacterModel,
    pub item_id: String,
    pub display_name: String,
    pub quantity: usize,
    pub total_cost: i64,
    pub discount_multiplier: f64,
}

#[derive(Debug, Clone)]
pub struct ShopSellOutcome {
    pub character: CharacterModel,
    pub item_id: String,
    pub display_name: String,
    pub quantity: usize,
    pub orbs_gained: i64,
}

#[derive(Debug, Clone)]
pub struct WorkCityOutcome {
    pub character: CharacterModel,
    pub region: WorldRegion,
    pub salary: i64,
    pub ap_spent: u32,
    pub strength_xp: u32,
    pub health_xp: u32,
    pub intelligence_xp: u32,
}

#[derive(Debug, Clone)]
pub enum SocialTransfer {
    Orbs(i64),
    Item { item_query: String, quantity: usize },
}

#[derive(Debug, Clone)]
pub struct SocialTransferOutcome {
    pub sender: CharacterModel,
    pub recipient: CharacterModel,
    pub summary: String,
}

#[derive(Debug, Clone)]
pub struct PvpTurnOutcome {
    pub challenge: PvpChallengeModel,
    pub turn_result: BattleTurnResult,
    pub winner_user_id: Option<String>,
    pub messages: Vec<String>,
}

// --- Internal Helpers ---

fn parse_user_marker_id(user_id: &str) -> Id<UserMarker> {
    user_id
        .trim()
        .parse::<u64>()
        .ok()
        .filter(|&v| v > 0)
        .map(Id::new)
        .unwrap_or_else(|| Id::new(1))
}

async fn load_alive_character(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<CharacterModel, SessionError> {
    let ch = db
        .characters()
        .get_by_user(user_id)
        .await
        .map_err(SessionError::from_anyhow)?
        .ok_or(SessionError::CharacterNotFound)?;
    if !ch.alive {
        return Err(SessionError::CharacterDead);
    }
    Ok(ch)
}

async fn load_alive_character_and_account(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<(CharacterModel, AccountModel), SessionError> {
    let ch = load_alive_character(db, user_id).await?;
    let acc = db
        .accounts()
        .get_or_create_by_user(user_id)
        .await
        .map_err(SessionError::from_anyhow)?;
    Ok((ch, acc))
}

async fn check_no_cooldown(
    db: &EtherisDatabase,
    user_id: &str,
    identifier: &str,
) -> Result<(), SessionError> {
    if let Some(cd) = db
        .cooldowns()
        .get_user_cooldown(user_id.to_string(), identifier.to_string())
        .await
        .map_err(SessionError::from_anyhow)?
    {
        let remaining_secs = (cd.ends_at.0 - Utc::now()).num_seconds().max(1);
        return Err(SessionError::CooldownActive {
            identifier: identifier.to_string(),
            remaining_secs,
        });
    }
    Ok(())
}

async fn save_character_cas(
    db: &EtherisDatabase,
    character: &mut CharacterModel,
) -> Result<(), SessionError> {
    db.characters()
        .save_checked(character)
        .await
        .map_err(SessionError::from_anyhow)
}

async fn save_character_and_account_cas(
    db: &EtherisDatabase,
    character: &mut CharacterModel,
    account: &mut AccountModel,
    account_dirty: bool,
) -> Result<(), SessionError> {
    save_character_cas(db, character).await?;
    if account_dirty {
        db.accounts()
            .save_checked(account)
            .await
            .map_err(SessionError::from_anyhow)?;
    }
    Ok(())
}

fn starter_weapon_for_style(style: CombatStyle) -> (&'static str, SkillKind) {
    match style {
        CombatStyle::Melee => ("bronze_sword", SkillKind::SimpleCut),
        CombatStyle::Ranged => ("oak_shortbow", SkillKind::IcyShot),
        CombatStyle::Ether => ("oak_staff", SkillKind::EtherFlow),
    }
}

fn find_catalog_item(query: &str) -> Option<Item> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    items::get_item(trimmed).or_else(|| items::get_item_by_name(trimmed))
}

fn find_character_inventory_item(
    character: &CharacterModel,
    query: &str,
) -> Option<(crate::common::InventoryItem, Item)> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    let inv = character
        .inventory
        .iter()
        .find(|it| it.identifier == trimmed)
        .cloned()
        .or_else(|| character.get_inventory_item_by_name(trimmed).cloned())?;
    let item = items::get_item(&inv.identifier)?;
    Some((inv, item))
}

fn find_character_battle_item(
    character: &CharacterModel,
    query: &str,
) -> Option<(crate::common::InventoryItem, Item)> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    let inv = character
        .battle_inventory
        .iter()
        .find(|it| it.identifier == trimmed)
        .cloned()
        .or_else(|| {
            character
                .get_battle_inventory_item_by_name(trimmed)
                .cloned()
        })?;
    let item = items::get_item(&inv.identifier)?;
    Some((inv, item))
}

fn sync_battle_allies_to_character(character: &mut CharacterModel, battle: &ActiveBattleSession) {
    if let Some(hero_snap) = battle.allies.iter().find(|a| a.is_hero()) {
        let hero_snapshot = build_player_combat_snapshot(character);
        character.stats.resistance.value = unscale_stat_from_target_max(
            hero_snap.resistance.value,
            hero_snapshot.max_resistance,
            character.stats.resistance.max,
        );
        character.stats.vitality.value = unscale_stat_from_target_max(
            hero_snap.vitality.value,
            hero_snapshot.max_vitality,
            character.stats.vitality.max,
        );
        character.stats.ether.value = unscale_stat_from_target_max(
            hero_snap.ether.value,
            hero_snapshot.max_ether,
            character.stats.ether.max,
        );
        character.active_blessings.active = hero_snap.blessings.clone();
    }

    for ally_snap in &battle.allies {
        if let Some(member) = character
            .party
            .members
            .iter_mut()
            .find(|m| m.id == ally_snap.id)
        {
            member.row = ally_snap.row;
            if ally_snap.is_hero() {
                member.status = if ally_snap.vitality.value <= 0 && battle.has_consequences {
                    PartyMemberStatus::Dead
                } else {
                    PartyMemberStatus::Ready
                };
            } else {
                member.status = if ally_snap.vitality.value <= 0
                    || ally_snap.status == PartyMemberStatus::Incapacitated
                {
                    PartyMemberStatus::Incapacitated
                } else {
                    PartyMemberStatus::Ready
                };
            }
            member.resistance = ally_snap.resistance;
            member.vitality = ally_snap.vitality;
            member.ether = ally_snap.ether;
        }
    }

    character.sync_hero_party_member();
}

fn default_grid_for_character(character: &CharacterModel) -> ActiveGridSession {
    if let Some(run) = &character.active_dungeon {
        if let Some(grid) = start_grid_session(GridSessionMode::Dungeon(run.dungeon_id.clone())) {
            return grid;
        }
    }
    let core_region = world_region_to_core(character.region);
    start_grid_session(GridSessionMode::Region(core_region))
        .expect("every region has a valid grid blueprint")
}

// --- 1. Character Lifecycle & Progression ---

pub fn build_new_character_from_account(
    user_id: &str,
    account: &AccountModel,
    input: CreateCharacterInput,
) -> Result<(CharacterModel, &'static str), SessionError> {
    let name = input.name.trim().to_string();
    if !(2..=32).contains(&name.chars().count()) {
        return Err(SessionError::InvalidInput(
            "O nome do personagem deve ter entre 2 e 32 caracteres.".into(),
        ));
    }

    if input.personalities.is_empty() || input.personalities.len() > 3 {
        return Err(SessionError::InvalidInput(
            "Escolha entre 1 e 3 traços de personalidade.".into(),
        ));
    }
    let mut seen = BTreeSet::new();
    for p in &input.personalities {
        if !seen.insert(*p) {
            return Err(SessionError::InvalidInput(
                "Personalidades duplicadas não são permitidas.".into(),
            ));
        }
        for excl in p.exclusive_personality() {
            if input.personalities.contains(excl) {
                return Err(SessionError::InvalidInput(format!(
                    "As personalidades {} e {} são incompatíveis.",
                    p, excl
                )));
            }
        }
    }

    let marker_id = parse_user_marker_id(user_id);
    let appearance = input
        .appearance
        .unwrap_or_else(generate_random_character_appearance);

    let (starter_weapon_id, starter_skill) = starter_weapon_for_style(input.combat_style);

    let mut character = CharacterModel::new(
        marker_id,
        name,
        input.personalities.clone(),
        vec![starter_skill.clone()],
        appearance,
    );
    character.user_id = user_id.to_string();
    character.account_id = Some(account.id);
    character.generation = account.state.generation;
    character.provisions = 10;

    let ending_bonuses = compute_ending_lineage_bonuses(&account.state.unlocked_endings);
    let starting_orbs =
        account.state.lineage_bonuses.starting_orbs + ending_bonuses.starting_orbs_bonus;
    if starting_orbs > 0 {
        character.add_orbs(starting_orbs);
    }

    let mut learnable = input
        .personalities
        .iter()
        .flat_map(|p| p.initial_learnable_skills())
        .collect::<Vec<_>>();
    learnable.sort_unstable();
    learnable.dedup();
    for sk in learnable {
        character.aknowledge_skill(sk);
    }

    character.add_item(
        items::special::RECIPE_BOOK,
        1,
        Some(ItemValues {
            values: vec![
                ItemValue::AlternativeName(format!("Livro de Receitas de {}", character.name)),
                ItemValue::Recipes(account.state.unlocked_recipes.clone()),
            ],
        }),
    );
    character.add_item(items::consumable::SLICE_OF_BREAD, 5, None);
    character.add_item(items::consumable::CAMP_RATION, 2, None);

    character.equipment.equip(
        etheris_core::EquipmentSlot::MainHand,
        EquippedItem::Standard(EquippedGear::new_base(starter_weapon_id)),
    );
    sync_legacy_weapon(&mut character);

    character.visited_regions.insert(character.region);
    let initial_row = match input.combat_style {
        CombatStyle::Melee => PartyRow::Frontline,
        CombatStyle::Ranged | CombatStyle::Ether => PartyRow::Backline,
    };
    character.sync_hero_party_member();
    if let Some(hero) = character.party.members.first_mut() {
        hero.row = initial_row;
    }

    character.active_grid = Some(default_grid_for_character(&character));

    Ok((character, starter_weapon_id))
}

pub async fn create_character_for_user(
    db: &EtherisDatabase,
    user_id: &str,
    input: CreateCharacterInput,
) -> Result<CreateCharacterOutcome, SessionError> {
    if db
        .characters()
        .get_by_user(user_id)
        .await
        .map_err(SessionError::from_anyhow)?
        .is_some()
    {
        return Err(SessionError::AlreadyHasCharacter);
    }

    let account = db
        .accounts()
        .get_or_create_by_user(user_id)
        .await
        .map_err(SessionError::from_anyhow)?;

    let (mut character, starter_weapon_id) =
        build_new_character_from_account(user_id, &account, input)?;
    let starting_orbs = character.orbs;
    let inherited_recipes_count = account.state.unlocked_recipes.len();

    // Ensure PL is computed on creation before insert
    db.characters().save(character.clone()).await.ok();
    db.characters()
        .collection
        .insert_one(character.clone(), None)
        .await
        .map_err(|e| SessionError::Database(e.to_string()))?;

    // Recompute PL via save_checked so version becomes 1 cleanly
    save_character_cas(db, &mut character).await?;

    Ok(CreateCharacterOutcome {
        character,
        account,
        starting_orbs,
        inherited_recipes_count,
        starter_weapon_id,
    })
}

pub fn apply_rest_character(character: &mut CharacterModel) -> Result<RestOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }
    let ap_price = if character.region.kind() == RegionKind::City {
        0
    } else {
        3
    };
    if ap_price > 0 && character.action_points < ap_price {
        return Err(SessionError::InsufficientActionPoints {
            required: ap_price,
            available: character.action_points,
        });
    }

    character.action_points = character.action_points.saturating_sub(ap_price);
    character.stats.resistance.value = character.stats.resistance.max;
    character.stats.vitality.value = character.stats.vitality.max;
    character.stats.ether.value = character.stats.ether.max;

    let revived = etheris_core::revive_incapacitated_members(&mut character.party, 1.0);
    for member in &mut character.party.members {
        if member.status == PartyMemberStatus::Ready {
            member.resistance.value = member.resistance.max;
            member.vitality.value = member.vitality.max;
            member.ether.value = member.ether.max;
        }
    }
    character.sync_hero_party_member();

    Ok(RestOutcome {
        character: character.clone(),
        ap_spent: ap_price,
        revived_members: revived,
    })
}

pub async fn rest_character(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<RestOutcome, SessionError> {
    check_no_cooldown(db, user_id, "REST").await?;
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_rest_character(&mut character)?;
    save_character_cas(db, &mut character).await?;
    db.cooldowns()
        .create_cooldown(user_id, "REST", Duration::minutes(10))
        .await
        .map_err(SessionError::from_anyhow)?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_meditate_character(
    character: &mut CharacterModel,
    seed: u64,
) -> Result<MeditateOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }
    if character.action_points < 3 {
        return Err(SessionError::InsufficientActionPoints {
            required: 3,
            available: character.action_points,
        });
    }

    character.action_points = character.action_points.saturating_sub(3);
    character.sync_hero_party_member();

    let mult = match character.mental_level {
        MentalLevel::Laymen => 0.5,
        MentalLevel::Beginner => 0.75,
        MentalLevel::Novice => 1.0,
        MentalLevel::Accustomed => 1.5,
        MentalLevel::Spirited => 1.8,
        MentalLevel::Strong => 2.5,
        MentalLevel::Master => 3.5,
        MentalLevel::Champion => 5.0,
        MentalLevel::Legend => 6.0,
    };

    let hero_snap = build_player_combat_snapshot(character);
    let mut hero = BattleFighterSnapshot::from_party_member(
        &character.to_hero_party_member(),
        "hero".to_string(),
    );
    hero.resistance = Attribute::new(hero_snap.max_resistance, hero_snap.max_resistance);
    hero.vitality = Attribute::new(hero_snap.max_vitality, hero_snap.max_vitality);
    hero.ether = Attribute::new(hero_snap.max_ether, hero_snap.max_ether);
    hero.damage_reduction_pct = hero_snap.damage_reduction_pct;
    hero.crit_chance_pct = hero_snap.crit_chance_pct;
    hero.blessings = hero_snap.active_blessings;

    let shadow_res = ((hero_snap.max_resistance as f64) * mult).round().max(30.0) as i32;
    let shadow_vit = ((hero_snap.max_vitality as f64) * mult).round().max(15.0) as i32;
    let shadow_atk = ((hero_snap.attack_power as f64) * mult * 0.85)
        .round()
        .max(8.0) as i32;
    let shadow = BattleFighterSnapshot::new_enemy(
        "inner_shadow",
        "Sombra Interior",
        0,
        PartyRow::Frontline,
        hero.style,
        shadow_res,
        shadow_vit,
        hero_snap.max_ether,
        0,
        shadow_atk,
        (hero_snap.defense as f64 * mult * 0.7).round() as i32,
        hero.skills.clone(),
        "elemental_ether",
    );

    let mut session = ActiveBattleSession::new(
        format!("meditate_{}", ObjectId::new().to_hex()),
        BattleSessionKind::WildEncounter,
        false,
        seed,
        vec![],
        vec![hero],
        vec![shadow],
    );
    session.risk_life_used = true;

    for _ in 0..24 {
        if session.status != BattleSessionStatus::Ongoing {
            break;
        }
        let skill_opt = session.allies[0].skills.first().cloned();
        let action = if let Some(sid) = skill_opt {
            if session.allies[0].ether.value >= 12 {
                BattleTurnAction::UseSkill {
                    actor_id: "hero".into(),
                    skill_id: sid,
                    target_id: "inner_shadow".into(),
                }
            } else {
                BattleTurnAction::BasicAttack {
                    actor_id: "hero".into(),
                    target_id: "inner_shadow".into(),
                }
            }
        } else {
            BattleTurnAction::BasicAttack {
                actor_id: "hero".into(),
                target_id: "inner_shadow".into(),
            }
        };
        let _ = resolve_battle_turn(&mut session, action);
    }

    let won = session.status == BattleSessionStatus::Victory;
    let shadow_end = &session.enemies[0];
    let shadow_max = (shadow_end.resistance.max + shadow_end.vitality.max).max(1) as f32;
    let shadow_cur = (shadow_end.resistance.value + shadow_end.vitality.value).max(0) as f32;
    let total_dmg_dealt_ratio = (1.0 - shadow_cur / shadow_max).clamp(0.0, 1.0);

    let mental_level_before = character.mental_level;
    let mut unlocked_control_power = false;

    let (knowledge_xp_gained, intelligence_xp_gained, message) = if won {
        let mut kxp = 25 + (total_dmg_dealt_ratio * 60.0).round() as u32;
        let mut ixp = 100 + (total_dmg_dealt_ratio * 300.0).round() as u32;
        kxp = (kxp as f64 * character.mental_level.reward_multiplier()) as u32;
        ixp = (ixp as f64 * character.mental_level.reward_multiplier()) as u32;

        let next_level = match character.mental_level {
            MentalLevel::Laymen => Some(MentalLevel::Beginner),
            MentalLevel::Beginner => Some(MentalLevel::Novice),
            MentalLevel::Novice => Some(MentalLevel::Accustomed),
            MentalLevel::Accustomed => Some(MentalLevel::Spirited),
            MentalLevel::Spirited => Some(MentalLevel::Strong),
            MentalLevel::Strong => Some(MentalLevel::Master),
            MentalLevel::Master => Some(MentalLevel::Champion),
            MentalLevel::Champion => Some(MentalLevel::Legend),
            MentalLevel::Legend => None,
        };

        if next_level.is_none() {
            kxp = (kxp as f32 * 0.4).round() as u32 + 2;
            ixp = (ixp as f32 * 0.4).round() as u32 + 2;
        }

        character.knowledge_xp += kxp;
        character.intelligence_xp += ixp;
        if let Some(nl) = next_level {
            character.potential = ((character.potential + 0.1) * 100.0).round() / 100.0;
            character.mental_level = nl;
        }
        if character.mental_level == MentalLevel::Accustomed
            && character
                .actions
                .insert(crate::character_model::BattleAction::ControlPower)
        {
            unlocked_control_power = true;
        }

        let msg = if let Some(nl) = next_level {
            format!(
                "Você venceu sua Sombra Interior! +{kxp} XP Conhecimento, +{ixp} XP Inteligência, +10% potencial e alcançou o estágio {nl}."
            )
        } else {
            format!(
                "Você venceu sua Sombra Interior no estágio máximo! +{kxp} XP Conhecimento e +{ixp} XP Inteligência."
            )
        };
        (kxp, ixp, msg)
    } else {
        let kxp = 1 + (total_dmg_dealt_ratio * 10.0).round() as u32;
        let ixp = 3 + (total_dmg_dealt_ratio * 30.0).round() as u32;
        character.knowledge_xp += kxp;
        character.intelligence_xp += ixp;
        let msg = format!(
            "Você meditou contra sua Sombra Interior, mas não a superou. +{kxp} XP Conhecimento e +{ixp} XP Inteligência."
        );
        (kxp, ixp, msg)
    };

    character.sync_hero_party_member();

    Ok(MeditateOutcome {
        character: character.clone(),
        won,
        mental_level_before,
        mental_level_after: character.mental_level,
        potential_after: character.potential,
        knowledge_xp_gained,
        intelligence_xp_gained,
        unlocked_control_power,
        log_lines: session.log,
        message,
    })
}

pub async fn meditate_character(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<MeditateOutcome, SessionError> {
    check_no_cooldown(db, user_id, "MEDITATE").await?;
    let mut character = load_alive_character(db, user_id).await?;
    let seed = StdRng::from_entropy().gen::<u64>();
    let mut outcome = apply_meditate_character(&mut character, seed)?;
    save_character_cas(db, &mut character).await?;
    db.cooldowns()
        .create_cooldown(user_id, "MEDITATE", Duration::minutes(25))
        .await
        .map_err(SessionError::from_anyhow)?;
    outcome.character = character;
    Ok(outcome)
}

fn random_train_xp(level: u32, rng: &mut impl Rng) -> u32 {
    match level {
        0..=3 => rng.gen_range(50..=70),
        4..=10 => rng.gen_range(20..=45),
        _ => rng.gen_range(10..=30),
    }
}

pub fn apply_train_character(
    character: &mut CharacterModel,
    stat: TrainStat,
) -> Result<TrainOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }
    if character.action_points < 1 {
        return Err(SessionError::InsufficientActionPoints {
            required: 1,
            available: character.action_points,
        });
    }

    let mut rng = StdRng::from_entropy();
    character.action_points -= 1;

    let (xp_gained, levels_gained, message) = match stat {
        TrainStat::Strength => {
            let xp = random_train_xp(character.stats.strength_level, &mut rng);
            character.strength_xp += xp;
            let levels = character.strength_xp / XP_REQUIRED_TO_LEVELUP;
            character.strength_xp %= XP_REQUIRED_TO_LEVELUP;
            character.stats.strength_level += levels;
            let msg = if levels > 0 {
                format!(
                    "💪 Treino de Força concluído: +{xp} XP e +{levels} nível(is) de Força (Nv {})!",
                    character.stats.strength_level
                )
            } else {
                format!("💪 Treino de Força concluído: +{xp} XP!")
            };
            (xp, levels, msg)
        }
        TrainStat::Health => {
            let xp = random_train_xp(character.stats.health_level, &mut rng);
            character.health_xp += xp;
            let levels = character.health_xp / XP_REQUIRED_TO_LEVELUP;
            character.health_xp %= XP_REQUIRED_TO_LEVELUP;
            character.stats.health_level += levels;
            character.stats.resistance.max += (levels * 12) as i32;
            character.stats.resistance.value += (levels * 12) as i32;
            character.stats.vitality.max += (levels * 8) as i32;
            character.stats.vitality.value += (levels * 8) as i32;
            let msg = if levels > 0 {
                format!(
                    "❤️ Treino de Vida concluído: +{xp} XP e +{levels} nível(is) de Vida (Nv {})!",
                    character.stats.health_level
                )
            } else {
                format!("❤️ Treino de Vida concluído: +{xp} XP!")
            };
            (xp, levels, msg)
        }
    };

    character.sync_hero_party_member();

    Ok(TrainOutcome {
        character: character.clone(),
        stat,
        xp_gained,
        levels_gained,
        message,
    })
}

pub async fn train_character(
    db: &EtherisDatabase,
    user_id: &str,
    stat: TrainStat,
) -> Result<TrainOutcome, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_train_character(&mut character, stat)?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_study_character(character: &mut CharacterModel) -> Result<StudyOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }
    if character.action_points < 2 {
        return Err(SessionError::InsufficientActionPoints {
            required: 2,
            available: character.action_points,
        });
    }

    let mut rng = StdRng::from_entropy();
    let initial_intel = character.stats.intelligence_level;
    let xp = random_train_xp(character.stats.intelligence_level, &mut rng);

    character.intelligence_xp += xp;
    let kxp = xp + rng.gen_range(5..=10);
    character.knowledge_xp += kxp;

    let levels_upgraded = character.intelligence_xp / XP_REQUIRED_TO_LEVELUP;
    character.intelligence_xp %= XP_REQUIRED_TO_LEVELUP;

    let knowledge_levels_upgraded = character.knowledge_xp / KNOWLEDGE_XP_REQUIRED_TO_LEVELUP;
    character.knowledge_xp %= KNOWLEDGE_XP_REQUIRED_TO_LEVELUP;
    character.knowledge_points += knowledge_levels_upgraded;

    let ether_upgraded = levels_upgraded * 2;
    character.stats.ether.max += ether_upgraded as i32;
    character.stats.ether.value += ether_upgraded as i32;
    character.stats.intelligence_level += levels_upgraded;

    if character.stats.intelligence_level < 20 && levels_upgraded > 0 {
        character.refill_minutes = character.refill_minutes.saturating_sub(levels_upgraded * 3);
    }

    for threshold in [2, 3, 5, 10, 20, 30, 40, 50, 60, 80] {
        if initial_intel < threshold && character.stats.intelligence_level >= threshold {
            character.max_action_points += 1;
        }
    }

    character.action_points -= 2;

    let mut discovered_skills = Vec::new();
    if knowledge_levels_upgraded > 0 {
        character.insert_flag(CharacterFlag::CanAknowledgeSkill);
        let candidates: Vec<SkillKind> = SkillKind::list()
            .into_iter()
            .filter(|sk| {
                !character
                    .study_skills_cache
                    .iter()
                    .any(|cached| discriminant(cached) == discriminant(sk))
                    && !character.already_knows_skill(sk.clone())
                    && sk.intelligence_requirement() <= character.stats.intelligence_level
            })
            .collect();

        if let Ok(chosen) = candidates.choose_multiple_weighted(&mut rng, 4, |sk| {
            let affinities = sk
                .personalities_affinity()
                .iter()
                .filter(|p| character.personalities.contains(p))
                .count() as f64;
            let cost_weight = (6.0 - (sk.knowledge_cost() as f64).min(5.0)).max(0.5);
            (5.0 + affinities * 2.5) * cost_weight
        }) {
            for sk in chosen {
                if character.study_skills_cache.len() < 4 {
                    character.study_skills_cache.push(sk.clone());
                }
                character.aknowledge_skill(sk.clone());
                discovered_skills.push(sk.clone());
            }
        }
    }

    character.sync_hero_party_member();

    let message = if knowledge_levels_upgraded > 0 {
        format!(
            "📚 Estudo concluído: +{xp} XP Inteligência, +{knowledge_levels_upgraded} pt(s) de Conhecimento."
        )
    } else {
        format!("📚 Estudo concluído: +{xp} XP Inteligência e +{kxp} XP Conhecimento.")
    };

    Ok(StudyOutcome {
        character: character.clone(),
        intelligence_xp_gained: xp,
        intelligence_levels_gained: levels_upgraded,
        knowledge_xp_gained: kxp,
        knowledge_points_gained: knowledge_levels_upgraded,
        discovered_skills,
        message,
    })
}

pub async fn study_character(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<StudyOutcome, SessionError> {
    check_no_cooldown(db, user_id, "STUDY").await?;
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_study_character(&mut character)?;
    save_character_cas(db, &mut character).await?;
    db.cooldowns()
        .create_cooldown(user_id, "STUDY", Duration::minutes(2))
        .await
        .map_err(SessionError::from_anyhow)?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_allocate_points(
    character: &mut CharacterModel,
    item_query: &str,
    quantity: usize,
) -> Result<AllocateOutcome, SessionError> {
    let (inv_item, item) =
        find_character_inventory_item(character, item_query).ok_or_else(|| {
            SessionError::NotFound(format!("Item `{item_query}` não encontrado no inventário."))
        })?;

    if !item.useable_in_battle() && !item.tags.contains(&ItemTag::Crystal) {
        return Err(SessionError::InvalidInput(format!(
            "**{}** não pode ser alocado no inventário de batalha.",
            item.display_name
        )));
    }

    let requested = quantity.max(1).min(inv_item.quantity);
    let qty = if !item.stackable || item.tags.contains(&ItemTag::Crystal) {
        1
    } else {
        requested
    };

    if character.get_battle_inventory_item(&item).is_none()
        && character.battle_inventory.len() >= MAX_BATTLE_ALLOCATIONS
    {
        return Err(SessionError::InvalidInput(format!(
            "Limite de {MAX_BATTLE_ALLOCATIONS} itens diferentes no inventário de batalha atingido."
        )));
    }

    if item.tags.contains(&ItemTag::Crystal)
        && character.battle_inventory.iter().any(|i| {
            items::get_item(&i.identifier).is_some_and(|it| it.tags.contains(&ItemTag::Crystal))
        })
    {
        return Err(SessionError::InvalidInput(
            "Você só pode ter 1 cristal alocado no inventário de batalha.".into(),
        ));
    }

    if let Some(existing) = character.get_battle_inventory_item(&item) {
        if !item.stackable {
            return Err(SessionError::InvalidInput(
                "Item não empilhável já alocado.".into(),
            ));
        }
        if existing.quantity + qty > MAX_BATTLE_ITEM_AMOUNT {
            return Err(SessionError::InvalidInput(format!(
                "Máximo de {MAX_BATTLE_ITEM_AMOUNT}x do mesmo item no inventário de batalha."
            )));
        }
    } else if qty > MAX_BATTLE_ITEM_AMOUNT {
        return Err(SessionError::InvalidInput(format!(
            "Máximo de {MAX_BATTLE_ITEM_AMOUNT}x do mesmo item no inventário de batalha."
        )));
    }

    character.remove_item(item, qty);
    character.add_battle_item(item, qty, Some(inv_item.values));

    Ok(AllocateOutcome {
        character: character.clone(),
        item_id: item.identifier.to_string(),
        display_name: item.display_name.to_string(),
        quantity_allocated: qty,
    })
}

pub async fn allocate_points(
    db: &EtherisDatabase,
    user_id: &str,
    item_query: &str,
    quantity: usize,
) -> Result<AllocateOutcome, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_allocate_points(&mut character, item_query, quantity)?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_deallocate_points(
    character: &mut CharacterModel,
    item_query: &str,
    quantity: Option<usize>,
) -> Result<DeallocateOutcome, SessionError> {
    let (battle_item, item) =
        find_character_battle_item(character, item_query).ok_or_else(|| {
            SessionError::NotFound(format!(
                "Item `{item_query}` não encontrado no inventário de batalha."
            ))
        })?;

    let qty = quantity
        .unwrap_or(battle_item.quantity)
        .max(1)
        .min(battle_item.quantity);

    character.remove_battle_item(item, qty);
    character.add_item(item, qty, Some(battle_item.values));

    Ok(DeallocateOutcome {
        character: character.clone(),
        item_id: item.identifier.to_string(),
        display_name: item.display_name.to_string(),
        quantity_deallocated: qty,
    })
}

pub async fn deallocate_points(
    db: &EtherisDatabase,
    user_id: &str,
    item_query: &str,
    quantity: Option<usize>,
) -> Result<DeallocateOutcome, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_deallocate_points(&mut character, item_query, quantity)?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_learn_skill(
    character: &mut CharacterModel,
    skill_query: &str,
) -> Result<LearnSkillOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }
    if character.action_points < 1 {
        return Err(SessionError::InsufficientActionPoints {
            required: 1,
            available: character.action_points,
        });
    }

    let skill_kind = skill_kind_from_str(skill_query).ok_or_else(|| {
        SessionError::NotFound(format!("Habilidade `{skill_query}` desconhecida."))
    })?;

    let in_learnable = character
        .learnable_skills
        .iter()
        .any(|s| discriminant(s) == discriminant(&skill_kind));
    let in_cache = character
        .study_skills_cache
        .iter()
        .any(|s| discriminant(s) == discriminant(&skill_kind));

    if !in_learnable && !in_cache {
        return Err(SessionError::InvalidInput(format!(
            "A habilidade `{skill_query}` ainda não foi descoberta para aprendizado."
        )));
    }
    if character
        .learned_skills
        .iter()
        .any(|s| discriminant(s) == discriminant(&skill_kind))
        || character
            .skills
            .iter()
            .any(|s| discriminant(s) == discriminant(&skill_kind))
    {
        return Err(SessionError::InvalidInput(
            "Você já aprendeu esta habilidade.".into(),
        ));
    }

    let cost = skill_kind.knowledge_cost();
    if character.knowledge_points < cost {
        return Err(SessionError::InvalidInput(format!(
            "Pontos de conhecimento insuficientes (necessário {cost}, disponível {}).",
            character.knowledge_points
        )));
    }

    character.action_points -= 1;
    character.knowledge_points -= cost;
    character
        .study_skills_cache
        .retain(|s| discriminant(s) != discriminant(&skill_kind));
    character.remove_flag(CharacterFlag::CanAknowledgeSkill);
    character.learn_skill(skill_kind.clone());

    let auto_equipped = character.skills.len() < MAX_EQUIPPED_SKILLS;
    if auto_equipped {
        character.equip_skill(skill_kind.clone());
    }
    character.sync_hero_party_member();

    Ok(LearnSkillOutcome {
        character: character.clone(),
        skill_key: skill_kind_to_key(&skill_kind),
        skill: skill_kind,
        knowledge_cost: cost,
        auto_equipped,
    })
}

pub async fn learn_skill(
    db: &EtherisDatabase,
    user_id: &str,
    skill_query: &str,
) -> Result<LearnSkillOutcome, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_learn_skill(&mut character, skill_query)?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_toggle_equipped_skill(
    character: &mut CharacterModel,
    skill_query: &str,
) -> Result<ToggleSkillOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }

    let skill_kind = skill_kind_from_str(skill_query).ok_or_else(|| {
        SessionError::NotFound(format!("Habilidade `{skill_query}` desconhecida."))
    })?;

    let is_equipped = character
        .skills
        .iter()
        .any(|s| discriminant(s) == discriminant(&skill_kind));

    let equipped = if is_equipped {
        character.unequip_skill(skill_kind.clone());
        false
    } else {
        if !character
            .learned_skills
            .iter()
            .any(|s| discriminant(s) == discriminant(&skill_kind))
        {
            return Err(SessionError::InvalidInput(
                "Você precisa aprender essa habilidade antes de equipá-la.".into(),
            ));
        }
        if character.skills.len() >= MAX_EQUIPPED_SKILLS {
            return Err(SessionError::InvalidInput(format!(
                "Limite de {MAX_EQUIPPED_SKILLS} habilidades equipadas atingido."
            )));
        }
        character.equip_skill(skill_kind.clone());
        true
    };

    character.sync_hero_party_member();

    Ok(ToggleSkillOutcome {
        character: character.clone(),
        skill_key: skill_kind_to_key(&skill_kind),
        skill: skill_kind,
        equipped,
    })
}

pub async fn toggle_equipped_skill(
    db: &EtherisDatabase,
    user_id: &str,
    skill_query: &str,
) -> Result<ToggleSkillOutcome, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_toggle_equipped_skill(&mut character, skill_query)?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_toggle_blessing(
    character: &mut CharacterModel,
    blessing_query: &str,
) -> Result<ToggleBlessingOutcome, SessionError> {
    let blessing = EtherBlessingKind::from_str_flexible(blessing_query).ok_or_else(|| {
        SessionError::NotFound(format!("Bênção Etérea `{blessing_query}` desconhecida."))
    })?;
    let active = toggle_character_blessing(character, blessing)
        .map_err(|e| SessionError::InvalidInput(e.to_string()))?;
    Ok(ToggleBlessingOutcome {
        character: character.clone(),
        blessing,
        active,
    })
}

pub async fn toggle_blessing(
    db: &EtherisDatabase,
    user_id: &str,
    blessing_query: &str,
) -> Result<ToggleBlessingOutcome, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_toggle_blessing(&mut character, blessing_query)?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_claim_daily(character: &mut CharacterModel) -> DailyOutcome {
    character.action_points = character.max_action_points;
    character.stats.resistance.value = character.stats.resistance.max;
    character.stats.vitality.value = character.stats.vitality.max;
    character.stats.ether.value = character.stats.ether.max;
    let revived = etheris_core::revive_incapacitated_members(&mut character.party, 1.0);
    for member in &mut character.party.members {
        if member.status == PartyMemberStatus::Ready {
            member.resistance.value = member.resistance.max;
            member.vitality.value = member.vitality.max;
            member.ether.value = member.ether.max;
        }
    }
    character.sync_hero_party_member();
    DailyOutcome {
        character: character.clone(),
        revived_members: revived,
    }
}

pub async fn claim_daily(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<DailyOutcome, SessionError> {
    check_no_cooldown(db, user_id, "DAILY").await?;
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_claim_daily(&mut character);
    save_character_cas(db, &mut character).await?;
    db.cooldowns()
        .create_cooldown(user_id, "DAILY", Duration::hours(12))
        .await
        .map_err(SessionError::from_anyhow)?;
    outcome.character = character;
    Ok(outcome)
}

// --- 2. Grid Exploration & Dungeons ---

pub fn apply_ensure_grid_session(character: &mut CharacterModel) -> (ActiveGridSession, bool) {
    let expected_mode = if let Some(run) = &character.active_dungeon {
        GridSessionMode::Dungeon(run.dungeon_id.clone())
    } else {
        GridSessionMode::Region(world_region_to_core(character.region))
    };

    let needs_reset = character
        .active_grid
        .as_ref()
        .is_none_or(|g| g.mode != expected_mode);

    if needs_reset {
        let session = default_grid_for_character(character);
        character.active_grid = Some(session.clone());
        (session, true)
    } else {
        (
            character
                .active_grid
                .clone()
                .expect("checked is_some above"),
            false,
        )
    }
}

pub async fn ensure_grid_session(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<CharacterModel, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let (_, changed) = apply_ensure_grid_session(&mut character);
    if changed {
        save_character_cas(db, &mut character).await?;
    }
    Ok(character)
}

struct ProcessedGridEvents {
    triggered_enemy_ids: Vec<String>,
    is_boss_lair: bool,
    dungeon_entrance: Option<String>,
    reached_exit: bool,
    hero_died: bool,
    death_report: Option<DeathInheritanceReport>,
    messages: Vec<String>,
}

fn account_snapshot_for_character(
    character: &CharacterModel,
    state: &AccountState,
) -> AccountModel {
    AccountModel {
        id: character.account_id.unwrap_or_default(),
        user_id: character.user_id.clone(),
        state: state.clone(),
        version: 0,
    }
}

fn process_grid_events(
    character: &mut CharacterModel,
    account: &mut AccountState,
    events: &[GridStepEvent],
    now: DateTime<Utc>,
) -> ProcessedGridEvents {
    let mut triggered_enemy_ids = Vec::new();
    let mut is_boss_lair = false;
    let mut dungeon_entrance = None;
    let mut reached_exit = false;
    let mut hero_died = false;
    let mut death_report = None;
    let mut messages = Vec::new();

    for ev in events {
        match ev {
            GridStepEvent::BlockedWall => {
                messages.push("Você encontrou uma parede e não pode avançar.".into());
            }
            GridStepEvent::OpenedChest { orbs, items, .. } => {
                if *orbs > 0 {
                    character.add_orbs(*orbs);
                }
                let mut loot_labels = Vec::new();
                for (item_id, qty) in items {
                    if *qty > 0 {
                        if let Some(item) = items::get_item(item_id) {
                            character.add_item(item, *qty, None);
                            loot_labels.push(format!("{}x {}", qty, item.display_name));
                        }
                    }
                }
                messages.push(format!(
                    "Baú aberto! +{} ◎{}",
                    orbs,
                    if loot_labels.is_empty() {
                        String::new()
                    } else {
                        format!(" e {}", loot_labels.join(", "))
                    }
                ));
            }
            GridStepEvent::RestedAtCampfire { label, .. } => {
                character.stats.resistance.value = character.stats.resistance.max;
                let eth_gain = (character.stats.ether.max / 2).max(10);
                character.add_ether(eth_gain);
                let revived =
                    etheris_core::revive_incapacitated_members(&mut character.party, 0.75);
                for member in &mut character.party.members {
                    if member.status == PartyMemberStatus::Ready {
                        member.resistance.value = member.resistance.max;
                    }
                }
                character.sync_hero_party_member();
                messages.push(format!(
                    "Descansou em {label}: Resistência restaurada, +{eth_gain} Éter ({revived} aliado(s) reanimado(s))."
                ));
            }
            GridStepEvent::TriggeredTrap { damage, .. } => {
                character.take_damage(*damage);
                if let Some(death_info) = character.check_for_death() {
                    hero_died = true;
                    character.alive = false;
                    character.death_info = Some(death_info);
                    let unlocked: Vec<String> = character
                        .inventory
                        .iter()
                        .filter(|i| i.identifier == "recipe_book")
                        .flat_map(|i| i.values.recipes())
                        .collect();
                    let summary =
                        character.to_party_echo_summary("Armadilha mortal na exploração".into());
                    death_report = Some(record_character_death(account, summary, &unlocked));
                    messages.push(format!(
                        "💀 Armadilha ativada (-{damage} de dano)! A Vitalidade do Herói zerou."
                    ));
                } else {
                    character.sync_hero_party_member();
                    messages.push(format!(
                        "⚠️ Armadilha ativada! Você sofreu {damage} de dano."
                    ));
                }
            }
            GridStepEvent::TriggeredEncounter {
                label, enemy_ids, ..
            } => {
                triggered_enemy_ids.extend(enemy_ids.iter().cloned());
                messages.push(format!("⚔️ Emboscada encontrada: {label}!"));
            }
            GridStepEvent::EnteredBossLair {
                label, enemy_ids, ..
            } => {
                is_boss_lair = true;
                triggered_enemy_ids.extend(enemy_ids.iter().cloned());
                messages.push(format!("👑 Covil do Boss alcançado: {label}!"));
            }
            GridStepEvent::ReachedDungeonEntrance {
                dungeon_id, label, ..
            } => {
                dungeon_entrance = Some(dungeon_id.clone());
                messages.push(format!("🏰 Entrada encontrada: {label}."));
            }
            GridStepEvent::ReachedExit => {
                reached_exit = true;
                messages.push("🚪 Você alcançou a saída desta área.".into());
            }
            GridStepEvent::StartedDialogue { npc_name, .. } => {
                messages.push(format!("💬 Conversando com {npc_name}."));
            }
            GridStepEvent::Moved { .. }
            | GridStepEvent::Turned { .. }
            | GridStepEvent::DiscoveredTiles(_) => {}
        }
    }

    let _ = now;
    ProcessedGridEvents {
        triggered_enemy_ids,
        is_boss_lair,
        dungeon_entrance,
        reached_exit,
        hero_died,
        death_report,
        messages,
    }
}

pub fn apply_step_grid(
    character: &mut CharacterModel,
    account: &mut AccountState,
    cmd: GridMoveCommand,
    now: DateTime<Utc>,
) -> Result<GridStepOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }

    apply_ensure_grid_session(character);
    let step = {
        let grid = character
            .active_grid
            .as_mut()
            .ok_or(SessionError::NoActiveGrid)?;
        etheris_core::step_grid_session(grid, cmd)
    };

    let processed = process_grid_events(character, account, &step.events, now);

    Ok(GridStepOutcome {
        character: character.clone(),
        account: account_snapshot_for_character(character, account),
        step,
        triggered_enemy_ids: processed.triggered_enemy_ids,
        is_boss_lair: processed.is_boss_lair,
        dungeon_entrance: processed.dungeon_entrance,
        reached_exit: processed.reached_exit,
        hero_died: processed.hero_died,
        death_report: processed.death_report,
        messages: processed.messages,
    })
}

pub async fn step_grid(
    db: &EtherisDatabase,
    user_id: &str,
    cmd: GridMoveCommand,
) -> Result<GridStepOutcome, SessionError> {
    let (mut character, mut account) = load_alive_character_and_account(db, user_id).await?;
    let acc_before = account.state.clone();
    let mut outcome = apply_step_grid(&mut character, &mut account.state, cmd, Utc::now())?;
    let acc_dirty = account.state != acc_before;
    save_character_and_account_cas(db, &mut character, &mut account, acc_dirty).await?;
    outcome.character = character;
    outcome.account = account;
    Ok(outcome)
}

pub fn apply_interact_grid(
    character: &mut CharacterModel,
    account: &mut AccountState,
    now: DateTime<Utc>,
) -> Result<GridStepOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }
    apply_ensure_grid_session(character);

    let mut events = Vec::new();
    let (px, py, facing) = {
        let grid = character
            .active_grid
            .as_ref()
            .ok_or(SessionError::NoActiveGrid)?;
        (grid.player_x, grid.player_y, grid.facing)
    };

    let (dx, dy) = facing.delta();
    let front_coords = {
        let nx = px as i32 + dx;
        let ny = py as i32 + dy;
        (nx >= 0 && ny >= 0).then_some((nx as u8, ny as u8))
    };

    {
        let grid = character
            .active_grid
            .as_mut()
            .ok_or(SessionError::NoActiveGrid)?;

        let poi_opt = grid
            .poi_at(px, py)
            .cloned()
            .or_else(|| front_coords.and_then(|(fx, fy)| grid.poi_at(fx, fy).cloned()));

        if let Some(poi) = poi_opt {
            let consumed = grid.is_poi_consumed(&poi.id);
            match poi.kind {
                etheris_core::GridTileKind::Chest if !consumed => {
                    grid.triggered_poi_ids.push(poi.id.clone());
                    events.push(GridStepEvent::OpenedChest {
                        poi_id: poi.id,
                        orbs: poi.loot_orbs,
                        items: poi.loot_items,
                    });
                }
                etheris_core::GridTileKind::Campfire => {
                    events.push(GridStepEvent::RestedAtCampfire {
                        poi_id: poi.id,
                        label: poi.label,
                    });
                }
                etheris_core::GridTileKind::Npc => {
                    if let Some(root) = poi.dialogue_nodes.first() {
                        let npc_id = poi.npc_id.clone().unwrap_or_else(|| poi.id.clone());
                        grid.active_dialogue = Some(etheris_core::ActiveDialogueState {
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
                etheris_core::GridTileKind::Encounter if !consumed => {
                    grid.triggered_poi_ids.push(poi.id.clone());
                    events.push(GridStepEvent::TriggeredEncounter {
                        poi_id: poi.id,
                        label: poi.label,
                        enemy_ids: poi.enemy_ids,
                    });
                }
                etheris_core::GridTileKind::BossLair if !consumed => {
                    grid.triggered_poi_ids.push(poi.id.clone());
                    events.push(GridStepEvent::EnteredBossLair {
                        poi_id: poi.id,
                        label: poi.label,
                        enemy_ids: poi.enemy_ids,
                    });
                }
                etheris_core::GridTileKind::DungeonEntrance => {
                    if let Some(dungeon_id) = poi.dungeon_id {
                        events.push(GridStepEvent::ReachedDungeonEntrance {
                            dungeon_id,
                            label: poi.label,
                        });
                    }
                }
                etheris_core::GridTileKind::Exit => {
                    events.push(GridStepEvent::ReachedExit);
                }
                _ => {}
            }
        }
    }

    let mut processed = process_grid_events(character, account, &events, now);

    if processed.messages.is_empty() {
        processed
            .messages
            .push("Nada de especial para interagir aqui.".into());
    }

    let step = GridStepResult {
        moved: false,
        turned: false,
        player_x: px,
        player_y: py,
        facing,
        events,
    };

    Ok(GridStepOutcome {
        character: character.clone(),
        account: account_snapshot_for_character(character, account),
        step,
        triggered_enemy_ids: processed.triggered_enemy_ids,
        is_boss_lair: processed.is_boss_lair,
        dungeon_entrance: processed.dungeon_entrance,
        reached_exit: processed.reached_exit,
        hero_died: processed.hero_died,
        death_report: processed.death_report,
        messages: processed.messages,
    })
}

pub async fn interact_grid(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<GridStepOutcome, SessionError> {
    let (mut character, mut account) = load_alive_character_and_account(db, user_id).await?;
    let acc_before = account.state.clone();
    let mut outcome = apply_interact_grid(&mut character, &mut account.state, Utc::now())?;
    let acc_dirty = account.state != acc_before;
    save_character_and_account_cas(db, &mut character, &mut account, acc_dirty).await?;
    outcome.character = character;
    outcome.account = account;
    Ok(outcome)
}

pub fn apply_choose_dialogue(
    character: &mut CharacterModel,
    account: &mut AccountState,
    choice_id: &str,
    now: DateTime<Utc>,
) -> Result<DialogueOutcome, SessionError> {
    let grid = character
        .active_grid
        .as_mut()
        .ok_or(SessionError::NoActiveGrid)?;

    let outcome = resolve_dialogue_choice(grid, choice_id).ok_or_else(|| {
        SessionError::NotFound(format!("Opção de diálogo `{choice_id}` indisponível."))
    })?;

    let mut messages = Vec::new();
    if let Some((faction, delta)) = outcome.faction_delta {
        let rep = adjust_faction_reputation(account, faction, delta, true);
        messages.push(format!(
            "Reputação com {} {}: {:+} pts ({}).",
            faction.emoji(),
            faction.display_name(),
            delta,
            rep.after_rank.display_name()
        ));
    }
    if let Some((ref quest_id, ref flag)) = outcome.quest_flag {
        let updates = on_character_quest_event_flag(character, account, quest_id, flag, now);
        for upd in updates {
            if let Some(ref rep) = upd.completed {
                messages.push(format!(
                    "Quest concluída: {} {}!",
                    rep.quest_emoji, rep.quest_title
                ));
            }
        }
    }
    if outcome.heal_party {
        character.stats.resistance.value = character.stats.resistance.max;
        character.stats.vitality.value = character.stats.vitality.max;
        character.stats.ether.value = character.stats.ether.max;
        let revived = etheris_core::revive_incapacitated_members(&mut character.party, 1.0);
        for m in &mut character.party.members {
            if m.status == PartyMemberStatus::Ready {
                m.resistance.value = m.resistance.max;
                m.vitality.value = m.vitality.max;
                m.ether.value = m.ether.max;
            }
        }
        character.sync_hero_party_member();
        messages.push(format!(
            "Grupo restaurado ({revived} aliado(s) reanimado(s))."
        ));
    }
    if outcome.grant_orbs > 0 {
        character.add_orbs(outcome.grant_orbs);
        messages.push(format!("Recebeu +{} ◎.", outcome.grant_orbs));
    }

    Ok(DialogueOutcome {
        character: character.clone(),
        account: account_snapshot_for_character(character, account),
        outcome,
        messages,
    })
}

pub async fn choose_dialogue(
    db: &EtherisDatabase,
    user_id: &str,
    choice_id: &str,
) -> Result<DialogueOutcome, SessionError> {
    let (mut character, mut account) = load_alive_character_and_account(db, user_id).await?;
    let acc_before = account.state.clone();
    let mut outcome =
        apply_choose_dialogue(&mut character, &mut account.state, choice_id, Utc::now())?;
    let acc_dirty = account.state != acc_before;
    save_character_and_account_cas(db, &mut character, &mut account, acc_dirty).await?;
    outcome.character = character;
    outcome.account = account;
    Ok(outcome)
}

pub fn apply_camp_grid(character: &mut CharacterModel) -> Result<CampOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }

    let on_campfire = character.active_grid.as_ref().is_some_and(|g| {
        g.poi_at(g.player_x, g.player_y)
            .is_some_and(|p| p.kind == etheris_core::GridTileKind::Campfire)
    });

    let mut provisions_spent = 0;
    let mut used_camp_ration = false;
    if !on_campfire {
        if character.provisions > 0 {
            character.provisions -= 1;
            provisions_spent = 1;
        } else if character.has_item(&items::consumable::CAMP_RATION, 1) {
            character.remove_item(items::consumable::CAMP_RATION, 1);
            used_camp_ration = true;
        } else {
            return Err(SessionError::InsufficientProvisions);
        }
    }

    character.stats.resistance.value = character.stats.resistance.max;
    let vit_heal = ((character.stats.vitality.max as f64) * 0.35)
        .round()
        .max(5.0) as i32;
    character.stats.vitality.value =
        (character.stats.vitality.value + vit_heal).min(character.stats.vitality.max);
    character.stats.ether.value = character.stats.ether.max;

    let revived = etheris_core::revive_incapacitated_members(&mut character.party, 1.0);
    for member in &mut character.party.members {
        if member.status == PartyMemberStatus::Ready {
            member.resistance.value = member.resistance.max;
            member.vitality.value = (member.vitality.value + vit_heal).min(member.vitality.max);
            member.ether.value = member.ether.max;
        }
    }
    character.sync_hero_party_member();

    let msg = if on_campfire {
        format!(
            "🔥 Acampamento gratuito na fogueira! Grupo curado ({revived} aliado(s) reanimado(s))."
        )
    } else if used_camp_ration {
        format!("🏕️ Ração de Campanha consumida! Grupo curado ({revived} aliado(s) reanimado(s)).")
    } else {
        format!("🏕️ 1 Provisão consumida! Grupo curado ({revived} aliado(s) reanimado(s)).")
    };

    Ok(CampOutcome {
        character: character.clone(),
        provisions_spent,
        used_camp_ration,
        free_campfire: on_campfire,
        revived_members: revived,
        message: msg,
    })
}

pub async fn camp_grid(db: &EtherisDatabase, user_id: &str) -> Result<CampOutcome, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_camp_grid(&mut character)?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_wait_grid(character: &mut CharacterModel) -> Result<WaitOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }

    let res_gain = ((character.stats.resistance.max as f64) * 0.15)
        .round()
        .max(5.0) as i32;
    let eth_gain = ((character.stats.ether.max as f64) * 0.25).round().max(4.0) as i32;

    let res_before = character.stats.resistance.value;
    character.stats.resistance.value = (res_before + res_gain).min(character.stats.resistance.max);
    let resistance_recovered = character.stats.resistance.value - res_before;

    let eth_before = character.stats.ether.value;
    character.add_ether(eth_gain);
    let ether_recovered = character.stats.ether.value - eth_before;

    for member in &mut character.party.members {
        if member.status == PartyMemberStatus::Ready {
            member.resistance.add(res_gain);
            member.ether.add(eth_gain);
        }
    }
    character.sync_hero_party_member();

    Ok(WaitOutcome {
        character: character.clone(),
        resistance_recovered,
        ether_recovered,
        message: format!(
            "⏳ Tempo aguardado: +{resistance_recovered} Resistência e +{ether_recovered} Éter."
        ),
    })
}

pub async fn wait_grid(db: &EtherisDatabase, user_id: &str) -> Result<WaitOutcome, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_wait_grid(&mut character)?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_travel_to_region(
    character: &mut CharacterModel,
    account: &mut AccountState,
    target_region: WorldRegion,
    now: DateTime<Utc>,
) -> Result<TravelOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }
    if character.active_dungeon.is_some() {
        return Err(SessionError::InvalidInput(
            "Abandone ou conclua a dungeon ativa antes de viajar para outra região.".into(),
        ));
    }
    if character.region == target_region {
        return Err(SessionError::InvalidInput(format!(
            "Você já está em {target_region}."
        )));
    }

    if character.action_points < TRAVEL_AP_COST {
        return Err(SessionError::InsufficientActionPoints {
            required: TRAVEL_AP_COST,
            available: character.action_points,
        });
    }

    let price = if character.visited_regions.contains(&target_region) {
        target_region.data().after_travel_price
    } else {
        target_region.data().first_travel_price
    };

    if character.orbs < price {
        return Err(SessionError::InsufficientOrbs {
            required: price,
            available: character.orbs,
        });
    }

    let from_region = character.region;
    character.action_points -= TRAVEL_AP_COST;
    character.remove_orbs(price);

    let mut idle_note = None;
    if character.active_idle.is_some() {
        let new_core = world_region_to_core(target_region);
        if let Ok(report) = settle_character_idle(
            character,
            account,
            now,
            IdleSettleMode::RegionChanged {
                new_region: new_core,
            },
        ) {
            idle_note = Some(format!(
                "Idle '{}' resgatado ({} ciclo(s), +{} XP).",
                report.action_name, report.cycles_completed, report.xp_gained
            ));
        }
    }

    character.visited_regions.insert(target_region);
    character.travel_to(target_region);
    character.active_grid = Some(default_grid_for_character(character));

    let quest_updates = on_character_region_visited(character, account, target_region, now);

    Ok(TravelOutcome {
        character: character.clone(),
        account: account_snapshot_for_character(character, account),
        from_region,
        to_region: target_region,
        price_paid: price,
        quest_updates,
        idle_note,
    })
}

pub async fn travel_to_region(
    db: &EtherisDatabase,
    user_id: &str,
    target_region: WorldRegion,
) -> Result<TravelOutcome, SessionError> {
    let (mut character, mut account) = load_alive_character_and_account(db, user_id).await?;
    let acc_before = account.state.clone();
    let mut outcome = apply_travel_to_region(
        &mut character,
        &mut account.state,
        target_region,
        Utc::now(),
    )?;
    let acc_dirty = account.state != acc_before;
    save_character_and_account_cas(db, &mut character, &mut account, acc_dirty).await?;
    outcome.character = character;
    outcome.account = account;
    Ok(outcome)
}

pub fn apply_start_dungeon_grid(
    character: &mut CharacterModel,
    dungeon_id: &str,
    now: DateTime<Utc>,
) -> Result<StartDungeonGridOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }
    let run = start_character_dungeon(character, dungeon_id, now)?;
    let grid =
        start_grid_session(GridSessionMode::Dungeon(run.dungeon_id.clone())).ok_or_else(|| {
            SessionError::NotFound(format!("Grid da dungeon `{dungeon_id}` indisponível."))
        })?;
    character.active_grid = Some(grid.clone());

    Ok(StartDungeonGridOutcome {
        character: character.clone(),
        run,
        grid,
    })
}

pub async fn start_dungeon_grid(
    db: &EtherisDatabase,
    user_id: &str,
    dungeon_id: &str,
) -> Result<StartDungeonGridOutcome, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_start_dungeon_grid(&mut character, dungeon_id, Utc::now())?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_abandon_dungeon_grid(
    character: &mut CharacterModel,
) -> Result<AbandonDungeonGridOutcome, SessionError> {
    let abandoned = abandon_character_dungeon(character)?;
    if let Some(battle) = &character.active_battle {
        if matches!(battle.kind, BattleSessionKind::DungeonWave { .. }) {
            character.active_battle = None;
        }
    }
    let grid = default_grid_for_character(character);
    character.active_grid = Some(grid.clone());

    Ok(AbandonDungeonGridOutcome {
        character: character.clone(),
        abandoned,
        grid,
    })
}

pub async fn abandon_dungeon_grid(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<AbandonDungeonGridOutcome, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_abandon_dungeon_grid(&mut character)?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

// --- 3. Unified Combat 2.0 ---

pub fn build_allies_snapshots_from_character(
    character: &CharacterModel,
) -> Vec<BattleFighterSnapshot> {
    let loadout = crate::equipment_service::effective_character_loadout(character);
    let gear = loadout.total_stats();
    let passives = loadout.active_relic_passives();
    let anomaly_protections = loadout.anomaly_protections();
    let snap = build_player_combat_snapshot(character);

    let mut party_members = character.party.members.clone();
    if !party_members
        .iter()
        .any(|m| matches!(m.origin, PartyMemberOrigin::Hero))
    {
        party_members.insert(0, character.to_hero_party_member());
    }

    party_members
        .iter()
        .map(|member| {
            let sprite_key = member
                .portrait_key
                .clone()
                .unwrap_or_else(|| "hero".to_string());
            let mut fighter = BattleFighterSnapshot::from_party_member(member, sprite_key);
            if fighter.is_hero() {
                fighter.damage_reduction_pct = gear.damage_reduction_pct;
                fighter.crit_chance_pct = snap.crit_chance_pct;
                fighter.accuracy_bonus = gear.accuracy_bonus;
                fighter.blessings = character.active_blessings.active.clone();
                fighter.anomaly_protections = anomaly_protections.clone();
                fighter.relic_passives = passives.clone();
            }
            fighter
        })
        .collect()
}

pub fn apply_start_pve_battle(
    character: &mut CharacterModel,
    kind: BattleSessionKind,
    has_consequences: bool,
    seed: u64,
    anomalies: Vec<BattleAnomaly>,
    enemies: Vec<BattleFighterSnapshot>,
) -> Result<ActiveBattleSession, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }
    if enemies.is_empty() {
        return Err(SessionError::InvalidInput(
            "Nenhum inimigo especificado para iniciar o combate.".into(),
        ));
    }

    character.sync_hero_party_member();
    let allies = build_allies_snapshots_from_character(character);
    let session_id = format!("pve_{}", ObjectId::new().to_hex());
    let session = ActiveBattleSession::new(
        session_id,
        kind,
        has_consequences,
        seed,
        anomalies,
        allies,
        enemies,
    );
    character.active_battle = Some(session.clone());
    Ok(session)
}

pub async fn start_pve_battle(
    db: &EtherisDatabase,
    user_id: &str,
    kind: BattleSessionKind,
    has_consequences: bool,
    seed: u64,
    anomalies: Vec<BattleAnomaly>,
    enemies: Vec<BattleFighterSnapshot>,
) -> Result<ActiveBattleSession, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let session = apply_start_pve_battle(
        &mut character,
        kind,
        has_consequences,
        seed,
        anomalies,
        enemies,
    )?;
    save_character_cas(db, &mut character).await?;
    Ok(session)
}

pub fn apply_settle_finished_battle(
    character: &mut CharacterModel,
    account: &mut AccountState,
    now: DateTime<Utc>,
) -> Result<BattleSettlementOutcome, SessionError> {
    let battle = character
        .active_battle
        .take()
        .ok_or(SessionError::NoActiveBattle)?;

    let mut messages = Vec::new();
    let active_style = character.active_combat_style();
    let mut style_level_before = character.combat_styles.level(active_style);
    let mut style_level_after = style_level_before;

    match battle.status {
        BattleSessionStatus::Ongoing | BattleSessionStatus::AwaitingRiskLifeChoice => {
            character.active_battle = Some(battle);
            return Err(SessionError::BattleNotFinished);
        }
        BattleSessionStatus::Fled => {
            sync_battle_allies_to_character(character, &battle);
            messages.push("🏃 Você recuou da batalha em segurança.".into());
            return Ok(BattleSettlementOutcome {
                status: BattleSessionStatus::Fled,
                orbs_gained: 0,
                xp_gained: 0,
                style_used: active_style,
                style_level_before,
                style_level_after,
                items_gained: vec![],
                relics_gained: vec![],
                dungeon_chest: None,
                newly_unlocked_autofarm: vec![],
                quest_updates: vec![],
                death_report: None,
                messages,
            });
        }
        BattleSessionStatus::DefeatHeroPermadeath => {
            sync_battle_allies_to_character(character, &battle);
            let mut death_report = None;
            if battle.has_consequences {
                let killer_name = battle
                    .enemies
                    .iter()
                    .find(|e| e.is_alive_and_ready())
                    .or_else(|| battle.enemies.first())
                    .map(|e| e.name.clone())
                    .unwrap_or_else(|| "Inimigo desconhecido".into());

                character.alive = false;
                character.stats.vitality.value = 0;
                character.stats.resistance.value = 0;
                character.death_info = Some(DeathInfo {
                    cause: DeathCause::KilledBy(killer_name.clone()),
                    date: DatabaseDateTime(now),
                });
                character.active_dungeon = None;

                let unlocked: Vec<String> = character
                    .inventory
                    .iter()
                    .filter(|i| i.identifier == "recipe_book")
                    .flat_map(|i| i.values.recipes())
                    .collect();
                let summary =
                    character.to_party_echo_summary(format!("Morto(a) por {killer_name}"));
                let report = record_character_death(account, summary, &unlocked);
                messages.push(format!(
                    "💀 Permadeath! {} caiu diante de {}. +{} pts de Linhagem.",
                    character.name, killer_name, report.points_awarded
                ));
                death_report = Some(report);
            } else {
                character.stats.vitality.value = character.stats.vitality.max.clamp(1, 10);
                character.stats.resistance.value = character.stats.resistance.max.clamp(1, 25);
                character.sync_hero_party_member();
                messages
                    .push("Você foi nocauteado em um combate sem consequências mortais.".into());
            }

            return Ok(BattleSettlementOutcome {
                status: BattleSessionStatus::DefeatHeroPermadeath,
                orbs_gained: 0,
                xp_gained: 0,
                style_used: active_style,
                style_level_before,
                style_level_after,
                items_gained: vec![],
                relics_gained: vec![],
                dungeon_chest: None,
                newly_unlocked_autofarm: vec![],
                quest_updates: vec![],
                death_report,
                messages,
            });
        }
        BattleSessionStatus::Victory => {}
    }

    // Victory settlement
    sync_battle_allies_to_character(character, &battle);
    ensure_legacy_tags_migrated(character, now);

    let ending_bonuses = compute_ending_lineage_bonuses(&account.unlocked_endings);
    let orbs_gained = ((battle.reward_summary.orbs as f64)
        * (1.0 + ending_bonuses.orb_reward_bonus))
        .round() as i64;
    let xp_gained = battle.reward_summary.xp;

    if orbs_gained > 0 {
        character.add_orbs(orbs_gained);
    }
    if xp_gained > 0 {
        character.health_xp += xp_gained.div_ceil(3);
        character.intelligence_xp += xp_gained.div_ceil(3);
        character.knowledge_xp += (xp_gained + 2) / 5;
        character.strength_xp += xp_gained.div_ceil(3);
        let (sb, sa) = character
            .combat_styles
            .add_xp(active_style, (xp_gained.max(15)) as u64);
        style_level_before = sb;
        style_level_after = sa;
    }

    let mut items_gained = Vec::new();
    for (item_id, qty) in &battle.reward_summary.items {
        if *qty > 0 {
            if let Some(item) = items::get_item(item_id) {
                character.add_item(item, *qty, None);
                items_gained.push((item_id.clone(), *qty));
            }
        }
    }

    let dropped_ids: Vec<String> = items_gained.iter().map(|(id, _)| id.clone()).collect();
    let mut newly_unlocked_autofarm = Vec::new();
    let mut quest_updates = Vec::new();
    let mut relics_gained = Vec::new();
    let mut rng = StdRng::from_entropy();

    for eid in &battle.reward_summary.enemy_ids_defeated {
        let rep = record_bestiary_victory(account, eid, now, &dropped_ids, true);
        if rep.newly_unlocked_autofarm {
            newly_unlocked_autofarm.push(eid.clone());
        }
        if let Some(slayer_rep) = record_character_slayer_kill(character, account, eid) {
            messages.push(format!(
                "🎯 Contrato Slayer concluído ({})! +{} 🪙.",
                slayer_rep.enemy_name,
                slayer_rep
                    .coins_awarded
                    .saturating_add(slayer_rep.streak_bonus_coins)
            ));
        }
        quest_updates.extend(on_character_enemy_defeated(character, account, eid, now));
    }

    if let Some(boss_key) = &battle.reward_summary.boss_defeated {
        let is_first_kill = if let Some(bk) = key_to_boss_kind(boss_key) {
            character.defeated_bosses.insert(bk)
        } else {
            !account.bestiary.get(boss_key).is_some_and(|e| e.kills > 1)
        };
        if is_first_kill || rng.gen_bool(0.25) {
            if let Some(relic) = create_boss_relic(boss_key, ObjectId::new().to_hex()) {
                account.event_log.push(
                    EventLogKind::Relic,
                    format!(
                        "Relíquia '{}' ({}) obtida ao derrotar {}.",
                        relic.display_name, relic.rarity, boss_key
                    ),
                );
                messages.push(format!("🌟 Relíquia obtida: {}!", relic.display_name));
                character.relic_bag.push(relic.clone());
                relics_gained.push(relic);
            }
        }
        quest_updates.extend(on_character_boss_defeated(
            character, account, boss_key, now,
        ));
    }

    let mut dungeon_chest = None;
    if let BattleSessionKind::DungeonWave {
        dungeon_id,
        wave_index,
        total_waves,
    } = &battle.kind
    {
        if wave_index + 1 >= *total_waves {
            let chest = claim_dungeon_chest(character, account, dungeon_id, now)?;
            quest_updates.extend(on_character_dungeon_cleared(
                character, account, dungeon_id, now,
            ));
            if let Some(ref relic) = chest.relic_obtained {
                relics_gained.push(relic.clone());
            }
            messages.push(format!(
                "🏰 Dungeon '{}' concluída! Baú concedeu +{} ◎.",
                chest.dungeon_name, chest.orbs_gained
            ));
            dungeon_chest = Some(chest);
            character.active_grid = Some(default_grid_for_character(character));
        } else if let Some(run) = character.active_dungeon.as_mut() {
            run.current_wave = wave_index + 1;
            run.rest_used_on_wave = false;
        }
    }

    character.sync_hero_party_member();
    messages.insert(
        0,
        format!("✨ Vitória! +{orbs_gained} ◎ e +{xp_gained} XP."),
    );

    Ok(BattleSettlementOutcome {
        status: BattleSessionStatus::Victory,
        orbs_gained,
        xp_gained,
        style_used: active_style,
        style_level_before,
        style_level_after,
        items_gained,
        relics_gained,
        dungeon_chest,
        newly_unlocked_autofarm,
        quest_updates,
        death_report: None,
        messages,
    })
}

pub async fn settle_finished_battle(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<BattleSettlementOutcome, SessionError> {
    let (mut character, mut account) = load_alive_character_and_account(db, user_id).await?;
    let acc_before = account.state.clone();
    let outcome = apply_settle_finished_battle(&mut character, &mut account.state, Utc::now())?;
    let acc_dirty = account.state != acc_before;
    save_character_and_account_cas(db, &mut character, &mut account, acc_dirty).await?;
    Ok(outcome)
}

pub fn apply_execute_battle_action(
    character: &mut CharacterModel,
    account: &mut AccountState,
    action: BattleTurnAction,
    now: DateTime<Utc>,
) -> Result<BattleActionOutcome, SessionError> {
    let mut battle = character
        .active_battle
        .clone()
        .ok_or(SessionError::NoActiveBattle)?;

    let item_to_consume: Option<(Item, bool)> =
        if let BattleTurnAction::UseItem { item_id, .. } = &action {
            if let Some((_, item)) = find_character_battle_item(character, item_id) {
                Some((item, true))
            } else if let Some((_, item)) = find_character_inventory_item(character, item_id) {
                Some((item, false))
            } else {
                return Err(SessionError::InvalidInput(format!(
                    "Consumível `{item_id}` não disponível no inventário."
                )));
            }
        } else {
            None
        };

    let turn_result = resolve_battle_turn(&mut battle, action)?;

    if let Some((item, from_battle_inv)) = item_to_consume {
        if from_battle_inv {
            character.remove_battle_item(item, 1);
        } else {
            character.remove_item(item, 1);
        }
    }

    sync_battle_allies_to_character(character, &battle);
    character.active_battle = Some(battle);

    let settlement = if matches!(
        turn_result.status,
        BattleSessionStatus::Victory
            | BattleSessionStatus::DefeatHeroPermadeath
            | BattleSessionStatus::Fled
    ) {
        Some(apply_settle_finished_battle(character, account, now)?)
    } else {
        None
    };

    Ok(BattleActionOutcome {
        character: character.clone(),
        account: account_snapshot_for_character(character, account),
        turn_result,
        settlement,
    })
}

pub async fn execute_battle_action(
    db: &EtherisDatabase,
    user_id: &str,
    action: BattleTurnAction,
) -> Result<BattleActionOutcome, SessionError> {
    let (mut character, mut account) = load_alive_character_and_account(db, user_id).await?;
    let acc_before = account.state.clone();
    let mut outcome =
        apply_execute_battle_action(&mut character, &mut account.state, action, Utc::now())?;
    let acc_dirty = account.state != acc_before;
    save_character_and_account_cas(db, &mut character, &mut account, acc_dirty).await?;
    outcome.character = character;
    outcome.account = account;
    Ok(outcome)
}

// --- 4. Party Management ---

pub fn apply_recruit_companion(
    character: &mut CharacterModel,
    account: &AccountState,
    companion_query: &str,
) -> Result<RecruitCompanionOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }

    character.sync_hero_party_member();
    let def = find_companion_flexible(companion_query)
        .ok_or_else(|| PartyError::CompanionNotFound(companion_query.to_string()))?;

    let hero_level = ((character.stats.strength_level
        + character.stats.health_level
        + character.stats.intelligence_level)
        / 3)
    .max(1);

    if character
        .party
        .recruited_companions
        .iter()
        .any(|id| id == def.id)
    {
        etheris_core::add_companion_to_party(&mut character.party, def.id, None, hero_level)?;
        return Ok(RecruitCompanionOutcome {
            character: character.clone(),
            companion_id: def.id.to_string(),
            companion_name: def.name.to_string(),
            cost_paid: 0,
        });
    }

    let defeated_bosses: Vec<String> = character
        .defeated_bosses
        .iter()
        .map(|b| crate::equipment_service::boss_kind_to_key(*b).to_string())
        .collect();

    let cost = etheris_core::recruit_companion(
        account,
        &mut character.party,
        def.id,
        character.orbs,
        hero_level,
        &defeated_bosses,
    )?;
    character.remove_orbs(cost);

    Ok(RecruitCompanionOutcome {
        character: character.clone(),
        companion_id: def.id.to_string(),
        companion_name: def.name.to_string(),
        cost_paid: cost,
    })
}

pub async fn recruit_companion(
    db: &EtherisDatabase,
    user_id: &str,
    companion_id: &str,
) -> Result<RecruitCompanionOutcome, SessionError> {
    let (mut character, account) = load_alive_character_and_account(db, user_id).await?;
    let mut outcome = apply_recruit_companion(&mut character, &account.state, companion_id)?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_recruit_lineage_echo(
    character: &mut CharacterModel,
    account: &AccountState,
    fallen_character_id: &str,
    row: PartyRow,
) -> Result<RecruitEchoOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }
    character.sync_hero_party_member();
    summon_lineage_echo(account, &mut character.party, fallen_character_id, row)?;
    Ok(RecruitEchoOutcome {
        character: character.clone(),
        fallen_character_id: fallen_character_id.to_string(),
        echo_member_id: format!("echo:{fallen_character_id}"),
        row,
    })
}

pub async fn recruit_lineage_echo(
    db: &EtherisDatabase,
    user_id: &str,
    fallen_character_id: &str,
    row: PartyRow,
) -> Result<RecruitEchoOutcome, SessionError> {
    let (mut character, account) = load_alive_character_and_account(db, user_id).await?;
    let mut outcome =
        apply_recruit_lineage_echo(&mut character, &account.state, fallen_character_id, row)?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_swap_party_slots(
    character: &mut CharacterModel,
    member_id: &str,
    target_slot: Option<u8>,
    row: Option<PartyRow>,
) -> Result<PartyState, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }
    character.sync_hero_party_member();

    let member_idx = character
        .party
        .members
        .iter()
        .position(|m| m.id == member_id)
        .ok_or_else(|| PartyError::MemberNotFound(member_id.to_string()))?;

    if let Some(new_slot) = target_slot {
        if new_slot as usize >= MAX_PARTY_SIZE {
            return Err(SessionError::InvalidInput(format!(
                "Slot inválido `{new_slot}` (0..{}).",
                MAX_PARTY_SIZE - 1
            )));
        }
        let old_slot = character.party.members[member_idx].slot;
        if let Some(other_idx) = character
            .party
            .members
            .iter()
            .position(|m| m.slot == new_slot && m.id != member_id)
        {
            character.party.members[other_idx].slot = old_slot;
            if matches!(
                character.party.members[other_idx].origin,
                PartyMemberOrigin::Hero
            ) {
                character.party.hero_slot = old_slot;
            }
        }
        character.party.members[member_idx].slot = new_slot;
        if matches!(
            character.party.members[member_idx].origin,
            PartyMemberOrigin::Hero
        ) {
            character.party.hero_slot = new_slot;
        }
    }

    if let Some(new_row) = row {
        character.party.members[member_idx].row = new_row;
    } else if target_slot.is_none() {
        character.party.members[member_idx].row =
            character.party.members[member_idx].row.opposite();
    }

    character.party.members.sort_by_key(|m| m.slot);
    Ok(character.party.clone())
}

pub async fn swap_party_slots(
    db: &EtherisDatabase,
    user_id: &str,
    member_id: &str,
    target_slot: Option<u8>,
    row: Option<PartyRow>,
) -> Result<PartyState, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let party = apply_swap_party_slots(&mut character, member_id, target_slot, row)?;
    save_character_cas(db, &mut character).await?;
    Ok(party)
}

pub fn apply_dismiss_party_member(
    character: &mut CharacterModel,
    member_id: &str,
) -> Result<PartyMemberState, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }
    let removed = etheris_core::remove_party_member(&mut character.party, member_id)?;
    Ok(removed)
}

pub async fn dismiss_party_member(
    db: &EtherisDatabase,
    user_id: &str,
    member_id: &str,
) -> Result<PartyMemberState, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let removed = apply_dismiss_party_member(&mut character, member_id)?;
    save_character_cas(db, &mut character).await?;
    Ok(removed)
}

pub fn apply_heal_party(
    character: &mut CharacterModel,
    member_id: Option<&str>,
) -> Result<HealPartyOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }
    character.sync_hero_party_member();

    let in_city = character.region.city().is_some();
    let on_campfire = character.active_grid.as_ref().is_some_and(|g| {
        g.poi_at(g.player_x, g.player_y)
            .is_some_and(|p| p.kind == etheris_core::GridTileKind::Campfire)
    });

    let mut provisions_spent = 0;
    let mut orbs_spent = 0;
    if !in_city && !on_campfire {
        if character.provisions > 0 {
            character.provisions -= 1;
            provisions_spent = 1;
        } else if character.orbs >= 50 {
            character.remove_orbs(50);
            orbs_spent = 50;
        } else {
            return Err(SessionError::InsufficientProvisions);
        }
    }

    let mut revived_members = 0usize;
    for member in &mut character.party.members {
        if member_id.is_some_and(|target| target != member.id) {
            continue;
        }
        if matches!(member.origin, PartyMemberOrigin::Hero) {
            character.stats.resistance.value = character.stats.resistance.max;
            character.stats.vitality.value = character.stats.vitality.max;
            character.stats.ether.value = character.stats.ether.max;
        } else if member.status == PartyMemberStatus::Incapacitated {
            member.status = PartyMemberStatus::Ready;
            revived_members += 1;
        }
        if member.status != PartyMemberStatus::Dead {
            member.resistance.value = member.resistance.max;
            member.vitality.value = member.vitality.max;
            member.ether.value = member.ether.max;
        }
    }
    character.sync_hero_party_member();

    let message = format!(
        "💚 Grupo tratado e curado ({revived_members} companheiro(s)/eco(s) reanimado(s))."
    );

    Ok(HealPartyOutcome {
        character: character.clone(),
        revived_members,
        provisions_spent,
        orbs_spent,
        message,
    })
}

pub async fn heal_party(
    db: &EtherisDatabase,
    user_id: &str,
    member_id: Option<&str>,
) -> Result<HealPartyOutcome, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_heal_party(&mut character, member_id)?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

// --- 5. Factions & Sandbox Endings ---

pub async fn apply_faction_delta(
    db: &EtherisDatabase,
    user_id: &str,
    faction: FactionId,
    delta: i32,
    apply_rival_friction: bool,
) -> Result<FactionReputationReport, SessionError> {
    let mut account = db
        .accounts()
        .get_or_create_by_user(user_id)
        .await
        .map_err(SessionError::from_anyhow)?;
    let report =
        adjust_faction_reputation(&mut account.state, faction, delta, apply_rival_friction);
    db.accounts()
        .save_checked(&mut account)
        .await
        .map_err(SessionError::from_anyhow)?;
    Ok(report)
}

pub async fn pledge_faction_for_user(
    db: &EtherisDatabase,
    user_id: &str,
    faction: FactionId,
) -> Result<AccountModel, SessionError> {
    let mut account = db
        .accounts()
        .get_or_create_by_user(user_id)
        .await
        .map_err(SessionError::from_anyhow)?;
    pledge_faction(&mut account.state, faction);
    db.accounts()
        .save_checked(&mut account)
        .await
        .map_err(SessionError::from_anyhow)?;
    Ok(account)
}

pub fn apply_claim_sandbox_ending(
    character: &CharacterModel,
    account: &mut AccountState,
    ending: EndingId,
) -> Result<EndingUnlockReport, SessionError> {
    let defeated_bosses: Vec<String> = character
        .defeated_bosses
        .iter()
        .map(|b| crate::equipment_service::boss_kind_to_key(*b).to_string())
        .collect();
    Ok(unlock_ending(account, ending, &defeated_bosses)?)
}

pub async fn claim_sandbox_ending(
    db: &EtherisDatabase,
    user_id: &str,
    ending: EndingId,
) -> Result<EndingUnlockReport, SessionError> {
    let (character, mut account) = load_alive_character_and_account(db, user_id).await?;
    let report = apply_claim_sandbox_ending(&character, &mut account.state, ending)?;
    db.accounts()
        .save_checked(&mut account)
        .await
        .map_err(SessionError::from_anyhow)?;
    Ok(report)
}

// --- 6. Economy & Social ---

pub fn apply_consume_or_use_item(
    character: &mut CharacterModel,
    item_query: &str,
    quantity: usize,
    target_member_id: Option<&str>,
) -> Result<ConsumeItemOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }
    let qty = quantity.max(1);
    let (inv_item, item) =
        find_character_inventory_item(character, item_query).ok_or_else(|| {
            SessionError::NotFound(format!("Item `{item_query}` não encontrado no inventário."))
        })?;
    if inv_item.quantity < qty {
        return Err(SessionError::InvalidInput(format!(
            "Você não possui {qty}x {}.",
            item.display_name
        )));
    }

    if item.has_consumption_function {
        match item.identifier {
            "intelligence_crystal" => {
                let total_xp = 500 * (qty as u32);
                character.intelligence_xp += total_xp;
                character.remove_item(item, qty);
                return Ok(ConsumeItemOutcome {
                    character: character.clone(),
                    item_id: item.identifier.to_string(),
                    display_name: item.display_name.to_string(),
                    quantity: qty,
                    health_healed: 0,
                    ether_healed: 0,
                    revived_members: 0,
                    message: format!(
                        "Você consumiu {qty}x {} e recebeu +{total_xp} XP de Inteligência!",
                        item.display_name
                    ),
                });
            }
            "invigorating_crystal" => {
                character.action_points = character.max_action_points;
                character.stats.resistance.value = character.stats.resistance.max;
                character.stats.vitality.value = character.stats.vitality.max;
                character.stats.ether.value = character.stats.ether.max;
                character.remove_item(item, 1);
                character.sync_hero_party_member();
                return Ok(ConsumeItemOutcome {
                    character: character.clone(),
                    item_id: item.identifier.to_string(),
                    display_name: item.display_name.to_string(),
                    quantity: 1,
                    health_healed: character.stats.resistance.max,
                    ether_healed: character.stats.ether.max,
                    revived_members: 0,
                    message: format!(
                        "Você consumiu {} e retornou ao potencial máximo!",
                        item.display_name
                    ),
                });
            }
            _ => {}
        }
    }

    let props = item.consumption_properties.ok_or_else(|| {
        SessionError::InvalidInput(format!("{} não pode ser consumido.", item.display_name))
    })?;

    let health_healed = math::calculate_health_regeneration(
        props,
        qty as i32,
        character.stats.vitality.max + character.stats.resistance.max,
    );
    let ether_healed =
        math::calculate_ether_regeneration(props, qty as i32, character.stats.ether.max);

    let mut revived_members = 0;
    match item.identifier {
        "camp_ration" => {
            character.heal(health_healed);
            character.add_ether(ether_healed);
            for m in &mut character.party.members {
                if !matches!(m.origin, PartyMemberOrigin::Hero)
                    && m.status == PartyMemberStatus::Ready
                {
                    m.resistance.add(health_healed);
                    m.ether.add(ether_healed);
                }
            }
        }
        "cure_tonic" => {
            if let Some(tid) = target_member_id.filter(|id| *id != "hero") {
                let member = character
                    .party
                    .members
                    .iter_mut()
                    .find(|m| m.id == tid)
                    .ok_or_else(|| PartyError::MemberNotFound(tid.to_string()))?;
                if member.status == PartyMemberStatus::Incapacitated {
                    member.status = PartyMemberStatus::Ready;
                    revived_members += 1;
                }
                member.resistance.add(health_healed);
                member.vitality.add((health_healed / 4).max(15));
                member.ether.add(ether_healed);
            } else {
                character.heal(health_healed);
                character.add_ether(ether_healed);
            }
        }
        "party_elixir" => {
            character.heal(health_healed);
            character.add_ether(ether_healed);
            revived_members =
                etheris_core::revive_incapacitated_members(&mut character.party, 0.75);
            for m in &mut character.party.members {
                if !matches!(m.origin, PartyMemberOrigin::Hero)
                    && m.status == PartyMemberStatus::Ready
                {
                    m.resistance.add(health_healed);
                    m.ether.add(ether_healed);
                }
            }
        }
        _ => {
            character.heal(health_healed);
            character.add_ether(ether_healed);
        }
    }

    character.remove_item(item, qty);
    character.sync_hero_party_member();

    Ok(ConsumeItemOutcome {
        character: character.clone(),
        item_id: item.identifier.to_string(),
        display_name: item.display_name.to_string(),
        quantity: qty,
        health_healed,
        ether_healed,
        revived_members,
        message: format!(
            "Consumiu {qty}x {} (+{health_healed} Saúde, +{ether_healed} Éter).",
            item.display_name
        ),
    })
}

pub async fn consume_or_use_item(
    db: &EtherisDatabase,
    user_id: &str,
    item_query: &str,
    quantity: usize,
    target_member_id: Option<&str>,
) -> Result<ConsumeItemOutcome, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome =
        apply_consume_or_use_item(&mut character, item_query, quantity, target_member_id)?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_read_lore_item(
    character: &mut CharacterModel,
    account: &mut AccountState,
    item_query: &str,
    use_translator: bool,
) -> Result<ReadLoreOutcome, SessionError> {
    let (inv_item, item) =
        find_character_inventory_item(character, item_query).ok_or_else(|| {
            SessionError::NotFound(format!("Item `{item_query}` não encontrado no inventário."))
        })?;

    let recipe_ids = inv_item.values.recipes();
    if !recipe_ids.is_empty() {
        let mut lines = Vec::new();
        for r_id in &recipe_ids {
            if let Some(r) = ALL_RECIPES.iter().find(|r| r.output == r_id) {
                let out_name = items::get_item(r.output)
                    .map(|i| i.display_name)
                    .unwrap_or(r.output);
                let ing_str: Vec<String> = r
                    .ingredients
                    .iter()
                    .map(|ing| {
                        let name = items::get_item(ing.item)
                            .map(|i| i.display_name)
                            .unwrap_or(ing.item);
                        format!("{}x {}", ing.quantity, name)
                    })
                    .collect();
                lines.push(format!("• {out_name}: {}", ing_str.join(" + ")));
            }
        }
        return Ok(ReadLoreOutcome {
            character: character.clone(),
            account: account_snapshot_for_character(character, account),
            item_id: item.identifier.to_string(),
            title: item.display_name.to_string(),
            pages: vec![LorePageView {
                title: "Receitas Conhecidas".to_string(),
                content: lines.join("\n"),
            }],
            newly_discovered: false,
            translator_consumed: false,
        });
    }

    if item.pages.is_empty() {
        return Err(SessionError::InvalidInput(format!(
            "{} não pode ser lido ou está vazio.",
            item.display_name
        )));
    }

    let mut translator_consumed = false;
    if use_translator
        && item.pages.iter().any(|p| p.translate)
        && character.has_item(&items::tool::TRANSLATOR, 1)
    {
        character.remove_item(items::tool::TRANSLATOR, 1);
        translator_consumed = true;
    }

    let pages = item
        .pages
        .iter()
        .map(|p| {
            if p.translate && !translator_consumed {
                LorePageView {
                    title: translate(p.title),
                    content: translate(p.content),
                }
            } else {
                LorePageView {
                    title: p.title.to_string(),
                    content: p.content.to_string(),
                }
            }
        })
        .collect();

    let newly_discovered = record_character_lore_read(account, item.identifier, item.display_name);

    Ok(ReadLoreOutcome {
        character: character.clone(),
        account: account_snapshot_for_character(character, account),
        item_id: item.identifier.to_string(),
        title: item.display_name.to_string(),
        pages,
        newly_discovered,
        translator_consumed,
    })
}

pub async fn read_lore_item(
    db: &EtherisDatabase,
    user_id: &str,
    item_query: &str,
    use_translator: bool,
) -> Result<ReadLoreOutcome, SessionError> {
    let (mut character, mut account) = load_alive_character_and_account(db, user_id).await?;
    let acc_before = account.state.clone();
    let mut outcome = apply_read_lore_item(
        &mut character,
        &mut account.state,
        item_query,
        use_translator,
    )?;
    let acc_dirty = account.state != acc_before;
    save_character_and_account_cas(db, &mut character, &mut account, acc_dirty).await?;
    outcome.character = character;
    outcome.account = account;
    Ok(outcome)
}

pub fn apply_craft_recipe(
    character: &mut CharacterModel,
    account: &mut AccountState,
    output_or_query: &str,
    quantity: usize,
) -> Result<CraftOutcome, SessionError> {
    let qty = quantity.max(1);
    let norm = clear_string(output_or_query.trim());

    let recipe = ALL_RECIPES
        .iter()
        .find(|r| {
            r.output == output_or_query.trim()
                || clear_string(r.output) == norm
                || items::get_item(r.output).is_some_and(|i| clear_string(i.display_name) == norm)
        })
        .copied();

    let (output_item, total_output, used_ingredients) = if let Some(recipe) = recipe {
        let out_item = items::get_item(recipe.output).ok_or_else(|| {
            SessionError::InvalidInput(format!("Item de receita `{}` inválido.", recipe.output))
        })?;
        let used: Vec<Ingredient> = recipe
            .ingredients
            .iter()
            .map(|ing| Ingredient::new(ing.item, ing.quantity * qty))
            .collect();
        (out_item, recipe.output_quantity * qty, used)
    } else {
        // Fallback: parse `2x ovo + sal` syntax
        let mut ingredients = Vec::new();
        for token in output_or_query
            .split('+')
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let mut explicit_qty = None;
            let mut item_name = token.to_string();
            if let Some(prefix) = token.split_whitespace().next() {
                if let Some(num_str) = prefix.strip_suffix('x') {
                    if let Ok(parsed) = num_str.parse::<usize>() {
                        explicit_qty = Some(parsed);
                        item_name = token
                            .split_whitespace()
                            .skip(1)
                            .collect::<Vec<_>>()
                            .join(" ");
                    }
                }
            }
            let ing_item = find_catalog_item(&item_name).ok_or_else(|| {
                SessionError::NotFound(format!("Ingrediente `{item_name}` não encontrado."))
            })?;
            ingredients.push(Ingredient::new(
                ing_item.identifier,
                explicit_qty.unwrap_or(qty),
            ));
        }
        get_item_by_recipe(&ingredients).ok_or_else(|| {
            SessionError::NotFound(format!(
                "Nenhuma receita correspondente a `{output_or_query}`."
            ))
        })?
    };

    for ing in &used_ingredients {
        let item = items::get_item(ing.item).ok_or_else(|| {
            SessionError::InvalidInput(format!("Ingrediente `{}` inválido.", ing.item))
        })?;
        if !character.has_item(&item, ing.quantity) {
            return Err(SessionError::InvalidInput(format!(
                "Falta {}x {} para criar {}.",
                ing.quantity, item.display_name, output_item.display_name
            )));
        }
    }

    let mut consumed = Vec::with_capacity(used_ingredients.len());
    for ing in used_ingredients {
        if let Some(item) = items::get_item(ing.item) {
            character.remove_item(item, ing.quantity);
            consumed.push((item.identifier.to_string(), ing.quantity));
        }
    }

    character.add_recipe(output_item.identifier.to_owned());
    if !account
        .unlocked_recipes
        .iter()
        .any(|r| r == output_item.identifier)
    {
        account
            .unlocked_recipes
            .push(output_item.identifier.to_string());
    }
    character.add_item(output_item, total_output, None);

    Ok(CraftOutcome {
        character: character.clone(),
        output_item_id: output_item.identifier.to_string(),
        display_name: output_item.display_name.to_string(),
        output_quantity: total_output,
        consumed_ingredients: consumed,
    })
}

pub async fn craft_recipe(
    db: &EtherisDatabase,
    user_id: &str,
    output_or_query: &str,
    quantity: usize,
) -> Result<CraftOutcome, SessionError> {
    let (mut character, mut account) = load_alive_character_and_account(db, user_id).await?;
    let acc_before = account.state.clone();
    let mut outcome = apply_craft_recipe(
        &mut character,
        &mut account.state,
        output_or_query,
        quantity,
    )?;
    let acc_dirty = account.state != acc_before;
    save_character_and_account_cas(db, &mut character, &mut account, acc_dirty).await?;
    outcome.character = character;
    Ok(outcome)
}

fn find_city_shop_item(shop_items: &[ShopItem], query: &str) -> Option<(ShopItem, Item)> {
    let trimmed = query.trim();
    let norm = clear_string(trimmed);
    shop_items.iter().find_map(|si| {
        let item = items::get_item(&si.identifier)?;
        if si.identifier == trimmed || clear_string(item.display_name) == norm {
            Some((si.clone(), item))
        } else {
            None
        }
    })
}

pub fn apply_shop_buy(
    character: &mut CharacterModel,
    account: &AccountState,
    item_query: &str,
    quantity: usize,
) -> Result<ShopBuyOutcome, SessionError> {
    let city = character.region.city().ok_or(SessionError::NotInCity)?;
    let qty = quantity.max(1);
    let (shop_item, item) = find_city_shop_item(&city.shop_items, item_query).ok_or_else(|| {
        SessionError::NotFound(format!(
            "Item `{item_query}` não está à venda nesta cidade."
        ))
    })?;

    let discount_multiplier =
        shop_discount_multiplier_for_region(account, world_region_to_core(character.region));
    let unit_price = ((shop_item.price as f64) * discount_multiplier)
        .round()
        .max(1.0) as i64;
    let total_cost = unit_price.saturating_mul(qty as i64);

    if character.orbs < total_cost {
        return Err(SessionError::InsufficientOrbs {
            required: total_cost,
            available: character.orbs,
        });
    }

    character.remove_orbs(total_cost);
    character.add_item(item, qty, None);

    Ok(ShopBuyOutcome {
        character: character.clone(),
        item_id: item.identifier.to_string(),
        display_name: item.display_name.to_string(),
        quantity: qty,
        total_cost,
        discount_multiplier,
    })
}

pub async fn shop_buy(
    db: &EtherisDatabase,
    user_id: &str,
    item_query: &str,
    quantity: usize,
) -> Result<ShopBuyOutcome, SessionError> {
    let (mut character, account) = load_alive_character_and_account(db, user_id).await?;
    let mut outcome = apply_shop_buy(&mut character, &account.state, item_query, quantity)?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_shop_sell(
    character: &mut CharacterModel,
    item_query: &str,
    quantity: usize,
) -> Result<ShopSellOutcome, SessionError> {
    let city = character.region.city().ok_or(SessionError::NotInCity)?;
    let qty = quantity.max(1);
    let (inv_item, item) =
        find_character_inventory_item(character, item_query).ok_or_else(|| {
            SessionError::NotFound(format!("Item `{item_query}` não encontrado no inventário."))
        })?;

    if !item.purchase_properties.is_sellable || item.purchase_properties.base_sell_price < 1 {
        return Err(SessionError::InvalidInput(format!(
            "Ninguém na cidade deseja comprar {}.",
            item.display_name
        )));
    }
    if inv_item.quantity < qty {
        return Err(SessionError::InvalidInput(format!(
            "Você possui apenas {}x {} no inventário.",
            inv_item.quantity, item.display_name
        )));
    }

    let unit_price = ((item.purchase_properties.base_sell_price as f32 * city.sell_multiplier)
        .round() as i64)
        .max(1);
    let orbs_gained = unit_price.saturating_mul(qty as i64);

    character.remove_item(item, qty);
    character.add_orbs(orbs_gained);

    Ok(ShopSellOutcome {
        character: character.clone(),
        item_id: item.identifier.to_string(),
        display_name: item.display_name.to_string(),
        quantity: qty,
        orbs_gained,
    })
}

pub async fn shop_sell(
    db: &EtherisDatabase,
    user_id: &str,
    item_query: &str,
    quantity: usize,
) -> Result<ShopSellOutcome, SessionError> {
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_shop_sell(&mut character, item_query, quantity)?;
    save_character_cas(db, &mut character).await?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_work_city(character: &mut CharacterModel) -> Result<WorkCityOutcome, SessionError> {
    if character.active_battle.is_some() {
        return Err(SessionError::BattleInProgress);
    }
    let region = character.region;
    let city = region.city().ok_or(SessionError::NotInCity)?;

    if character.action_points < city.work_ap_cost {
        return Err(SessionError::InsufficientActionPoints {
            required: city.work_ap_cost,
            available: character.action_points,
        });
    }

    let mut rng = StdRng::from_entropy();
    let salary = rng.gen_range(city.wage.0..=city.wage.1);
    let strength_xp = rng.gen_range(city.work_strength_xp_gain.0..=city.work_strength_xp_gain.1);
    let health_xp = rng.gen_range(city.work_health_xp_gain.0..=city.work_health_xp_gain.1);
    let intelligence_xp =
        rng.gen_range(city.work_intelligence_xp_gain.0..=city.work_intelligence_xp_gain.1);

    character.action_points -= city.work_ap_cost;
    character.intelligence_xp += intelligence_xp;
    character.knowledge_xp += intelligence_xp;
    character.strength_xp += strength_xp;
    character.health_xp += health_xp;
    character.add_orbs(salary);

    Ok(WorkCityOutcome {
        character: character.clone(),
        region,
        salary,
        ap_spent: city.work_ap_cost,
        strength_xp,
        health_xp,
        intelligence_xp,
    })
}

pub async fn work_city(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<WorkCityOutcome, SessionError> {
    check_no_cooldown(db, user_id, "WORK").await?;
    let mut character = load_alive_character(db, user_id).await?;
    let mut outcome = apply_work_city(&mut character)?;
    save_character_cas(db, &mut character).await?;
    db.cooldowns()
        .create_cooldown(user_id, "WORK", Duration::minutes(5))
        .await
        .map_err(SessionError::from_anyhow)?;
    outcome.character = character;
    Ok(outcome)
}

pub fn apply_social_transfer(
    sender: &mut CharacterModel,
    recipient: &mut CharacterModel,
    transfer: SocialTransfer,
) -> Result<String, SessionError> {
    if sender.user_id == recipient.user_id {
        return Err(SessionError::InvalidInput(
            "Você não pode enviar para si mesmo.".into(),
        ));
    }
    if sender.region != recipient.region {
        return Err(SessionError::InvalidInput(
            "Ambos precisam estar na mesma região para trocar orbs ou itens.".into(),
        ));
    }

    match transfer {
        SocialTransfer::Orbs(amount) => {
            let amount = amount.max(1);
            if sender.orbs < amount {
                return Err(SessionError::InsufficientOrbs {
                    required: amount,
                    available: sender.orbs,
                });
            }
            sender.remove_orbs(amount);
            recipient.add_orbs(amount);
            Ok(format!("Enviou {amount} ◎ para {}.", recipient.name))
        }
        SocialTransfer::Item {
            item_query,
            quantity,
        } => {
            let qty = quantity.max(1);
            let (inv_item, item) =
                find_character_inventory_item(sender, &item_query).ok_or_else(|| {
                    SessionError::NotFound(format!(
                        "Item `{item_query}` não encontrado no inventário."
                    ))
                })?;
            if inv_item.quantity < qty {
                return Err(SessionError::InvalidInput(format!(
                    "Você não possui {qty}x {}.",
                    item.display_name
                )));
            }
            sender.remove_item(item, qty);
            recipient.add_item(item, qty, Some(inv_item.values));
            Ok(format!(
                "Enviou {qty}x {} para {}.",
                item.display_name, recipient.name
            ))
        }
    }
}

pub async fn send_orbs_or_item(
    db: &EtherisDatabase,
    from_user_id: &str,
    to_user_id: &str,
    transfer: SocialTransfer,
) -> Result<SocialTransferOutcome, SessionError> {
    if from_user_id == to_user_id {
        return Err(SessionError::InvalidInput(
            "Você não pode enviar para si mesmo.".into(),
        ));
    }
    let mut sender = load_alive_character(db, from_user_id).await?;
    let mut recipient = load_alive_character(db, to_user_id).await?;
    let summary = apply_social_transfer(&mut sender, &mut recipient, transfer)?;

    // Save sender first with CAS; if recipient CAS fails, roll back sender orbs/inventory cleanly
    let sender_backup = db
        .characters()
        .get_by_id(sender.id)
        .await
        .map_err(SessionError::from_anyhow)?
        .ok_or(SessionError::CharacterNotFound)?;

    save_character_cas(db, &mut sender).await?;
    if let Err(err) = save_character_cas(db, &mut recipient).await {
        let mut rollback = sender_backup;
        rollback.version = sender.version;
        let _ = db.characters().save_checked(&mut rollback).await;
        return Err(err);
    }

    Ok(SocialTransferOutcome {
        sender,
        recipient,
        summary,
    })
}

// --- 7. Cross-Platform PvP ---

pub async fn pvp_create_challenge(
    db: &EtherisDatabase,
    challenger_user_id: &str,
    target_user_id: &str,
    wager_orbs: i64,
    has_consequences: bool,
) -> Result<PvpChallengeModel, SessionError> {
    if challenger_user_id == target_user_id {
        return Err(SessionError::InvalidInput(
            "Você não pode desafiar a si mesmo.".into(),
        ));
    }

    let wager = wager_orbs.max(0);
    let challenger = load_alive_character(db, challenger_user_id).await?;
    let target = load_alive_character(db, target_user_id).await?;

    if challenger.orbs < wager {
        return Err(SessionError::InsufficientOrbs {
            required: wager,
            available: challenger.orbs,
        });
    }
    if target.orbs < wager {
        return Err(SessionError::InvalidInput(format!(
            "{} não possui {} ◎ para cobrir a aposta.",
            target.name, wager
        )));
    }
    if db
        .pvp_challenges()
        .find_open_between(challenger_user_id, target_user_id)
        .await
        .map_err(SessionError::from_anyhow)?
        .is_some()
    {
        return Err(SessionError::InvalidInput(
            "Já existe um desafio PvP pendente ou ativo entre vocês.".into(),
        ));
    }

    let challenge = PvpChallengeModel::new(
        challenger_user_id.to_string(),
        challenger.name,
        target_user_id.to_string(),
        target.name,
        challenger.region,
        wager,
        has_consequences,
    );
    db.pvp_challenges()
        .insert(&challenge)
        .await
        .map_err(SessionError::from_anyhow)?;
    Ok(challenge)
}

pub fn build_pvp_battle_session(
    challenge: &PvpChallengeModel,
    challenger: &CharacterModel,
    challenged: &CharacterModel,
    seed: u64,
) -> ActiveBattleSession {
    let mut allies = build_allies_snapshots_from_character(challenger);
    for a in &mut allies {
        a.id = format!("p1:{}", a.id);
    }
    let mut enemies = build_allies_snapshots_from_character(challenged);
    for e in &mut enemies {
        e.id = format!("p2:{}", e.id);
        e.is_ally = false;
    }

    ActiveBattleSession::new(
        format!("pvp_{}", challenge.challenge_id),
        BattleSessionKind::PvpDuel {
            opponent_user_id: challenged.user_id.clone(),
        },
        challenge.has_consequences,
        seed,
        vec![],
        allies,
        enemies,
    )
}

pub async fn pvp_accept_challenge(
    db: &EtherisDatabase,
    user_id: &str,
    challenge_id: &str,
) -> Result<PvpChallengeModel, SessionError> {
    let mut challenge = db
        .pvp_challenges()
        .get_by_challenge_id(challenge_id)
        .await
        .map_err(SessionError::from_anyhow)?
        .ok_or_else(|| SessionError::NotFound("Desafio PvP não encontrado.".into()))?;

    if challenge.challenged_user_id != user_id {
        return Err(SessionError::Forbidden(
            "Apenas o jogador desafiado pode aceitar este duelo.".into(),
        ));
    }
    if challenge.status != PvpChallengeStatus::Pending {
        return Err(SessionError::InvalidInput(
            "Este desafio não está mais pendente.".into(),
        ));
    }

    let challenger = load_alive_character(db, &challenge.challenger_user_id).await?;
    let challenged = load_alive_character(db, &challenge.challenged_user_id).await?;
    if challenger.orbs < challenge.wager_orbs || challenged.orbs < challenge.wager_orbs {
        return Err(SessionError::InvalidInput(
            "Um dos duelistas não possui mais orbs suficientes para a aposta.".into(),
        ));
    }

    let seed = StdRng::from_entropy().gen::<u64>();
    let battle = build_pvp_battle_session(&challenge, &challenger, &challenged, seed);
    challenge.status = PvpChallengeStatus::Active;
    challenge.battle = Some(battle);
    challenge.current_turn_user_id = Some(challenge.challenger_user_id.clone());
    challenge.expires_at = DatabaseDateTime(Utc::now() + Duration::days(7));

    db.pvp_challenges()
        .save_checked(&mut challenge)
        .await
        .map_err(SessionError::from_anyhow)?;
    Ok(challenge)
}

pub async fn pvp_decline_challenge(
    db: &EtherisDatabase,
    user_id: &str,
    challenge_id: &str,
) -> Result<PvpChallengeModel, SessionError> {
    let mut challenge = db
        .pvp_challenges()
        .get_by_challenge_id(challenge_id)
        .await
        .map_err(SessionError::from_anyhow)?
        .ok_or_else(|| SessionError::NotFound("Desafio PvP não encontrado.".into()))?;

    if !challenge.involves_user(user_id) {
        return Err(SessionError::Forbidden(
            "Você não faz parte deste desafio PvP.".into(),
        ));
    }
    if challenge.status != PvpChallengeStatus::Pending {
        return Err(SessionError::InvalidInput(
            "Apenas desafios pendentes podem ser recusados/cancelados.".into(),
        ));
    }

    challenge.status = if challenge.challenger_user_id == user_id {
        PvpChallengeStatus::Cancelled
    } else {
        PvpChallengeStatus::Declined
    };

    db.pvp_challenges()
        .save_checked(&mut challenge)
        .await
        .map_err(SessionError::from_anyhow)?;
    Ok(challenge)
}

fn prefix_pvp_action(action: BattleTurnAction, is_challenger: bool) -> BattleTurnAction {
    let actor_prefix = if is_challenger { "p1:" } else { "p2:" };
    let enemy_prefix = if is_challenger { "p2:" } else { "p1:" };
    let map_actor = |id: String| {
        if id.starts_with("p1:") || id.starts_with("p2:") {
            id
        } else {
            format!("{actor_prefix}{id}")
        }
    };
    let map_enemy = |id: String| {
        if id.starts_with("p1:") || id.starts_with("p2:") {
            id
        } else {
            format!("{enemy_prefix}{id}")
        }
    };

    match action {
        BattleTurnAction::BasicAttack {
            actor_id,
            target_id,
        } => BattleTurnAction::BasicAttack {
            actor_id: map_actor(actor_id),
            target_id: map_enemy(target_id),
        },
        BattleTurnAction::UseSkill {
            actor_id,
            skill_id,
            target_id,
        } => {
            let tgt = if matches!(
                skill_id.as_str(),
                "ether_flow" | "water_blessing" | "refresh" | "wound_healing"
            ) {
                map_actor(target_id)
            } else {
                map_enemy(target_id)
            };
            BattleTurnAction::UseSkill {
                actor_id: map_actor(actor_id),
                skill_id,
                target_id: tgt,
            }
        }
        BattleTurnAction::Guard { actor_id } => BattleTurnAction::Guard {
            actor_id: map_actor(actor_id),
        },
        BattleTurnAction::UseItem {
            actor_id,
            item_id,
            target_id,
        } => BattleTurnAction::UseItem {
            actor_id: map_actor(actor_id),
            item_id,
            target_id: map_actor(target_id),
        },
        BattleTurnAction::SwapRow { actor_id } => BattleTurnAction::SwapRow {
            actor_id: map_actor(actor_id),
        },
        BattleTurnAction::ToggleBlessing { actor_id, blessing } => {
            BattleTurnAction::ToggleBlessing {
                actor_id: map_actor(actor_id),
                blessing,
            }
        }
        other => other,
    }
}

pub fn apply_pvp_turn_on_model(
    challenge: &mut PvpChallengeModel,
    user_id: &str,
    action: BattleTurnAction,
) -> Result<BattleTurnResult, SessionError> {
    if challenge.status != PvpChallengeStatus::Active {
        return Err(SessionError::InvalidInput(
            "Este duelo PvP não está ativo.".into(),
        ));
    }
    if !challenge.involves_user(user_id) {
        return Err(SessionError::Forbidden(
            "Você não participa deste duelo PvP.".into(),
        ));
    }
    if challenge.current_turn_user_id.as_deref() != Some(user_id) {
        return Err(SessionError::InvalidInput(
            "Não é o seu turno neste duelo PvP.".into(),
        ));
    }

    let is_challenger = challenge.challenger_user_id == user_id;
    let mapped_action = prefix_pvp_action(action, is_challenger);

    let battle = challenge
        .battle
        .as_mut()
        .ok_or(SessionError::NoActiveBattle)?;

    let turn_result = resolve_battle_turn(battle, mapped_action)?;

    let p1_alive = battle.allies.iter().any(|a| a.is_alive_and_ready());
    let p2_alive = battle.enemies.iter().any(|e| e.is_alive_and_ready());

    if matches!(
        turn_result.status,
        BattleSessionStatus::Victory
            | BattleSessionStatus::DefeatHeroPermadeath
            | BattleSessionStatus::Fled
    ) || !p1_alive
        || !p2_alive
    {
        challenge.status = PvpChallengeStatus::Completed;
        challenge.current_turn_user_id = None;
        challenge.winner_user_id = if turn_result.status == BattleSessionStatus::Fled {
            Some(if is_challenger {
                challenge.challenged_user_id.clone()
            } else {
                challenge.challenger_user_id.clone()
            })
        } else if !p2_alive {
            Some(challenge.challenger_user_id.clone())
        } else if !p1_alive {
            Some(challenge.challenged_user_id.clone())
        } else {
            None
        };
    } else {
        challenge.current_turn_user_id = Some(if is_challenger {
            challenge.challenged_user_id.clone()
        } else {
            challenge.challenger_user_id.clone()
        });
    }

    Ok(turn_result)
}

pub async fn pvp_execute_turn(
    db: &EtherisDatabase,
    user_id: &str,
    challenge_id: &str,
    action: BattleTurnAction,
) -> Result<PvpTurnOutcome, SessionError> {
    let mut challenge = db
        .pvp_challenges()
        .get_by_challenge_id(challenge_id)
        .await
        .map_err(SessionError::from_anyhow)?
        .ok_or_else(|| SessionError::NotFound("Duelo PvP não encontrado.".into()))?;

    let turn_result = apply_pvp_turn_on_model(&mut challenge, user_id, action)?;
    db.pvp_challenges()
        .save_checked(&mut challenge)
        .await
        .map_err(SessionError::from_anyhow)?;

    let mut messages: Vec<String> = turn_result
        .new_logs
        .iter()
        .map(|l| l.text.clone())
        .collect();

    if challenge.status == PvpChallengeStatus::Completed {
        if let Some(winner_id) = challenge.winner_user_id.clone() {
            let loser_id = if winner_id == challenge.challenger_user_id {
                challenge.challenged_user_id.clone()
            } else {
                challenge.challenger_user_id.clone()
            };

            if let (Ok(mut winner), Ok(mut loser)) = (
                load_alive_character(db, &winner_id).await,
                load_alive_character(db, &loser_id).await,
            ) {
                winner.stats.pvp.wins += 1;
                loser.stats.pvp.losses += 1;
                if challenge.wager_orbs > 0 {
                    let transfer = challenge.wager_orbs.min(loser.orbs.max(0));
                    loser.remove_orbs(transfer);
                    winner.add_orbs(transfer);
                    messages.push(format!(
                        "🏆 {} venceu o duelo PvP e levou {} ◎!",
                        winner.name, transfer
                    ));
                } else {
                    messages.push(format!("🏆 {} venceu o duelo PvP!", winner.name));
                }
                let _ = db.characters().save_checked(&mut winner).await;
                let _ = db.characters().save_checked(&mut loser).await;
            }
        }
    }

    let winner_user_id = challenge.winner_user_id.clone();
    Ok(PvpTurnOutcome {
        challenge,
        turn_result,
        winner_user_id,
        messages,
    })
}

#[cfg(test)]
mod tests {
    use etheris_core::{
        BattleSessionStatus, CardinalDirection, EndingId, FactionId, GridMoveCommand,
        PartyComboKind, PartyMemberStatus, PartyRow,
    };

    use super::*;

    fn test_account(user_id: &str) -> AccountModel {
        AccountModel::new(user_id.to_string())
    }

    fn create_test_character(
        user_id: &str,
        account: &AccountModel,
        style: CombatStyle,
    ) -> CharacterModel {
        let (ch, _) = build_new_character_from_account(
            user_id,
            account,
            CreateCharacterInput {
                name: "Alden".into(),
                personalities: vec![Personality::Courage, Personality::Intelligence],
                combat_style: style,
                appearance: None,
            },
        )
        .unwrap();
        ch
    }

    #[test]
    fn test_character_creation_applies_lineage_gear_provisions_party_and_grid() {
        let mut acc = test_account("101");
        acc.state.generation = 3;
        acc.state.lineage_bonuses.starting_orbs = 300;
        acc.state.unlocked_endings.push(EndingId::ShadowEmpire);
        acc.state.unlocked_recipes.push("bread".into());

        let (ch, weapon_id) = build_new_character_from_account(
            "101",
            &acc,
            CreateCharacterInput {
                name: "Kaelen".into(),
                personalities: vec![Personality::Courage, Personality::Calm],
                combat_style: CombatStyle::Ranged,
                appearance: None,
            },
        )
        .unwrap();

        assert_eq!(ch.generation, 3);
        assert_eq!(ch.orbs, 400); // 300 lineage + 100 ShadowEmpire
        assert_eq!(ch.provisions, 10);
        assert_eq!(weapon_id, "oak_shortbow");
        assert_eq!(ch.active_combat_style(), CombatStyle::Ranged);
        assert_eq!(ch.party.members.len(), 1);
        assert_eq!(ch.party.members[0].row, PartyRow::Backline);
        assert!(ch.active_grid.is_some());
        assert_eq!(
            ch.inventory
                .iter()
                .find(|i| i.identifier == "recipe_book")
                .unwrap()
                .values
                .recipes(),
            vec!["bread".to_string()]
        );
    }

    #[test]
    fn test_progression_lifecycle_train_study_allocate_learn_toggle_rest_meditate() {
        let acc = test_account("102");
        let mut ch = create_test_character("102", &acc, CombatStyle::Melee);

        let train_res = apply_train_character(&mut ch, TrainStat::Strength).unwrap();
        assert!(train_res.xp_gained > 0);

        ch.stats.intelligence_level = 12;
        ch.knowledge_xp = 195;
        let study_res = apply_study_character(&mut ch).unwrap();
        assert!(study_res.knowledge_points_gained >= 1);
        assert!(!study_res.discovered_skills.is_empty());

        ch.knowledge_points += 10;
        let discovered_key = skill_kind_to_key(&study_res.discovered_skills[0]);
        let learn_res = apply_learn_skill(&mut ch, discovered_key).unwrap();
        assert_eq!(learn_res.skill_key, discovered_key);

        let toggle1 = apply_toggle_equipped_skill(&mut ch, discovered_key).unwrap();
        let toggle2 = apply_toggle_equipped_skill(&mut ch, discovered_key).unwrap();
        assert_ne!(toggle1.equipped, toggle2.equipped);

        let blessing = apply_toggle_blessing(&mut ch, "fury").unwrap();
        assert!(blessing.active);

        let alloc = apply_allocate_points(&mut ch, "slice_of_bread", 3).unwrap();
        assert_eq!(alloc.quantity_allocated, 3);
        let dealloc = apply_deallocate_points(&mut ch, "slice_of_bread", Some(2)).unwrap();
        assert_eq!(dealloc.quantity_deallocated, 2);

        ch.stats.resistance.value = 10;
        let rest = apply_rest_character(&mut ch).unwrap();
        assert_eq!(rest.ap_spent, 3);
        assert_eq!(ch.stats.resistance.value, ch.stats.resistance.max);

        ch.stats.strength_level = 25;
        let med = apply_meditate_character(&mut ch, 77).unwrap();
        assert!(med.won);
        assert_eq!(med.mental_level_before, MentalLevel::Laymen);
        assert_eq!(med.mental_level_after, MentalLevel::Beginner);
    }

    #[test]
    fn test_grid_step_camp_and_travel_sync_idle_and_quests() {
        let mut acc = test_account("103");
        let mut ch = create_test_character("103", &acc, CombatStyle::Melee);
        ch.add_orbs(1000);
        ch.stats.resistance.value = 20;

        let step = apply_step_grid(
            &mut ch,
            &mut acc.state,
            GridMoveCommand::Forward,
            Utc::now(),
        )
        .unwrap();
        assert!(step.step.moved);
        assert_eq!(step.step.facing, CardinalDirection::North);

        let camp = apply_camp_grid(&mut ch).unwrap();
        assert_eq!(camp.provisions_spent, 1);
        assert_eq!(ch.provisions, 9);
        assert_eq!(ch.stats.resistance.value, ch.stats.resistance.max);

        let wait = apply_wait_grid(&mut ch).unwrap();
        assert_eq!(wait.resistance_recovered, 0); // already full

        let travel =
            apply_travel_to_region(&mut ch, &mut acc.state, WorldRegion::Metrolis, Utc::now())
                .unwrap();
        assert_eq!(travel.to_region, WorldRegion::Metrolis);
        assert_eq!(ch.region, WorldRegion::Metrolis);
        assert_eq!(
            ch.active_grid.as_ref().unwrap().mode,
            GridSessionMode::Region(etheris_core::RegionId::Metrolis)
        );
    }

    #[test]
    fn test_party_echo_recruitment_combos_incapacitation_and_permadeath() {
        let mut acc = test_account("104");
        acc.state
            .fallen_characters
            .push(etheris_core::FallenCharacterSummary {
                character_id: "fallen_hero_1".into(),
                name: "Lycoris".into(),
                generation: 1,
                power_level: 140,
                age: 23,
                cause: "Boss".into(),
                defeated_bosses: vec!["Garhyan".into()],
                died_at: Utc::now(),
                points_awarded: 65,
                style: CombatStyle::Ether,
                skills: vec!["ether_flow".into(), "atomic_hollow".into()],
                appearance_summary: Some("Cabelo curto".into()),
            });
        let mut ch = create_test_character("104", &acc, CombatStyle::Melee);
        ch.add_orbs(2000);
        ch.stats.strength_level = 30;
        ch.stats.health_level = 30;
        ch.stats.resistance.max = 500;
        ch.stats.resistance.value = 500;
        ch.stats.vitality.max = 200;
        ch.stats.vitality.value = 200;

        apply_recruit_companion(&mut ch, &acc.state, "lyra_vanguard").unwrap();
        apply_recruit_lineage_echo(&mut ch, &acc.state, "fallen_hero_1", PartyRow::Backline)
            .unwrap();
        assert_eq!(ch.party.members.len(), 3);

        apply_swap_party_slots(&mut ch, "lyra_vanguard", Some(1), Some(PartyRow::Frontline))
            .unwrap();

        // 1. Victory with BarrierShatter combo + Bestiary + Relic
        let boss = BattleFighterSnapshot::new_enemy(
            "garhyan",
            "Garhyan",
            0,
            PartyRow::Frontline,
            CombatStyle::Ether,
            120,
            40,
            50,
            60,
            12,
            4,
            vec!["simple_cut".into()],
            "garhyan",
        );
        apply_start_pve_battle(
            &mut ch,
            BattleSessionKind::BossFight {
                boss_key: "garhyan".into(),
            },
            true,
            42,
            vec![],
            vec![boss],
        )
        .unwrap();

        let t1 = apply_execute_battle_action(
            &mut ch,
            &mut acc.state,
            BattleTurnAction::BasicAttack {
                actor_id: "hero".into(),
                target_id: "garhyan".into(),
            },
            Utc::now(),
        )
        .unwrap();
        assert_eq!(
            t1.turn_result.combo_triggered,
            Some(PartyComboKind::BarrierShatter)
        );

        while ch.active_battle.is_some() {
            apply_execute_battle_action(
                &mut ch,
                &mut acc.state,
                BattleTurnAction::BasicAttack {
                    actor_id: "hero".into(),
                    target_id: "garhyan".into(),
                },
                Utc::now(),
            )
            .unwrap();
        }
        assert!(ch
            .defeated_bosses
            .contains(&etheris_data::BossKind::Garhyan));
        assert!(acc
            .state
            .bestiary
            .get("garhyan")
            .is_some_and(|b| b.kills == 1));
        assert!(!ch.relic_bag.is_empty());

        // 2. Companion incapacitation + Hero permadeath writes FallenCharacterSummary with style/skills/appearance_summary
        ch.stats.resistance = crate::character_model::StatAttribute { value: 5, max: 5 };
        ch.stats.vitality = crate::character_model::StatAttribute { value: 5, max: 5 };
        ch.party.members[1].resistance = Attribute::new(1, 1);
        ch.party.members[1].vitality = Attribute::new(1, 1);
        ch.sync_hero_party_member();

        let titan = BattleFighterSnapshot::new_enemy(
            "yiuricat",
            "Yiuricat",
            0,
            PartyRow::Frontline,
            CombatStyle::Ranged,
            9000,
            5000,
            200,
            0,
            450,
            10,
            vec!["icy_shot".into()],
            "yiuricat",
        );
        apply_start_pve_battle(
            &mut ch,
            BattleSessionKind::WildEncounter,
            true,
            13,
            vec![],
            vec![titan],
        )
        .unwrap();

        for _ in 0..10 {
            let Some(ref b) = ch.active_battle else {
                break;
            };
            let action = if b.status == BattleSessionStatus::AwaitingRiskLifeChoice {
                BattleTurnAction::AcceptRiskLife
            } else {
                BattleTurnAction::Guard {
                    actor_id: "hero".into(),
                }
            };
            apply_execute_battle_action(&mut ch, &mut acc.state, action, Utc::now()).unwrap();
        }

        assert!(!ch.alive);
        assert_eq!(acc.state.generation, 2);
        let newest_fallen = acc.state.fallen_characters.last().unwrap();
        assert_eq!(newest_fallen.name, "Alden");
        assert!(!newest_fallen.skills.is_empty());
        assert!(newest_fallen.appearance_summary.is_some());

        // Companion was Incapacitated (not Dead) and can be revived via Party revival
        let comp = ch
            .party
            .members
            .iter()
            .find(|m| m.id == "lyra_vanguard")
            .unwrap();
        assert_ne!(comp.status, PartyMemberStatus::Dead);
    }

    #[test]
    fn test_factions_endings_craft_shop_and_pvp_turn_model() {
        let mut acc = test_account("105");
        let mut ch = create_test_character("105", &acc, CombatStyle::Melee);
        ch.add_orbs(5000);
        ch.defeated_bosses
            .insert(etheris_data::BossKind::AmeliaEcho);
        ch.defeated_bosses.insert(etheris_data::BossKind::Yiuricat);

        adjust_faction_reputation(&mut acc.state, FactionId::MetrolisOrder, 350, true);
        assert_eq!(
            acc.state.factions.rank(FactionId::MetrolisOrder),
            etheris_core::FactionRank::Allied
        );

        let ending_report =
            apply_claim_sandbox_ending(&ch, &mut acc.state, EndingId::BalanceKeeper).unwrap();
        assert_eq!(ending_report.ending, EndingId::BalanceKeeper);
        assert!(acc
            .state
            .unlocked_endings
            .contains(&EndingId::BalanceKeeper));

        // Craft & City Buy/Sell/Work
        ch.add_item(items::consumable::CORN, 2, None);
        ch.add_item(items::consumable::SALT, 2, None);
        let craft = apply_craft_recipe(&mut ch, &mut acc.state, "popcorn", 2).unwrap();
        assert_eq!(craft.output_quantity, 2);

        ch.travel_to(WorldRegion::Metrolis);
        let buy = apply_shop_buy(&mut ch, &acc.state, "bread", 2).unwrap();
        assert!(buy.discount_multiplier < 1.0);
        let work = apply_work_city(&mut ch).unwrap();
        assert!(work.salary >= 10);

        // PvP turn model
        let acc2 = test_account("106");
        let ch2 = create_test_character("106", &acc2, CombatStyle::Ether);
        let mut challenge = PvpChallengeModel::new(
            "105".into(),
            "Alden".into(),
            "106".into(),
            "Rival".into(),
            WorldRegion::Metrolis,
            100,
            false,
        );
        challenge.status = PvpChallengeStatus::Active;
        challenge.current_turn_user_id = Some("105".into());
        challenge.battle = Some(build_pvp_battle_session(&challenge, &ch, &ch2, 9));

        let r1 = apply_pvp_turn_on_model(
            &mut challenge,
            "105",
            BattleTurnAction::BasicAttack {
                actor_id: "hero".into(),
                target_id: "hero".into(),
            },
        )
        .unwrap();
        assert_eq!(r1.turn_executed, 1);
        assert_eq!(challenge.current_turn_user_id.as_deref(), Some("106"));
    }
}
