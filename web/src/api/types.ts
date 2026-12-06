export interface SessionUser {
  user_id: string;
  username: string;
  avatar_url: string | null;
  exp: number;
}

export interface AuthMeResponse {
  authenticated: boolean;
  user: SessionUser | null;
  oauth_configured: boolean;
  dev_login_enabled: boolean;
}

export interface StatAttribute {
  value: number;
  max: number;
}

export interface GearStats {
  physical_attack: number;
  ranged_attack: number;
  ether_attack: number;
  defense: number;
  damage_reduction_pct: number;
  resistance_bonus: number;
  vitality_bonus: number;
  ether_bonus: number;
  accuracy_bonus: number;
  crit_chance_pct: number;
  ether_regen_bonus: number;
}

export interface RelicInstance {
  id: string;
  item_identifier: string;
  display_name: string;
  rarity: string;
  passive_description: string;
  slot: string;
  stats: GearStats;
}

export interface LineageUpgrade {
  key: string;
  display_name: string;
  emoji: string;
  description: string;
  current_rank: number;
  max_rank: number;
  next_cost: number | null;
}

export interface FallenCharacterSummary {
  character_id: string;
  name: string;
  generation: number;
  power_level: number;
  age: number;
  cause: string;
  defeated_bosses: string[];
  died_at: string;
  points_awarded: number;
  style?: string;
  skills?: string[];
  appearance_summary?: string | null;
}

export interface EventLogEntry {
  timestamp: string;
  kind: string;
  message: string;
}

export type FactionKey =
  | 'metrolis_order'
  | 'shredders'
  | 'ether_guardians'
  | 'abnegation_cult';

export type FactionRankKey =
  | 'Hostile'
  | 'Unfriendly'
  | 'Neutral'
  | 'Friendly'
  | 'Allied'
  | 'Exalted';

export interface FactionStandingDto {
  id: FactionKey;
  display_name: string;
  emoji: string;
  description: string;
  headquarters_region: string;
  reputation: number;
  min_reputation: number;
  max_reputation: number;
  rank: FactionRankKey;
  rank_label: string;
  discount_multiplier: number;
  pledged: boolean;
  rival_name: string | null;
}

export interface AccountOverviewDto {
  generation: number;
  lineage_points: number;
  extra_offline_hours: number;
  xp_multiplier_bonus: number;
  starting_orbs: number;
  offline_cap_hours: number;
  max_relic_vault_slots: number;
  upgrades: LineageUpgrade[];
  relic_vault: RelicInstance[];
  fallen_characters: FallenCharacterSummary[];
  event_log: EventLogEntry[];
  factions?: FactionStandingDto[];
  pledged_faction?: FactionKey | null;
  unlocked_endings?: string[];
}

export interface CharacterOverview {
  id: string;
  name: string;
  generation: number;
  pl: number;
  orbs: number;
  age: number;
  region: string;
  region_name: string;
  biome_name: string;
  action_points: number;
  max_action_points: number;
  resistance: StatAttribute;
  vitality: StatAttribute;
  ether: StatAttribute;
  strength_level: number;
  health_level: number;
  intelligence_level: number;
  knowledge_points: number;
  relic_bag: RelicInstance[];
  has_active_idle: boolean;
  has_active_autofarm: boolean;
  version: number;
}

export interface OverviewResponse {
  account: AccountOverviewDto;
  character: CharacterOverview | null;
}

// --- Unified Cockpit & Live Cross-Sync ---

export type UiInventoryCategory = 'weapons' | 'armor' | 'apparel' | 'potions';

export interface CockpitInventoryItemDto {
  item_id: string;
  query_key: string;
  display_name: string;
  category: UiInventoryCategory;
  quantity: number;
  stackable: boolean;
  slot_key: string | null;
  slot_name: string | null;
  tier: number;
  refine_level: number;
  enchantment: string | null;
  is_equipable: boolean;
  usable_out_of_battle: boolean;
  usable_in_battle: boolean;
  is_lore: boolean;
  heal_amount: number;
  ether_amount: number;
  sell_price: number;
  battle_allocated_qty: number;
  description: string;
  delta_lines: string[];
  stats: GearStats | null;
}

