import type {
  AuthMeResponse,
  AutoFarmOverviewResponse,
  AutoFarmSettlement,
  BattleActionResponse,
  BattleTurnActionPayload,
  BestiaryResponse,
  CharacterActionResult,
  CharacterAppearanceInput,
  CharacterCreationOptionsResponse,
  CityActionResponse,
  CityOverviewResponse,
  CockpitResponse,
  CraftOverviewResponse,
  CreateCharacterRequest,
  DungeonsListResponse,
  EquipmentOverviewResponse,
  FactionActionResponse,
  FactionsResponse,
  GridActionResponse,
  GridMoveCommand,
  IdleSettlement,
  IdleStateResponse,
  OverviewResponse,
  PartyActionResponse,
  PartyOverviewResponse,
  PartyRow,
  PvpActionResponse,
  PvpOverviewResponse,
  QuestActionResponse,
  QuestsResponse,
  RankingsResponse,
  RelicInstance,
  SkillsOverviewResponse,
  SlayerActionResponse,
  SlayerOverviewResponse,
  WorldMapResponse,
} from './types';

export class ApiClientError extends Error {
  status: number;
  code: string;

  constructor(status: number, code: string, message: string) {
    super(message);
    this.status = status;
    this.code = code;
  }

  get isConflict(): boolean {
    return this.status === 409 || this.code === 'conflict';
  }
}

let conflictListener: (() => void) | null = null;

export function setApiConflictListener(listener: (() => void) | null): void {
  conflictListener = listener;
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(path, {
    credentials: 'include',
    headers: {
      'Content-Type': 'application/json',
      ...(init?.headers ?? {}),
    },
    ...init,
  });

  const text = await res.text();
  let data: Record<string, unknown> | null = null;
  if (text) {
    try {
      data = JSON.parse(text) as Record<string, unknown>;
    } catch {
      data = null;
    }
  }

  if (!res.ok) {
    const code = typeof data?.code === 'string' ? data.code : 'http_error';
    const message = typeof data?.error === 'string' ? data.error : `Erro HTTP ${res.status}`;
    const err = new ApiClientError(res.status, code, message);
    if (err.isConflict && conflictListener) {
      conflictListener();
    }
    throw err;
  }

  return data as T;
}

export const api = {
  get: <T>(path: string) => request<T>(path, { method: 'GET' }),
  post: <T>(path: string, body?: unknown) =>
    request<T>(path, {
      method: 'POST',
      body: body !== undefined ? JSON.stringify(body) : undefined,
    }),
};

export function buildAppearancePreviewUrl(params: Partial<CharacterAppearanceInput>): string {
  const search = new URLSearchParams();
  if (params.hair) search.set('hair', params.hair);
  if (params.eyes) search.set('eyes', params.eyes);
  if (params.eyebrow) search.set('eyebrow', params.eyebrow);
  if (params.scar) search.set('scar', params.scar);
  if (params.face_cosmetic) search.set('face_cosmetic', params.face_cosmetic);
  if (params.head_cosmetic) search.set('head_cosmetic', params.head_cosmetic);
  if (params.skin_color) search.set('skin_color', params.skin_color);
  if (params.eye_color) search.set('eye_color', params.eye_color);
  if (params.hair_color) search.set('hair_color', params.hair_color);
  return `/api/character/appearance/preview?${search.toString()}`;
}

