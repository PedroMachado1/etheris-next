import { useEffect, useState } from 'react';
import { Flame, ShieldAlert, Sparkles, Swords, Users } from 'lucide-react';
import type {
  BattleAllocatedItemDto,
  BattleFighterDto,
  BattleSessionDto,
  BattleTurnActionPayload,
  GridSessionDto,
} from '../api/types';
import { resolveEnemyAssetUrl, resolveSceneAssetUrl } from '../utils/assets';
import { PixelIcon } from './PixelIcon';

interface FirstPersonViewportProps {
  sceneKey: string;
  regionName: string;
  grid: GridSessionDto | null;
  battle: BattleSessionDto | null;
  battleInventory: BattleAllocatedItemDto[];
  selectedActorId: string | null;
  busy: boolean;
  onSelectActor: (actorId: string) => void;
  onBattleAction: (action: BattleTurnActionPayload) => Promise<void>;
  onStartWildBattle: () => Promise<void>;
  onGridInteract: () => Promise<void>;
  onDialogueChoice: (choiceId: string) => Promise<void>;
  onSyncAfterBattleEnd: () => Promise<unknown>;
}

function MiniBar({
  label,
  value,
  max,
  fillClass,
}: {
  label: string;
  value: number;
  max: number;
  fillClass: string;
}) {
  const safeMax = Math.max(1, max);
  const pct = Math.max(0, Math.min(100, Math.round((value / safeMax) * 100)));
  return (
    <div className="space-y-0.5">
      <div className="flex justify-between text-[11px] leading-none text-[#efe4cc]">
        <span className="font-pixel text-[9px] uppercase">{label}</span>
        <span className="tabular-nums">
          {value}/{max}
        </span>
      </div>
      <div className="h-2 bg-[#090c12] border border-black overflow-hidden">
        <div className={`h-full transition-all duration-200 ${fillClass}`} style={{ width: `${pct}%` }} />
      </div>
    </div>
  );
}