export interface BattleAllocatedItemDto {
  item_id: string;
  display_name: string;
  quantity: number;
  heal_amount: number;
  ether_amount: number;
}

export type PartyRow = 'Frontline' | 'Backline';
export type PartyMemberOriginKind = 'hero' | 'companion' | 'lineage_echo';
export type PartyMemberStatus = 'Ready' | 'Incapacitated' | 'Dead';
export type CombatStyleKey = 'Melee' | 'Ranged' | 'Ether';

export interface PartyMemberDto {
  slot: number;
  id: string;
  name: string;
  title?: string;
  origin: PartyMemberOriginKind;
  origin_ref_id?: string | null;
  generation?: number | null;
  row: PartyRow;
  status: PartyMemberStatus;
  style: CombatStyleKey;
  level: number;
  resistance: StatAttribute;
  vitality: StatAttribute;
  ether: StatAttribute;
  attack_power: number;
  defense: number;
  skills: string[];
  skill_labels?: string[];
  portrait_url: string;
  portrait_key: string | null;
  equipped_weapon_id?: string | null;
  last_damage_taken?: number | null;
}

export interface PartyStateDto {
  max_size: number;
  hero_slot: number;
  frontline_stands: boolean;
  active_combo_hint: string | null;
  members: PartyMemberDto[];
}

export type CardinalDirection = 'North' | 'East' | 'South' | 'West';
export type GridMoveCommand =
  | 'Forward'
  | 'Backward'
  | 'StrafeLeft'
  | 'StrafeRight'
  | 'TurnLeft'
  | 'TurnRight';

export type GridTileKind =
  | 'Void'
  | 'Floor'
  | 'Door'
  | 'Chest'
  | 'Campfire'
  | 'Trap'
  | 'Npc'
  | 'Encounter'
  | 'DungeonEntrance'
  | 'BossLair'
  | 'Exit';

export interface GridTileViewDto {
  x: number;
  y: number;
  kind: GridTileKind;
  discovered: boolean;
  poi_label: string | null;
  poi_consumed: boolean;
}

export interface FirstPersonSliceDto {
  depth: number;
  center_tile: GridTileKind;
  left_wall: boolean;
  right_wall: boolean;
  poi_label: string | null;
  poi_consumed: boolean;
}

export interface DialogueChoiceDto {
  id: string;
  label: string;
  faction_hint?: string | null;
  starts_battle?: boolean;
  heals_party?: boolean;
}

export interface ActiveDialogueDto {
  poi_id: string;
  npc_id: string;
  npc_name: string;
  faction: FactionKey | null;
  faction_name: string | null;
  node_id: string;
  text: string;
  choices: DialogueChoiceDto[];
}

export interface GridPoiSummaryDto {
  id: string;
  kind: GridTileKind;
  label: string;
  consumed: boolean;
  dungeon_id: string | null;
  action_label: string | null;
}

export interface GridSessionDto {
  blueprint_id: string;
  title: string;
  mode: 'region' | 'dungeon';
  mode_key: string;
  scene_asset_key: string;
  width: number;
  height: number;
  player_x: number;
  player_y: number;
  facing: CardinalDirection;
  steps_taken: number;
  tiles: GridTileViewDto[];
  corridor_slices: FirstPersonSliceDto[];
  active_dialogue: ActiveDialogueDto | null;
  nearby_poi: GridPoiSummaryDto | null;
}

export type BattleSessionStatus =
  | 'Ongoing'
  | 'AwaitingRiskLifeChoice'
  | 'Victory'
  | 'DefeatHeroPermadeath'
  | 'Fled';

export type CombatLogKind =
  | 'Damage'
  | 'Heal'
  | 'Status'
  | 'Combo'
  | 'Xp'
  | 'Loot'
  | 'Quest'
  | 'Dialogue'
  | 'System';

export interface CombatLogLineDto {
  turn: number;
  kind: CombatLogKind;
  text: string;
}

