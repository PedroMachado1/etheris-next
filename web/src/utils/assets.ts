const KNOWN_SCENES = new Set([
  'plains',
  'forest',
  'swamp',
  'savannah',
  'desert',
  'mountains',
  'tundra',
  'ethereal_forest',
  'city',
  'dungeon_crypt',
  'dungeon_rift',
  'citadel',
]);

const KNOWN_ENEMIES = new Set([
  'garhyan',
  'agorath',
  'orsinium',
  'ethria',
  'diabolius',
  'vastorrant',
  'amelia_echo',
  'yiuricat',
  'beast',
  'undead_skeleton',
  'bandit',
  'golem',
  'elemental_ether',
  'desert_mummy',
  'frost_creature',
  'npc_merchant',
]);

const KNOWN_PORTRAITS = new Set([
  'lyra_vanguard',
  'kaelen_stalker',
  'yvesa_arcanist',
  'drson_breaker',
  'mirela_herbalist',
  'tharek_nomad',
  'seraphina_knight',
  'nyx_apostate',
]);

export function resolveSceneAssetUrl(sceneKey?: string | null): string {
  const key = (sceneKey ?? 'plains').toLowerCase();
  if (KNOWN_SCENES.has(key)) {
    return `/assets/scenes/${key}.png`;
  }
  return '/assets/scenes/plains.png';
}

export function resolveEnemyAssetUrl(spriteKey?: string | null, explicitUrl?: string | null): string {
  if (explicitUrl && explicitUrl.startsWith('/')) {
    return explicitUrl;
  }
  const key = (spriteKey ?? '').toLowerCase();
  if (KNOWN_ENEMIES.has(key)) {
    return `/assets/enemies/${key}.png`;
  }
  if (key.includes('diabolius')) return '/assets/enemies/diabolius.png';
  if (key.includes('vastorrant')) return '/assets/enemies/vastorrant.png';
  if (key.includes('amelia')) return '/assets/enemies/amelia_echo.png';
  if (key.includes('yiuricat')) return '/assets/enemies/yiuricat.png';
  if (key.includes('garhyan')) return '/assets/enemies/garhyan.png';
  if (key.includes('agorath')) return '/assets/enemies/agorath.png';
  if (key.includes('orsinium')) return '/assets/enemies/orsinium.png';
  if (key.includes('ethria')) return '/assets/enemies/ethria.png';
  if (key.includes('npc') || key.includes('merchant')) return '/assets/enemies/npc_merchant.png';
  if (key.includes('skeleton') || key.includes('undead') || key.includes('ghost')) {
    return '/assets/enemies/undead_skeleton.png';
  }
  if (key.includes('mummy') || key.includes('desert') || key.includes('scorpion')) {
    return '/assets/enemies/desert_mummy.png';
  }
  if (key.includes('frost') || key.includes('ice')) return '/assets/enemies/frost_creature.png';
  if (key.includes('golem')) return '/assets/enemies/golem.png';
  if (key.includes('ether') || key.includes('astral') || key.includes('rift')) {
    return '/assets/enemies/elemental_ether.png';
  }
  if (key.includes('bandit') || key.includes('raider') || key.includes('marauder') || key.includes('looter')) {
    return '/assets/enemies/bandit.png';
  }
  return '/assets/enemies/beast.png';
}

export function resolvePortraitUrl(
  origin: 'hero' | 'companion' | 'lineage_echo',
  portraitKey?: string | null,
  explicitUrl?: string | null,
  version?: number,
): string {
  if (explicitUrl && (explicitUrl.startsWith('/assets/') || explicitUrl.startsWith('/api/'))) {
    return explicitUrl;
  }
  if (origin === 'companion' && portraitKey && KNOWN_PORTRAITS.has(portraitKey)) {
    return `/assets/portraits/${portraitKey}.png`;
  }
  if (origin === 'hero' || origin === 'lineage_echo') {
    const suffix = version !== undefined ? `?v=${version}` : '';
    return `/api/me/avatar.png${suffix}`;
  }
  return '/assets/portraits/lyra_vanguard.png';
}