export function FirstPersonViewport({
  sceneKey,
  regionName,
  grid,
  battle,
  battleInventory,
  selectedActorId,
  busy,
  onSelectActor,
  onBattleAction,
  onStartWildBattle,
  onGridInteract,
  onDialogueChoice,
  onSyncAfterBattleEnd,
}: FirstPersonViewportProps) {
  const [stepAnimKey, setStepAnimKey] = useState(0);
  const [selectedEnemyId, setSelectedEnemyId] = useState<string | null>(null);
  const [subMenu, setSubMenu] = useState<'none' | 'skills' | 'items'>('none');
  const [sceneLoadFailed, setSceneLoadFailed] = useState(false);

  const effectiveSceneKey = grid?.scene_asset_key ?? sceneKey;
  const sceneUrl = resolveSceneAssetUrl(effectiveSceneKey);

  useEffect(() => {
    setSceneLoadFailed(false);
  }, [sceneUrl]);

  useEffect(() => {
    if (grid?.steps_taken !== undefined) {
      setStepAnimKey((k) => k + 1);
    }
  }, [grid?.steps_taken, grid?.player_x, grid?.player_y, grid?.facing]);

  const aliveEnemies: BattleFighterDto[] =
    battle?.enemies.filter((e) => e.vitality.value > 0 && e.status !== 'Dead') ?? [];
  const primaryEnemy: BattleFighterDto | null =
    aliveEnemies.find((e) => e.id === selectedEnemyId) ??
    aliveEnemies[0] ??
    battle?.enemies[0] ??
    null;

  const readyAllies: BattleFighterDto[] =
    battle?.allies.filter((a) => a.status === 'Ready' && a.vitality.value > 0) ?? [];
  const activeActor: BattleFighterDto | null =
    readyAllies.find((a) => a.id === selectedActorId) ?? readyAllies[0] ?? null;

  const depth1 = grid?.corridor_slices?.[0] ?? null;
  const dialogue = !battle ? grid?.active_dialogue ?? null : null;
  const nearbyPoi = !battle && !dialogue ? grid?.nearby_poi ?? null : null;

  return (
    <section className="stone-frame p-2 flex flex-col gap-2">
      {/* 16:10 First-Person Viewport */}
      <div className="stone-inset relative w-full aspect-[16/10] min-h-[265px] overflow-hidden bg-[#0a0d14]">
        {/* Scene Backdrop */}
        <div
          key={stepAnimKey}
          className="absolute inset-0 animate-step-bob"
        >
          {!sceneLoadFailed ? (
            <img
              src={sceneUrl}
              alt={grid?.title ?? regionName}
              onError={() => setSceneLoadFailed(true)}
              className="w-full h-full object-cover pixelated select-none"
            />
          ) : (
            <div className="w-full h-full bg-gradient-to-b from-[#1a2234] via-[#121620] to-[#0a0c10]" />
          )}
          <div
            className="absolute inset-0 pointer-events-none"
            style={{
              background:
                'radial-gradient(circle at 50% 45%, transparent 45%, rgba(6, 8, 12, 0.72) 100%)',
            }}
          />
        </div>

        {/* Subtle First-Person Corridor Wall Indicators from Grid Slices */}
        {!battle && depth1 && (
          <div className="absolute inset-0 pointer-events-none flex justify-between">
            <div
              className={`w-6 sm:w-10 h-full transition-opacity ${
                depth1.left_wall
                  ? 'bg-gradient-to-r from-black/70 to-transparent border-r border-black/30'
                  : 'opacity-0'
              }`}
            />
            <div
              className={`w-6 sm:w-10 h-full transition-opacity ${
                depth1.right_wall
                  ? 'bg-gradient-to-l from-black/70 to-transparent border-l border-black/30'
                  : 'opacity-0'
              }`}
            />
          </div>
        )}

        {/* Top Bar: Location or Enemy Nameplate */}
        {battle && primaryEnemy ? (
          <div className="relative z-10 p-2 sm:p-3 flex flex-col gap-1.5">
            <div className="stone-frame px-3 py-2 bg-[#161a23]/95 border-amber-800/70">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2 min-w-0">
                  <span className="font-pixel text-xs sm:text-sm text-amber-200 truncate">
                    {primaryEnemy.name}
                  </span>
                  <span className="font-pixel text-[9px] px-1.5 py-0.5 bg-[#0c1018] border border-slate-700 text-sky-300">
                    {primaryEnemy.style}
                  </span>
                  {battle.dungeon_wave && (
                    <span className="font-pixel text-[9px] px-1.5 py-0.5 bg-purple-950/90 border border-purple-700 text-purple-200">
                      Onda {battle.dungeon_wave.current}/{battle.dungeon_wave.total}
                    </span>
                  )}
                </div>

                <div className="flex items-center gap-1.5 flex-wrap">
                  {primaryEnemy.intent_hint && (
                    <span className="text-xs px-2 py-0.5 bg-rose-950/90 border border-rose-700/80 text-rose-200 font-semibold">
                      Intenção: {primaryEnemy.intent_hint}
                    </span>
                  )}
                  <span className="font-pixel text-[9px] px-1.5 py-0.5 bg-black/60 border border-white/15 text-[#d7cab0]">
                    Turno {battle.turn}
                  </span>
                </div>
              </div>

              <div className="grid grid-cols-2 sm:grid-cols-3 gap-2 mt-2">
                <MiniBar
                  label="Resistência"
                  value={primaryEnemy.resistance.value}
                  max={primaryEnemy.resistance.max}
                  fillClass="bg-emerald-500"
                />
                <MiniBar
                  label="Vitalidade"
                  value={primaryEnemy.vitality.value}
                  max={primaryEnemy.vitality.max}
                  fillClass="bg-rose-500"
                />
                {primaryEnemy.barrier.max > 0 && (
                  <MiniBar
                    label="Barreira"
                    value={primaryEnemy.barrier.value}
                    max={primaryEnemy.barrier.max}
                    fillClass="bg-cyan-400"
                  />
                )}
              </div>

              {(primaryEnemy.statuses.length > 0 || battle.anomalies.length > 0) && (
                <div className="flex flex-wrap gap-1 mt-1.5">
                  {battle.anomalies.map((an, i) => (
                    <span
                      key={`an-${i}`}
                      className="text-[11px] px-1.5 py-0.5 bg-amber-950/85 border border-amber-700/70 text-amber-200"
                    >
                      ⚠ {an}
                    </span>
                  ))}
                  {primaryEnemy.statuses.map((st, i) => (
                    <span
                      key={`st-${i}`}
                      className="text-[11px] px-1.5 py-0.5 bg-purple-950/85 border border-purple-700/70 text-purple-200"
                    >
                      {st.display_name} ({st.remaining_turns}t)
                    </span>
                  ))}
                </div>
              )}

              {battle.enemies.length > 1 && (
                <div className="flex flex-wrap gap-1 mt-2 pt-1.5 border-t border-black/40">
                  {battle.enemies.map((enemy) => {
                    const active = enemy.id === primaryEnemy.id;
                    const dead = enemy.vitality.value <= 0 || enemy.status === 'Dead';
                    return (
                      <button
                        key={enemy.id}
                        type="button"
                        disabled={dead}
                        onClick={() => setSelectedEnemyId(enemy.id)}
                        className={`stone-btn px-2 py-0.5 text-[10px] font-pixel ${
                          active ? 'stone-btn-crimson' : ''
                        }`}
                      >
                        {enemy.name} ({enemy.resistance.value + enemy.vitality.value})
                      </button>
                    );
                  })}
                </div>
              )}
            </div>
          </div>
        ) : (
          <div className="relative z-10 p-2.5 flex items-center justify-between gap-2 pointer-events-none">
            <div className="stone-frame px-2.5 py-1 bg-[#141821]/90 inline-flex items-center gap-2">
              <span className="font-pixel text-[11px] text-amber-200">
                {grid?.title ?? regionName}
              </span>
              {grid?.mode === 'dungeon' && (
                <span className="font-pixel text-[9px] px-1.5 py-0.5 bg-purple-950 border border-purple-700 text-purple-200">
                  DUNGEON
                </span>
              )}
            </div>
            {depth1?.poi_label && !depth1.poi_consumed && (
              <div className="stone-frame px-2.5 py-1 bg-[#141821]/90 text-xs text-amber-200">
                À frente: <strong>{depth1.poi_label}</strong>
              </div>
            )}
          </div>
        )}

        {/* Party Combo Banner */}
        {battle?.last_combo && (
          <div className="relative z-10 mx-auto w-fit px-3 py-1 bg-gradient-to-r from-amber-900/90 via-yellow-800/90 to-amber-900/90 border-2 border-amber-400 text-amber-100 text-xs font-pixel shadow-lg flex items-center gap-1.5">
            <Sparkles className="w-3.5 h-3.5 text-yellow-300" />
            COMBO: {battle.last_combo.display_name}!
          </div>
        )}

        {/* Centered Sprite Area (Battle Enemy or NPC Dialogue) */}
        <div className="relative z-10 flex-1 flex items-center justify-center min-h-[115px] py-1">
          {battle && primaryEnemy && battle.status !== 'Victory' && battle.status !== 'Fled' && (
            <img
              src={resolveEnemyAssetUrl(primaryEnemy.sprite_key, primaryEnemy.sprite_url)}
              alt={primaryEnemy.name}
              className="max-h-40 sm:max-h-48 w-auto object-contain pixelated animate-sprite-idle drop-shadow-[0_10px_14px_rgba(0,0,0,0.85)]"
            />
          )}

          {!battle && dialogue && (
            <img
              src={resolveEnemyAssetUrl('npc_merchant')}
              alt={dialogue.npc_name}
              className="max-h-36 w-auto object-contain pixelated animate-sprite-idle drop-shadow-[0_10px_14px_rgba(0,0,0,0.85)]"
            />
          )}
        </div>

        {/* NPC Branching Dialogue Overlay */}
        {!battle && dialogue && (
          <div className="relative z-20 mx-2 mb-2 stone-frame p-3 bg-[#151922]/95 space-y-2.5">
            <div className="flex items-center justify-between gap-2">
              <span className="font-pixel text-xs text-amber-200">{dialogue.npc_name}</span>
              {dialogue.faction_name && (
                <span className="text-[11px] px-2 py-0.5 bg-indigo-950/90 border border-indigo-700 text-indigo-200">
                  {dialogue.faction_name}
                </span>
              )}
            </div>
            <p className="text-base text-[#f6ecd7] leading-snug">{dialogue.text}</p>
            <div className="flex flex-wrap gap-1.5">
              {dialogue.choices.map((ch) => (
                <button
                  key={ch.id}
                  type="button"
                  disabled={busy}
                  onClick={() => void onDialogueChoice(ch.id)}
                  className={`stone-btn px-2.5 py-1.5 text-sm text-left ${
                    ch.starts_battle ? 'stone-btn-crimson' : 'stone-btn-gold'
                  }`}
                >
                  {ch.label}
                  {ch.faction_hint ? ` (${ch.faction_hint})` : ''}
                </button>
              ))}
            </div>
          </div>
        )}

        {/* Risk Life Prompt Overlay */}
        {battle?.status === 'AwaitingRiskLifeChoice' && (
          <div className="relative z-20 mx-2 mb-2 stone-frame p-3 bg-[#240d10]/95 border-rose-600 space-y-2">
            <div className="flex items-center gap-2 text-rose-200 font-pixel text-xs">
              <ShieldAlert className="w-4 h-4 text-rose-400" />
              RESISTÊNCIA ZERADA! ARRISCAR A VIDA DO HERÓI?
            </div>
            <p className="text-sm text-rose-100">
              Arriscar concede +15% ATK e +20 Éter, mas se sua Vitalidade chegar a 0 ocorrerá
              morte permanente (Permadeath)!
            </p>
            <div className="flex flex-wrap gap-2">
              <button
                type="button"
                disabled={busy}
                onClick={() => void onBattleAction({ type: 'AcceptRiskLife' })}
                className="stone-btn stone-btn-crimson px-3 py-1.5 text-xs font-pixel flex items-center gap-1.5"
              >
                <Flame className="w-3.5 h-3.5" />
                Arriscar Vida
              </button>
              <button
                type="button"
                disabled={busy}
                onClick={() => void onBattleAction({ type: 'RefuseRiskLifeFlee' })}
                className="stone-btn px-3 py-1.5 text-xs font-pixel"
              >
                Recuar em Segurança
              </button>
            </div>
          </div>
        )}

        {/* Battle End Summary Overlay */}
        {battle &&
          (battle.status === 'Victory' ||
            battle.status === 'DefeatHeroPermadeath' ||
            battle.status === 'Fled') && (
            <div className="relative z-20 mx-2 mb-2 stone-frame p-3 bg-[#151922]/95 space-y-2">
              <div className="font-pixel text-xs text-amber-200">
                {battle.status === 'Victory'
                  ? 'VITÓRIA EM COMBATE!'
                  : battle.status === 'DefeatHeroPermadeath'
                    ? 'O HERÓI TOMBOU EM BATALHA (PERMADEATH)'
                    : 'VOCÊ RECUOU DO COMBATE'}
              </div>
              {battle.reward_summary && battle.status === 'Victory' && (
                <div className="text-sm text-emerald-300 flex flex-wrap gap-3">
                  <span>+{battle.reward_summary.orbs} ◎ Orbs</span>
                  <span>+{battle.reward_summary.xp} XP</span>
                  {battle.reward_summary.items.length > 0 && (
                    <span>
                      Saque:{' '}
                      {battle.reward_summary.items.map(([id, q]) => `${q}x ${id}`).join(', ')}
                    </span>
                  )}
                </div>
              )}
              <button
                type="button"
                disabled={busy}
                onClick={() => void onSyncAfterBattleEnd()}
                className="stone-btn stone-btn-gold px-3 py-1.5 text-xs font-pixel"
              >
                Continuar Exploração
              </button>
            </div>
          )}

        {/* Exploration Floating Prompt Bar */}
        {!battle && !dialogue && (
          <div className="absolute bottom-2 inset-x-2 z-10 flex flex-wrap items-center justify-between gap-2">
            {nearbyPoi && !nearbyPoi.consumed ? (
              <button
                type="button"
                disabled={busy}
                onClick={() => void onGridInteract()}
                className="stone-btn stone-btn-gold px-3 py-1.5 text-xs font-pixel shadow-lg"
              >
                {nearbyPoi.action_label ?? `Interagir: ${nearbyPoi.label}`}
              </button>
            ) : (
              <span className="px-2.5 py-1 bg-black/70 border border-white/15 text-xs text-[#d6c9b0]">
                Use o D-Pad ou W/A/S/D/Q/E para explorar
              </span>
            )}

            <button
              type="button"
              disabled={busy}
              onClick={() => void onStartWildBattle()}
              className="stone-btn stone-btn-crimson px-3 py-1.5 text-xs font-pixel flex items-center gap-1.5 shadow-lg"
            >
              <Swords className="w-3.5 h-3.5" />
              Procurar Combate
            </button>
          </div>
        )}
      </div>

      {/* Combat Action Toolbar (below viewport when battle is ongoing) */}
      {battle && battle.status === 'Ongoing' && activeActor && primaryEnemy && (
        <div className="stone-inset p-2 space-y-2">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-1.5 flex-wrap">
              <span className="text-xs text-[#b5a78e] inline-flex items-center gap-1">
                <Users className="w-3.5 h-3.5 text-amber-300" />
                Agindo:
              </span>
              {readyAllies.map((ally) => (
                <button
                  key={ally.id}
                  type="button"
                  onClick={() => onSelectActor(ally.id)}
                  className={`stone-btn px-2 py-0.5 text-[10px] font-pixel ${
                    ally.id === activeActor.id ? 'stone-btn-gold' : ''
                  }`}
                >
                  {ally.name} ({ally.row === 'Frontline' ? 'F' : 'R'})
                </button>
              ))}
            </div>
            <span className="text-xs text-sky-300">
              Éter: {activeActor.ether.value}/{activeActor.ether.max} · Alvo: {primaryEnemy.name}
            </span>
          </div>

          <div className="grid grid-cols-3 sm:grid-cols-6 gap-1.5">
            <button
              type="button"
              disabled={busy}
              onClick={() => {
                setSubMenu('none');
                void onBattleAction({
                  type: 'BasicAttack',
                  actor_id: activeActor.id,
                  target_id: primaryEnemy.id,
                });
              }}
              className="stone-btn stone-btn-crimson py-1.5 px-2 text-[10px] font-pixel flex items-center justify-center gap-1"
            >
              <PixelIcon kind="skill_melee" size={16} />
              Atacar
            </button>

            <button
              type="button"
              disabled={busy}
              onClick={() => setSubMenu((m) => (m === 'skills' ? 'none' : 'skills'))}
              className={`stone-btn py-1.5 px-2 text-[10px] font-pixel flex items-center justify-center gap-1 ${
                subMenu === 'skills' ? 'stone-btn-ether' : ''
              }`}
            >
              <PixelIcon kind="skill_ether" size={16} />
              Skills ({activeActor.skills.length})
            </button>

            <button
              type="button"
              disabled={busy}
              onClick={() => setSubMenu((m) => (m === 'items' ? 'none' : 'items'))}
              className={`stone-btn py-1.5 px-2 text-[10px] font-pixel flex items-center justify-center gap-1 ${
                subMenu === 'items' ? 'stone-btn-emerald' : ''
              }`}
            >
              <PixelIcon kind="potion_red" size={16} />
              Itens ({battleInventory.length})
            </button>

            <button
              type="button"
              disabled={busy}
              onClick={() => {
                setSubMenu('none');
                void onBattleAction({ type: 'Guard', actor_id: activeActor.id });
              }}
              className="stone-btn py-1.5 px-2 text-[10px] font-pixel flex items-center justify-center gap-1"
            >
              <PixelIcon kind="defend" size={16} />
              Defender
            </button>

            <button
              type="button"
              disabled={busy}
              onClick={() => {
                setSubMenu('none');
                void onBattleAction({ type: 'SwapRow', actor_id: activeActor.id });
              }}
              className="stone-btn py-1.5 px-2 text-[10px] font-pixel flex items-center justify-center gap-1"
            >
              <PixelIcon kind="swap" size={16} />
              Linha
            </button>

            <button
              type="button"
              disabled={busy}
              onClick={() => {
                setSubMenu('none');
                void onBattleAction({ type: 'Flee' });
              }}
              className="stone-btn py-1.5 px-2 text-[10px] font-pixel flex items-center justify-center gap-1"
            >
              <PixelIcon kind="flee" size={16} />
              Fugir
            </button>
          </div>

          {subMenu === 'skills' && (
            <div className="flex flex-wrap gap-1.5 pt-1 border-t border-black/50">
              {activeActor.skills.length === 0 ? (
                <span className="text-xs text-slate-400">Nenhuma habilidade equipada.</span>
              ) : (
                activeActor.skills.map((skillId, idx) => {
                  const label = activeActor.skill_labels?.[idx] ?? skillId;
                  return (
                    <button
                      key={skillId}
                      type="button"
                      disabled={busy}
                      onClick={() => {
                        setSubMenu('none');
                        void onBattleAction({
                          type: 'UseSkill',
                          actor_id: activeActor.id,
                          skill_id: skillId,
                          target_id: primaryEnemy.id,
                        });
                      }}
                      className="stone-btn stone-btn-ether px-2.5 py-1 text-xs flex items-center gap-1.5"
                    >
                      <PixelIcon itemId={skillId} size={16} />
                      {label}
                    </button>
                  );
                })
              )}
            </div>
          )}

          {subMenu === 'items' && (
            <div className="flex flex-wrap gap-1.5 pt-1 border-t border-black/50">
              {battleInventory.length === 0 ? (
                <span className="text-xs text-slate-400">
                  Nenhum item alocado no cinto de batalha. Aloque itens pelo Inventário!
                </span>
              ) : (
                battleInventory.map((item) => (
                  <button
                    key={item.item_id}
                    type="button"
                    disabled={busy}
                    onClick={() => {
                      setSubMenu('none');
                      void onBattleAction({
                        type: 'UseItem',
                        actor_id: activeActor.id,
                        item_id: item.item_id,
                        target_id: activeActor.id,
                      });
                    }}
                    className="stone-btn stone-btn-emerald px-2.5 py-1 text-xs flex items-center gap-1.5"
                  >
                    <PixelIcon itemId={item.item_id} size={16} />
                    {item.display_name} ×{item.quantity}
                  </button>
                ))
              )}
            </div>
          )}
        </div>
      )}
    </section>
  );
}