export interface StatusEffectDto {
  kind: string;
  display_name: string;
  potency: number;
  remaining_turns: number;
}

export interface BattleFighterDto {
  id: string;
  name: string;
  is_ally: boolean;
  slot: number;
  origin: PartyMemberOriginKind | null;
  row: PartyRow;
  style: CombatStyleKey;
  resistance: StatAttribute;
  vitality: StatAttribute;
  ether: StatAttribute;
  barrier: StatAttribute;
  overload: number;
  balance: number;
  composure: string;
  attack_power: number;
  defense: number;
  skills: string[];
  skill_labels?: string[];
  blessings: string[];
  statuses: StatusEffectDto[];
  guarding: boolean;
  intent_hint: string | null;
  sprite_key: string;
  sprite_url: string;
  status: PartyMemberStatus;
}

export interface PartyComboDto {
  key: string;
  display_name: string;
  description: string;
}

export interface BattleRewardSummaryDto {
  orbs: number;
  xp: number;
  items: [string, number][];
  boss_defeated: string | null;
  enemy_ids_defeated: string[];
}

export interface BattleSessionDto {
  session_id: string;
  kind: string;
  kind_label: string;
  dungeon_wave?: { current: number; total: number } | null;
  turn: number;
  status: BattleSessionStatus;
  has_consequences: boolean;
  anomalies: string[];
  allies: BattleFighterDto[];
  enemies: BattleFighterDto[];
  log: CombatLogLineDto[];
  last_combo: PartyComboDto | null;
  reward_summary: BattleRewardSummaryDto | null;
  risk_life_used: boolean;
}

export type NarrativeKind =
  | 'damage'
  | 'hit'
  | 'heal'
  | 'status'
  | 'combo'
  | 'xp'
  | 'loot'
  | 'quest'
  | 'dialogue'
  | 'craft'
  | 'idle'
  | 'death'
  | 'system';

export interface NarrativeLogEntryDto {
  id: string;
  timestamp: string;
  kind: NarrativeKind;
  text: string;
}

export interface CockpitCharacterDto extends CharacterOverview {
  provisions: number;
  active_style: CombatStyleKey;
  combat_styles: {
    melee_level: number;
    ranged_level: number;
    ether_level: number;
  };
  active_blessings: string[];
  equipped_skills: string[];
  learned_skills: string[];
  personalities: string[];
  mental_level: string;
  potential: number;
  karma: number;
  strength_xp: number;
  health_xp: number;
  intelligence_xp: number;
  knowledge_xp: number;
  is_city: boolean;
  scene_asset_key: string;
  equipped_slots: EquipmentSlotDto[];
}

export interface CockpitResponse {
  server_time: string;
  account: AccountOverviewDto;
  character: CockpitCharacterDto | null;
  inventory: CockpitInventoryItemDto[];
  battle_inventory: BattleAllocatedItemDto[];
  party: PartyStateDto | null;
  grid: GridSessionDto | null;
  battle: BattleSessionDto | null;
  narrative_log: NarrativeLogEntryDto[];
  slayer_summary: {
    level: number;
    coins: number;
    active_contract: ActiveSlayerContractDto | null;
  } | null;
  active_quests_count: number;
  can_claim_daily: boolean;
  daily_cooldown_remaining_secs: number;
}

export interface StateStreamEventPayload {
  version: number;
  character_id: string | null;
  reason: string;
  timestamp: string;
}

// --- Character Creation & Progression ---

export interface PersonalityOptionDto {
  key: string;
  display_name: string;
  description: string;
  exclusive_keys: string[];
  initial_skill: string;
}

export interface CombatStyleOptionDto {
  key: CombatStyleKey;
  display_name: string;
  emoji: string;
  description: string;
}

export interface CharacterCreationOptionsResponse {
  personalities: PersonalityOptionDto[];
  combat_styles: CombatStyleOptionDto[];
  appearance_options: {
    hairs: string[];
    eyes: string[];
    eyebrows: string[];
    scars: string[];
    face_cosmetics: string[];
    head_cosmetics: string[];
    skin_colors: string[];
    eye_colors: string[];
    hair_colors: string[];
  };
  lineage_summary: {
    generation: number;
    lineage_points: number;
    starting_orbs: number;
    offline_cap_hours: number;
    unlocked_endings: string[];
    bonus_summary: string[];
  };
}