export const gameApi = {
  // Auth & Overview
  authMe: () => api.get<AuthMeResponse>('/api/auth/me'),
  logout: () => api.post<void>('/api/auth/logout'),
  devLogin: (userId: string, username?: string) =>
    api.post<void>('/api/auth/dev-login', { user_id: userId, username }),
  getOverview: () => api.get<OverviewResponse>('/api/me/overview'),
  getCockpit: () => api.get<CockpitResponse>('/api/cockpit'),
  getRankings: (region = 'global', limit = 15) =>
    api.get<RankingsResponse>(`/api/rankings?region=${encodeURIComponent(region)}&limit=${limit}`),

  // Character Creation & Progression
  getCreationOptions: () =>
    api.get<CharacterCreationOptionsResponse>('/api/character/creation-options'),
  createCharacter: (payload: CreateCharacterRequest) =>
    api.post<{ character_id: string; message: string; cockpit: CockpitResponse }>(
      '/api/character/create',
      payload,
    ),
  rest: () => api.post<CharacterActionResult>('/api/character/rest'),
  meditate: () =>
    api.post<{ won: boolean; mental_level: string; potential: number; message: string; cockpit: CockpitResponse }>(
      '/api/character/meditate',
    ),
  train: (stat: 'strength' | 'health') =>
    api.post<CharacterActionResult>('/api/character/train', { stat }),
  study: () => api.post<CharacterActionResult>('/api/character/study'),
  claimDaily: () => api.post<CharacterActionResult>('/api/character/daily'),
  allocateItem: (itemId: string, quantity = 1) =>
    api.post<CharacterActionResult>('/api/character/allocate', { item_id: itemId, quantity }),
  deallocateItem: (itemId: string, quantity = 1) =>
    api.post<CharacterActionResult>('/api/character/deallocate', { item_id: itemId, quantity }),
  getSkills: () => api.get<SkillsOverviewResponse>('/api/character/skills'),
  learnSkill: (skillId: string) =>
    api.post<{ message: string; skills: SkillsOverviewResponse; cockpit: CockpitResponse }>(
      '/api/character/skills/learn',
      { skill_id: skillId },
    ),
  toggleSkill: (skillId: string) =>
    api.post<{ equipped: boolean; message: string; skills: SkillsOverviewResponse; cockpit: CockpitResponse }>(
      '/api/character/skills/toggle',
      { skill_id: skillId },
    ),
  toggleBlessing: (blessing: string) =>
    api.post<{ active: boolean; message: string; skills: SkillsOverviewResponse; cockpit: CockpitResponse }>(
      '/api/character/blessings/toggle',
      { blessing },
    ),

  // Grid Exploration
  moveGrid: (command: GridMoveCommand) =>
    api.post<GridActionResponse>('/api/grid/move', { command }),
  interactGrid: () => api.post<GridActionResponse>('/api/grid/interact'),
  chooseDialogue: (choiceId: string) =>
    api.post<GridActionResponse>('/api/grid/dialogue', { choice_id: choiceId }),
  campGrid: () => api.post<GridActionResponse>('/api/grid/camp'),
  waitGrid: () => api.post<GridActionResponse>('/api/grid/wait'),

  // World & Dungeons
  getWorldMap: () => api.get<WorldMapResponse>('/api/world/map'),
  travelWorld: (region: string) =>
    api.post<CharacterActionResult>('/api/world/travel', { region }),
  getDungeons: () => api.get<DungeonsListResponse>('/api/dungeons'),
  enterDungeon: (dungeonId: string) =>
    api.post<CharacterActionResult>('/api/dungeons/enter', { dungeon_id: dungeonId }),
  abandonDungeon: () => api.post<CharacterActionResult>('/api/dungeons/abandon'),

  // Combat 2.0
  startBattle: (enemyId?: string) =>
    api.post<CharacterActionResult>('/api/battle/start', enemyId ? { enemy_id: enemyId } : {}),
  battleAction: (action: BattleTurnActionPayload) =>
    api.post<BattleActionResponse>('/api/battle/action', { action }),

  // Party & Echoes
  getParty: () => api.get<PartyOverviewResponse>('/api/party'),
  recruitCompanion: (companionId: string) =>
    api.post<PartyActionResponse>('/api/party/recruit', { companion_id: companionId }),
  summonEcho: (fallenCharacterId: string) =>
    api.post<PartyActionResponse>('/api/party/summon-echo', {
      fallen_character_id: fallenCharacterId,
    }),
  swapPartySlot: (payload: { member_id: string; target_slot?: number; row?: PartyRow }) =>
    api.post<PartyActionResponse>('/api/party/swap', payload),
  dismissPartyMember: (memberId: string) =>
    api.post<PartyActionResponse>('/api/party/dismiss', { member_id: memberId }),
  healParty: (memberId?: string) =>
    api.post<PartyActionResponse>('/api/party/heal', memberId ? { member_id: memberId } : {}),

  // Quests, Factions, Endings
  getQuests: () => api.get<QuestsResponse>('/api/quests'),
  startQuest: (questId: string) =>
    api.post<QuestActionResponse>('/api/quests/start', { quest_id: questId }),
  deliverQuest: (questId: string) =>
    api.post<QuestActionResponse>('/api/quests/deliver', { quest_id: questId }),
  abandonQuest: (questId: string) =>
    api.post<QuestActionResponse>('/api/quests/abandon', { quest_id: questId }),
  getFactions: () => api.get<FactionsResponse>('/api/factions'),
  pledgeFaction: (factionId: string) =>
    api.post<FactionActionResponse>('/api/factions/pledge', { faction_id: factionId }),
  claimEnding: (endingId: string) =>
    api.post<FactionActionResponse>('/api/factions/claim-ending', { ending_id: endingId }),

  // Inventory, Craft, City
  useInventoryItem: (itemId: string, quantity = 1, targetMemberId?: string) =>
    api.post<CharacterActionResult>('/api/inventory/use', {
      item_id: itemId,
      quantity,
      target_member_id: targetMemberId,
    }),
  readLoreItem: (itemId: string) =>
    api.post<{ title: string; pages: { title: string; content: string }[]; message: string; cockpit: CockpitResponse }>(
      '/api/inventory/read',
      { item_id: itemId },
    ),
  getCraft: () => api.get<CraftOverviewResponse>('/api/craft'),
  craftItem: (outputItemId: string, quantity = 1) =>
    api.post<CharacterActionResult>('/api/craft', { output_item_id: outputItemId, quantity }),
  getCity: () => api.get<CityOverviewResponse>('/api/city'),
  cityBuy: (itemId: string, quantity = 1) =>
    api.post<CityActionResponse>('/api/city/buy', { item_id: itemId, quantity }),
  citySell: (itemId: string, quantity = 1) =>
    api.post<CityActionResponse>('/api/city/sell', { item_id: itemId, quantity }),
  cityWork: () => api.post<CityActionResponse>('/api/city/work'),

  // Slayer
  getSlayer: () => api.get<SlayerOverviewResponse>('/api/slayer'),
  slayerContract: (tier?: string) =>
    api.post<SlayerActionResponse>('/api/slayer/contract', tier ? { tier } : {}),
  slayerReroll: () => api.post<SlayerActionResponse>('/api/slayer/reroll'),
  slayerCancel: () => api.post<SlayerActionResponse>('/api/slayer/cancel'),
  slayerBuy: (itemId: string) =>
    api.post<SlayerActionResponse>('/api/slayer/buy', { item_id: itemId }),

  // Lineage & Relics
  upgradeLineage: (upgrade: string) =>
    api.post<{ display_name: string; new_rank: number; max_rank: number; cost_paid: number; remaining_points: number }>(
      '/api/lineage/upgrade',
      { upgrade },
    ),
  depositRelic: (query: string) =>
    api.post<{ relic: RelicInstance }>('/api/relics/deposit', { query }),
  withdrawRelic: (slot: number) =>
    api.post<{ relic: RelicInstance }>('/api/relics/withdraw', { slot }),

  // Idle & Equipment & AutoFarm & Bestiary
  getIdle: () => api.get<IdleStateResponse>('/api/idle'),
  startIdle: (actionId: string) => api.post<void>('/api/idle/start', { action_id: actionId }),
  claimIdle: () => api.post<IdleSettlement>('/api/idle/claim'),
  stopIdle: () => api.post<IdleSettlement>('/api/idle/stop'),
  spendMastery: (profession: string, actionId: string, amount: number) =>
    api.post<{ profession: string; action_id: string; node_level_before: number; node_level_after: number }>(
      '/api/mastery/spend',
      { profession, action_id: actionId, amount },
    ),
  getEquipment: () => api.get<EquipmentOverviewResponse>('/api/equipment'),
  equipItem: (query: string) =>
    api.post<{ equipped_label: string; slot: string }>('/api/equipment/equip', { query }),
  unequipSlot: (slot: string) =>
    api.post<{ removed_label: string; slot: string }>('/api/equipment/unequip', { slot }),
  forgeItem: (itemId: string, quantity = 1) =>
    api.post<{ display_name: string; quantity_forged: number; xp_gained: number }>(
      '/api/equipment/forge',
      { item_id: itemId, quantity },
    ),
  refineSlot: (slot: string) =>
    api.post<{ item_label: string; new_level: number }>('/api/equipment/refine', { slot }),
  enchantSlot: (slot: string, enchantment: string) =>
    api.post<{ item_label: string; enchantment_name: string }>('/api/equipment/enchant', {
      slot,
      enchantment,
    }),
  getAutoFarm: () => api.get<AutoFarmOverviewResponse>('/api/autofarm'),
  startAutoFarm: (payload: {
    target: string;
    food_item_id: string | null;
    safety_threshold_pct: number;
    risky_mode: boolean;
  }) =>
    api.post<{ session: { target: { display_name: string } } }>('/api/autofarm/start', payload),
  claimAutoFarm: () => api.post<AutoFarmSettlement>('/api/autofarm/claim'),
  stopAutoFarm: () => api.post<AutoFarmSettlement>('/api/autofarm/stop'),
  getBestiary: () => api.get<BestiaryResponse>('/api/bestiary'),

  // Social & PvP
  sendSocial: (payload: {
    target_user_id: string;
    kind: 'orbs' | 'item';
    amount?: number;
    item_id?: string;
  }) => api.post<CharacterActionResult>('/api/social/send', payload),
  getPvp: () => api.get<PvpOverviewResponse>('/api/pvp'),
  createPvpChallenge: (payload: { target_user_id: string; wager_orbs?: number; casual?: boolean }) =>
    api.post<PvpActionResponse>('/api/pvp/challenge', payload),
  acceptPvpChallenge: (challengeId: string) =>
    api.post<PvpActionResponse>('/api/pvp/accept', { challenge_id: challengeId }),
  declinePvpChallenge: (challengeId: string) =>
    api.post<PvpActionResponse>('/api/pvp/decline', { challenge_id: challengeId }),
  pvpTurn: (matchId: string, action: BattleTurnActionPayload) =>
    api.post<PvpActionResponse>('/api/pvp/turn', { match_id: matchId, action }),
};
