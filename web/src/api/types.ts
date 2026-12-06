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
}

export interface EventLogEntry {
  timestamp: string;
  kind: string;
  message: string;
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
  account: {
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
  };
  character: CharacterOverview | null;
}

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