export interface CharacterAppearanceInput {
  hair: string;
  eyes: string;
  eyebrow: string;
  scar: string | null;
  face_cosmetic: string;
  head_cosmetic: string;
  skin_color: string;
  eye_color: string;
  hair_color: string;
}

export interface CreateCharacterRequest {
  name: string;
  personalities: string[];
  combat_style: CombatStyleKey;
  appearance: CharacterAppearanceInput;
}

export interface CharacterActionResult {
  message: string;
  cockpit: CockpitResponse;
}

export interface SkillDto {
  id: string;
  display_name: string;
  description: string;
  style: CombatStyleKey;
  ether_cost: number;
  knowledge_cost: number;
  equipped: boolean;
  learned: boolean;
  can_learn: boolean;
}

export interface EtherBlessingDto {
  key: string;
  display_name: string;
  emoji: string;
  description: string;
  ether_per_turn: number;
  active: boolean;
}

export interface SkillsOverviewResponse {
  knowledge_points: number;
  knowledge_xp: number;
  equipped_skills: SkillDto[];
  learned_skills: SkillDto[];
  learnable_skills: SkillDto[];
  active_blessings: string[];
  all_blessings: EtherBlessingDto[];
  max_active_blessings: number;
}

// --- Grid & Battle Actions ---

export interface GridStepEventDto {
  kind: string;
  label: string;
  detail: string | null;
}

export interface GridActionResponse {
  moved?: boolean;
  turned?: boolean;
  closed?: boolean;
  events?: GridStepEventDto[];
  message: string;
  cockpit: CockpitResponse;
}

export type BattleTurnActionPayload =
  | { type: 'BasicAttack'; actor_id: string; target_id: string }
  | { type: 'UseSkill'; actor_id: string; skill_id: string; target_id: string }
  | { type: 'Guard'; actor_id: string }
  | { type: 'UseItem'; actor_id: string; item_id: string; target_id: string }
  | { type: 'SwapRow'; actor_id: string }
  | { type: 'ToggleBlessing'; actor_id: string; blessing: string }
  | { type: 'AcceptRiskLife' }
  | { type: 'RefuseRiskLifeFlee' }
  | { type: 'Flee' };

export interface BattleActionResponse {
  turn_executed: number;
  status: BattleSessionStatus;
  combo_triggered: string | null;
  hero_died_permadeath: boolean;
  message: string;
  cockpit: CockpitResponse;
}

// --- World Map & Dungeons ---

export interface WorldRegionNodeDto {
  key: string;
  display_name: string;
  biome: string;
  biome_emoji: string;
  scene_asset_key: string;
  recommended_pl: number;
  coords: [number, number];
  first_travel_price: number;
  after_travel_price: number;
  effective_price: number;
  visited: boolean;
  is_city: boolean;
  is_current: boolean;
  faction: FactionKey | null;
  faction_name: string | null;
  neighbors: {
    up: string | null;
    down: string | null;
    left: string | null;
    right: string | null;
  };
}

export interface WorldMapResponse {
  current_region: string;
  orbs: number;
  pl: number;
  regions: WorldRegionNodeDto[];
}

export interface DungeonDto {
  id: string;
  display_name: string;
  emoji: string;
  tier: number;
  region: string;
  region_name: string;
  recommended_pl: number;
  ap_cost: number;
  anomaly: string;
  waves_count: number;
  cleared: boolean;
  kills: number;
  relic_boss_key: string;
  can_enter_here: boolean;
}

export interface ActiveDungeonInfoDto {
  dungeon_id: string;
  display_name: string;
  current_wave: number;
  total_waves: number;
}

export interface DungeonsListResponse {
  current_region: string;
  action_points: number;
  active_dungeon: ActiveDungeonInfoDto | null;
  dungeons: DungeonDto[];
}

// --- Party & Companions ---

export interface CompanionCatalogDto {
  id: string;
  name: string;
  title: string;
  style: CombatStyleKey;
  preferred_row: PartyRow;
  starting_region: string;
  starting_region_name: string;
  lore: string;
  skills: string[];
  base_resistance: number;
  base_vitality: number;
  base_ether: number;
  base_attack: number;
  base_defense: number;
  recruit_cost_orbs: number;
  faction_affinity: FactionKey | null;
  portrait_url: string;
  unlocked: boolean;
  unlock_reason: string;
  recruited: boolean;
  in_party: boolean;
}

export interface FallenEchoOptionDto {
  character_id: string;
  name: string;
  generation: number;
  power_level: number;
  style: CombatStyleKey;
  skills: string[];
  appearance_summary: string | null;
  summon_cost_orbs: number;
  in_party: boolean;
  summoned_before: boolean;
}

export interface PartyOverviewResponse {
  party: PartyStateDto;
  companions: CompanionCatalogDto[];
  fallen_echoes: FallenEchoOptionDto[];
  orbs: number;
  current_region: string;
}

export interface PartyActionResponse {
  message: string;
  party: PartyOverviewResponse;
  cockpit: CockpitResponse;
}

// --- Quests, Factions, Endings ---

export interface QuestObjectiveDto {
  id: string;
  description: string;
  current: number;
  required: number;
  done: boolean;
}

export interface QuestDto {
  id: string;
  title: string;
  category: string;
  category_emoji: string;
  scope: string;
  description: string;
  status: 'active' | 'available' | 'completed' | 'locked';
  locked_reason: string | null;
  can_deliver: boolean;
  objectives: QuestObjectiveDto[];
  rewards_summary: string[];
}

export interface QuestsResponse {
  quests: QuestDto[];
}

export interface QuestActionResponse {
  message: string;
  quests: QuestsResponse;
  cockpit: CockpitResponse;
}

export interface EndingStatusDto {
  id: string;
  display_name: string;
  emoji: string;
  summary: string;
  lineage_bonus_description: string;
  unlocked: boolean;
  eligible: boolean;
  missing_requirements: string[];
}

export interface FactionsResponse {
  factions: FactionStandingDto[];
  pledged_faction: FactionKey | null;
  endings: EndingStatusDto[];
  unlocked_endings: string[];
  lineage_ending_bonuses: string[];
}

export interface FactionActionResponse {
  message: string;
  factions: FactionsResponse;
  cockpit: CockpitResponse;
}

// --- City, Craft, Slayer, Social, PvP ---

export interface CraftIngredientDto {
  item_id: string;
  display_name: string;
  quantity: number;
  available: number;
}

export interface CraftRecipeDto {
  output_item_id: string;
  display_name: string;
  output_quantity: number;
  ingredients: CraftIngredientDto[];
  can_craft: boolean;
}

export interface CraftOverviewResponse {
  recipes: CraftRecipeDto[];
}

export interface CityShopItemDto {
  item_id: string;
  display_name: string;
  category: UiInventoryCategory;
  base_price: number;
  effective_price: number;
  description: string;
  owned: number;
}

export interface CitySellableItemDto {
  item_id: string;
  display_name: string;
  category: UiInventoryCategory;
  quantity: number;
  unit_sell_price: number;
}

export interface CityOverviewResponse {
  is_city: boolean;
  region_name: string;
  discount_multiplier: number;
  sell_multiplier: number;
  work_ap_cost: number;
  work_wage_range: [number, number];
  work_cooldown_secs: number;
  shop_items: CityShopItemDto[];
  sellable_items: CitySellableItemDto[];
}

export interface CityActionResponse {
  orbs_gained?: number;
  message: string;
  city: CityOverviewResponse;
  cockpit: CockpitResponse;
}

export interface ActiveSlayerContractDto {
  enemy_id: string;
  enemy_name: string;
  tier: string;
  region: string;
  region_name: string;
  required_kills: number;
  progress: number;
  coin_reward: number;
  xp_reward: number;
  hazard: string | null;
}

export interface SlayerTierInfoDto {
  key: string;
  display_name: string;
  emoji: string;
  required_level: number;
  required_pl: number;
  unlocked: boolean;
}

export interface SlayerShopItemDto {
  item_id: string;
  display_name: string;
  coin_cost: number;
  quantity: number;
  description: string;
  affordable: boolean;
}

export interface SlayerOverviewResponse {
  level: number;
  xp: number;
  next_level_xp: number;
  coins: number;
  completed_contracts: number;
  streak: number;
  reroll_cost: number;
  active_contract: ActiveSlayerContractDto | null;
  tiers: SlayerTierInfoDto[];
  shop_items: SlayerShopItemDto[];
}

export interface SlayerActionResponse {
  message: string;
  slayer: SlayerOverviewResponse;
  cockpit: CockpitResponse;
}

export interface PvpChallengeDto {
  id: string;
  challenger_user_id: string;
  challenger_name: string;
  target_user_id: string;
  target_name: string;
  wager_orbs: number;
  casual: boolean;
  status: 'pending' | 'active' | 'finished' | 'declined';
  created_at: string;
  is_incoming: boolean;
}

export interface PvpMatchDto {
  match_id: string;
  opponent_user_id: string;
  opponent_name: string;
  is_my_turn: boolean;
  battle: BattleSessionDto;
}

export interface PvpOverviewResponse {
  challenges: PvpChallengeDto[];
  active_match: PvpMatchDto | null;
}

export interface PvpActionResponse {
  message: string;
  pvp: PvpOverviewResponse;
  cockpit?: CockpitResponse;
}

// --- Existing Idle, Equipment, AutoFarm, Bestiary, Rankings ---

export interface IdleInput {
  item_id: string;
  quantity: number;
  available: number;
}

export interface ProfessionAction {
  id: string;
  display_name: string;
  required_level: number;
  base_interval_ms: number;
  effective_interval_ms: number;
  base_xp: number;
  output_item_id: string;
  output_quantity: number;
  inputs: IdleInput[];
  node_mastery_level: number;
  available_in_region: boolean;
  level_met: boolean;
  has_inputs: boolean;
}

export interface ProfessionInfo {
  key: string;
  display_name: string;
  emoji: string;
  category: string;
  level: number;
  xp: number;
  next_level_xp: number;
  pool_xp: number;
  max_pool_xp: number;
  pool_percent: number;
  checkpoints_unlocked: number[];
  actions: ProfessionAction[];
}

export interface IdleSettlement {
  action_id: string;
  action_name: string;
  profession: string;
  region: string;
  elapsed_seconds: number;
  effective_elapsed_seconds: number;
  offline_cap_hours: number;
  hit_offline_cap: boolean;
  cycles_completed: number;
  preserved_cycles: number;
  doubled_cycles: number;
  consumed_items: [string, number][];
  produced_items: [string, number][];
  xp_gained: number;
  level_before: number;
  level_after: number;
  node_mastery_level_before: number;
  node_mastery_level_after: number;
  pool_percent_after: number;
  stop_reason: string | null;
  session_still_active: boolean;
}

export interface IdleStateResponse {
  region: string;
  biome: string;
  offline_cap_hours: number;
  active_session: {
    profession: string;
    action_id: string;
    region: string;
    started_at: string;
    last_settled_at: string;
  } | null;
  preview: IdleSettlement | null;
  professions: ProfessionInfo[];
}

export interface MaterialCost {
  item_id: string;
  quantity: number;
  available: number;
}

export interface RefineCost {
  orbs: number;
  materials: MaterialCost[];
}

export interface EquippedItemDto {
  kind: string;
  item_id: string;
  display_name: string;
  label: string;
  tier: number;
  refine_level: number;
  enchantment: string | null;
  stats: GearStats;
  passive_description: string | null;
  next_refine_cost: RefineCost | null;
}

export interface EquipmentSlotDto {
  slot_key: string;
  slot_name: string;
  slot_emoji: string;
  item: EquippedItemDto | null;
}

export interface InventoryGearDto {
  query_key: string;
  item_id: string;
  display_name: string;
  slot_key: string;
  slot_name: string;
  kind: string;
  tier: number;
  quantity: number;
  refine_level: number;
  enchantment: string | null;
  stats: GearStats;
  delta_lines: string[];
}

export interface ForgeableDto {
  item_id: string;
  display_name: string;
  slot_key: string;
  slot_name: string;
  tier: number;
  style: string | null;
  stats: GearStats;
  profession: string;
  required_level: number;
  inputs: MaterialCost[];
  can_forge: boolean;
}

export interface EnchantmentOptionDto {
  key: string;
  display_name: string;
  emoji: string;
  description: string;
  bonus_stats: GearStats;
  cost: RefineCost;
}

export interface EquipmentOverviewResponse {
  orbs: number;
  smithing_level: number;
  alchemy_level: number;
  active_style: string;
  total_stats: GearStats;
  combat_power_score: number;
  slots: EquipmentSlotDto[];
  inventory_gear: InventoryGearDto[];
  forgeable: ForgeableDto[];
  enchantments: EnchantmentOptionDto[];
}

export interface AutoFarmSettlement {
  target_name: string;
  target_key: string;
  risky_mode: boolean;
  elapsed_seconds: number;
  effective_elapsed_seconds: number;
  offline_cap_hours: number;
  hit_offline_cap: boolean;
  kills_completed: number;
  orbs_gained: number;
  xp_gained: number;
  style_xp_gained: number;
  combat_style: string;
  style_level_before: number;
  style_level_after: number;
  items_looted: [string, number][];
  relics_obtained: RelicInstance[];
  slayer_completed: string | null;
  food_item_id: string | null;
  food_consumed: number;
  ending_resistance: number;
  ending_vitality: number;
  stop_reason: string | null;
  session_still_active: boolean;
  died_in_risky_mode: boolean;
}

export interface AutoFarmOverviewResponse {
  active_session: {
    target: {
      target_key: string;
      display_name: string;
      combat_style: string;
      waves: number;
    };
    food_item_id: string | null;
    food_heal_amount: number;
    safety_threshold_pct: number;
    risky_mode: boolean;
    started_at: string;
    last_settled_at: string;
  } | null;
  preview: AutoFarmSettlement | null;
  available_targets: {
    target_key: string;
    query: string;
    display_name: string;
    kind: string;
    kills: number;
  }[];
  available_foods: {
    item_id: string;
    display_name: string;
    emoji: string;
    quantity: number;
    heal_amount: number;
  }[];
  character_resistance: number;
  character_max_resistance: number;
  character_vitality: number;
  offline_cap_hours: number;
}

export interface BestiaryResponse {
  overview: {
    discovered_enemies: number;
    total_enemies: number;
    defeated_bosses: number;
    total_bosses: number;
    cleared_dungeons: number;
    total_dungeons: number;
    autofarm_unlocked_count: number;
    total_kills: number;
    completion_pct: number;
  };
  enemies: {
    id: string;
    name: string;
    is_boss: boolean;
    combat_style: string;
    regions: string[];
    discovered: boolean;
    kills: number;
    auto_farm_unlocked: boolean;
    discovered_drops: string[];
    resistances: string[];
    weaknesses: string[];
  }[];
  dungeons: {
    id: string;
    display_name: string;
    emoji: string;
    tier: number;
    recommended_pl: number;
    region: string;
    cleared: boolean;
    kills: number;
    auto_farm_unlocked: boolean;
    relic_boss_key: string;
  }[];
  lore: {
    id: string;
    title: string;
    summary: string;
    discovered: boolean;
  }[];
}

export interface RankingEntry {
  rank: number;
  name: string;
  pl: number;
  orbs: number;
  generation: number;
  region: string;
  age: number;
}

export interface RankingsResponse {
  region: string;
  available_regions: { key: string; label: string }[];
  pl_ranking: RankingEntry[];
  orbs_ranking: RankingEntry[];
}
