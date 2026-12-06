import { useEffect, useState } from 'react';
import {
  Download,
  Hammer,
  Pickaxe,
  Play,
  RefreshCw,
  Shield,
  Skull,
  Square,
  Swords,
  Vault,
  Wand2,
} from 'lucide-react';
import { gameApi } from '../api/client';
import type {
  AccountOverviewDto,
  AutoFarmOverviewResponse,
  CockpitCharacterDto,
  EquipmentOverviewResponse,
  IdleStateResponse,
  SlayerOverviewResponse,
} from '../api/types';
import { ModalFrame } from '../components/ModalFrame';
import { PixelIcon } from '../components/PixelIcon';

interface IdleEquipmentModalProps {
  account: AccountOverviewDto;
  character: CockpitCharacterDto;
  initialTab?: 'idle' | 'equipment' | 'slayer' | 'autofarm';
  onClose: () => void;
  onRefreshCockpit: () => Promise<unknown>;
  onNotify: (msg: string) => void;
  onError: (err: unknown) => void;
}

export function IdleEquipmentModal({
  account,
  character,
  initialTab = 'equipment',
  onClose,
  onRefreshCockpit,
  onNotify,
  onError,
}: IdleEquipmentModalProps) {
  const [tab, setTab] = useState<'idle' | 'equipment' | 'slayer' | 'autofarm'>(initialTab);
  const [idleData, setIdleData] = useState<IdleStateResponse | null>(null);
  const [eqData, setEqData] = useState<EquipmentOverviewResponse | null>(null);
  const [slayerData, setSlayerData] = useState<SlayerOverviewResponse | null>(null);
  const [afData, setAfData] = useState<AutoFarmOverviewResponse | null>(null);

  const [selectedProf, setSelectedProf] = useState('mining');
  const [spendAction, setSpendAction] = useState('');
  const [spendAmount, setSpendAmount] = useState('100');
  const [eqSubTab, setEqSubTab] = useState<'gear' | 'forge' | 'vault'>('gear');
  const [enchantSlot, setEnchantSlot] = useState('main_hand');
  const [afTarget, setAfTarget] = useState('');
  const [afFood, setAfFood] = useState('');
  const [afThreshold, setAfThreshold] = useState(30);
  const [afRisky, setAfRisky] = useState(false);
  const [busy, setBusy] = useState(false);

  async function loadAll() {
    try {
      const [idleRes, eqRes, slRes, afRes] = await Promise.all([
        gameApi.getIdle(),
        gameApi.getEquipment(),
        gameApi.getSlayer(),
        gameApi.getAutoFarm(),
      ]);
      setIdleData(idleRes);
      setEqData(eqRes);
      setSlayerData(slRes);
      setAfData(afRes);
      if (idleRes.professions.length > 0 && !idleRes.professions.some((p) => p.key === selectedProf)) {
        setSelectedProf(idleRes.professions[0].key);
      }
      const stdSlot = eqRes.slots.find((s) => s.item?.kind === 'standard');
      if (stdSlot) setEnchantSlot(stdSlot.slot_key);
      if (!afTarget && afRes.available_targets.length > 0) {
        setAfTarget(afRes.available_targets[0].query);
      }
      if (!afFood && afRes.available_foods.length > 0) {
        setAfFood(afRes.available_foods[0].item_id);
      }
    } catch (err) {
      onError(err);
    }
  }

  useEffect(() => {
    void loadAll();
  }, []);

  async function withBusy(fn: () => Promise<void>) {
    setBusy(true);
    try {
      await fn();
      await Promise.all([loadAll(), onRefreshCockpit()]);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  const prof = idleData?.professions.find((p) => p.key === selectedProf) ?? idleData?.professions[0];

  return (
    <ModalFrame
      title="Idle, Profissões, Forja (8 Slots), Slayer & Auto-Farm"
      subtitle={`Orbs: ${character.orbs.toLocaleString('pt-BR')} ◎ · Ferraria Nv.${eqData?.smithing_level ?? 1} · Slayer Nv.${slayerData?.level ?? 1} (${slayerData?.coins ?? 0} 🪙)`}
      icon={<Hammer className="w-5 h-5" />}
      onClose={onClose}
    >
      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          onClick={() => setTab('equipment')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'equipment' ? 'stone-btn-gold' : ''
          }`}
        >
          <Shield className="w-3.5 h-3.5" />
          Arsenal & Forja
        </button>
        <button
          type="button"
          onClick={() => setTab('idle')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'idle' ? 'stone-btn-emerald' : ''
          }`}
        >
          <Pickaxe className="w-3.5 h-3.5" />
          Idle & 9 Profissões
        </button>
        <button
          type="button"
          onClick={() => setTab('slayer')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'slayer' ? 'stone-btn-crimson' : ''
          }`}
        >
          <Skull className="w-3.5 h-3.5" />
          Slayer
        </button>
        <button
          type="button"
          onClick={() => setTab('autofarm')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'autofarm' ? 'stone-btn-ether' : ''
          }`}
        >
          <Swords className="w-3.5 h-3.5" />
          Auto-Farm
        </button>
      </div>

      {/* TAB 1: Equipment, Forge, Relic Vault */}
      {tab === 'equipment' && eqData && (
        <div className="space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex gap-1.5">
              {(['gear', 'forge', 'vault'] as const).map((sub) => (
                <button
                  key={sub}
                  type="button"
                  onClick={() => setEqSubTab(sub)}
                  className={`stone-btn px-3 py-1 text-[10px] font-pixel ${
                    eqSubTab === sub ? 'stone-btn-gold' : ''
                  }`}
                >
                  {sub === 'gear'
                    ? '8 Slots & Refino'
                    : sub === 'forge'
                      ? `Forja (${eqData.forgeable.length})`
                      : `Baú de Relíquias (${account.relic_vault.length}/${account.max_relic_vault_slots})`}
                </button>
              ))}
            </div>
            <div className="text-xs text-amber-200">
              Poder de Gear: <strong>{eqData.combat_power_score}</strong> · Estilo:{' '}
              <strong>{eqData.active_style}</strong>
            </div>
          </div>

          <div className="grid grid-cols-3 sm:grid-cols-6 gap-2 text-center">
            {[
              ['ATK Físico', eqData.total_stats.physical_attack],
              ['ATK Dist.', eqData.total_stats.ranged_attack],
              ['ATK Éter', eqData.total_stats.ether_attack],
              ['Defesa', eqData.total_stats.defense],
              ['Redução', `${eqData.total_stats.damage_reduction_pct}%`],
              ['Crítico', `${eqData.total_stats.crit_chance_pct}%`],
            ].map(([label, val]) => (
              <div key={String(label)} className="stone-inset p-2">
                <div className="text-[11px] text-[#a89b82]">{label}</div>
                <div className="font-pixel text-xs text-white">{val}</div>
              </div>
            ))}
          </div>

          {eqSubTab === 'gear' && (
            <div className="space-y-4">
              <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5">
                {eqData.slots.map((slot) => (
                  <div key={slot.slot_key} className="stone-inset p-3 space-y-1.5">
                    <div className="flex items-center justify-between gap-2">
                      <span className="font-pixel text-[10px] text-amber-200">
                        {slot.slot_emoji} {slot.slot_name}
                      </span>
                      {slot.item && (
                        <div className="flex gap-1">
                          {slot.item.next_refine_cost && (
                            <button
                              type="button"
                              disabled={busy}
                              onClick={() =>
                                void withBusy(async () => {
                                  const r = await gameApi.refineSlot(slot.slot_key);
                                  onNotify(`Refinado para +${r.new_level}: ${r.item_label}.`);
                                })
                              }
                              className="stone-btn stone-btn-gold px-2 py-0.5 text-[10px] font-pixel"
                            >
                              Refinar +{slot.item.refine_level + 1} ({slot.item.next_refine_cost.orbs}◎)
                            </button>
                          )}
                          <button
                            type="button"
                            disabled={busy}
                            onClick={() =>
                              void withBusy(async () => {
                                const r = await gameApi.unequipSlot(slot.slot_key);
                                onNotify(`Desequipado: ${r.removed_label}.`);
                              })
                            }
                            className="stone-btn px-2 py-0.5 text-[10px] font-pixel"
                          >
                            Remover
                          </button>
                        </div>
                      )}
                    </div>
                    {slot.item ? (
                      <div className="flex items-center gap-2.5">
                        <div className="slot-cell p-1 shrink-0">
                          <PixelIcon
                            itemId={slot.item.item_id}
                            slotKey={slot.slot_key}
                            size={24}
                          />
                        </div>
                        <div className="min-w-0">
                          <div className="text-sm font-semibold text-white truncate">
                            {slot.item.label}
                          </div>
                          {slot.item.passive_description && (
                            <div className="text-xs text-amber-300">
                              {slot.item.passive_description}
                            </div>
                          )}
                        </div>
                      </div>
                    ) : (
                      <div className="text-xs text-slate-500">Slot vazio</div>
                    )}
                  </div>
                ))}
              </div>

              {/* Peças no Inventário */}
              <div className="stone-inset p-3 space-y-2">
                <div className="font-pixel text-[11px] text-amber-200">
                  Peças no Inventário ({eqData.inventory_gear.length})
                </div>
                {eqData.inventory_gear.length === 0 ? (
                  <div className="text-xs text-slate-400">
                    Nenhuma peça sobressalente. Forje novos equipamentos na aba Forja!
                  </div>
                ) : (
                  <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
                    {eqData.inventory_gear.map((item, idx) => (
                      <div
                        key={`${item.query_key}-${idx}`}
                        className="bg-black/35 border border-slate-800 p-2 flex items-center justify-between gap-2"
                      >
                        <div className="flex items-center gap-2 min-w-0">
                          <div className="slot-cell p-1 shrink-0">
                            <PixelIcon
                              itemId={item.item_id}
                              slotKey={item.slot_key}
                              size={22}
                            />
                          </div>
                          <div className="min-w-0">
                            <div className="text-sm font-semibold text-white truncate">
                              {item.display_name} ×{item.quantity}
                            </div>
                            <div className="text-xs text-emerald-300 truncate">
                              {item.delta_lines.join(' · ') || `${item.slot_name} · T${item.tier}`}
                            </div>
                          </div>
                        </div>
                        <button
                          type="button"
                          disabled={busy}
                          onClick={() =>
                            void withBusy(async () => {
                              const r = await gameApi.equipItem(item.query_key);
                              onNotify(`Equipado: ${r.equipped_label}.`);
                            })
                          }
                          className="stone-btn stone-btn-gold px-2.5 py-1 text-[10px] font-pixel shrink-0"
                        >
                          Equipar
                        </button>
                      </div>
                    ))}
                  </div>
                )}
              </div>

              {/* Encantamentos */}
              <div className="stone-inset p-3 space-y-2">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <span className="font-pixel text-[11px] text-purple-200 flex items-center gap-1.5">
                    <Wand2 className="w-3.5 h-3.5" />
                    Encantamentos
                  </span>
                  <select
                    value={enchantSlot}
                    onChange={(e) => setEnchantSlot(e.target.value)}
                    className="stone-inset px-2 py-1 text-xs text-white"
                  >
                    {eqData.slots
                      .filter((s) => s.item?.kind === 'standard')
                      .map((s) => (
                        <option key={s.slot_key} value={s.slot_key}>
                          {s.slot_name}: {s.item?.label}
                        </option>
                      ))}
                  </select>
                </div>
                <div className="grid grid-cols-1 md:grid-cols-3 gap-2">
                  {eqData.enchantments.map((ench) => (
                    <div key={ench.key} className="bg-black/35 border border-slate-800 p-2 space-y-1">
                      <div className="font-pixel text-[10px] text-amber-200">
                        {ench.emoji} {ench.display_name}
                      </div>
                      <div className="text-xs text-[#c7baa0]">{ench.description}</div>
                      <div className="text-[11px] text-[#9c8f77]">
                        {ench.cost.orbs} ◎ ·{' '}
                        {ench.cost.materials
                          .map((m) => `${m.quantity}x ${m.item_id} (${m.available})`)
                          .join(', ')}
                      </div>
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() =>
                          void withBusy(async () => {
                            const r = await gameApi.enchantSlot(enchantSlot, ench.key);
                            onNotify(`Encantado: ${r.enchantment_name} em ${r.item_label}.`);
                          })
                        }
                        className="stone-btn stone-btn-ether w-full py-1 text-[10px] font-pixel"
                      >
                        Encantar
                      </button>
                    </div>
                  ))}
                </div>
              </div>
            </div>
          )}

          {eqSubTab === 'forge' && (
            <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5">
              {eqData.forgeable.map((item) => (
                <div
                  key={item.item_id}
                  className="stone-inset p-3 flex items-center justify-between gap-2"
                >
                  <div className="flex items-center gap-2.5 min-w-0">
                    <div className="slot-cell p-1 shrink-0">
                      <PixelIcon itemId={item.item_id} slotKey={item.slot_key} size={24} />
                    </div>
                    <div className="min-w-0">
                      <div className="font-pixel text-[10px] text-amber-200 truncate">
                        {item.display_name} (T{item.tier} · {item.profession} Nv.{item.required_level})
                      </div>
                      <div className="text-xs text-[#c7baa0]">
                        {item.inputs
                          .map((m) => `${m.quantity}x ${m.item_id} (${m.available})`)
                          .join(', ')}
                      </div>
                    </div>
                  </div>
                  <button
                    type="button"
                    disabled={busy || !item.can_forge}
                    onClick={() =>
                      void withBusy(async () => {
                        const r = await gameApi.forgeItem(item.item_id, 1);
                        onNotify(`Forjado: ${r.display_name} (+${r.xp_gained} XP).`);
                      })
                    }
                    className="stone-btn stone-btn-gold px-3 py-1.5 text-[10px] font-pixel shrink-0"
                  >
                    Forjar
                  </button>
                </div>
              ))}
            </div>
          )}

          {eqSubTab === 'vault' && (
            <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
              <div className="stone-inset p-3 space-y-2">
                <div className="font-pixel text-xs text-amber-200 flex items-center gap-1.5">
                  <Vault className="w-4 h-4 text-amber-300" />
                  Cofre da Linhagem ({account.relic_vault.length}/{account.max_relic_vault_slots})
                </div>
                {account.relic_vault.length === 0 ? (
                  <div className="text-xs text-slate-400">Cofre vazio.</div>
                ) : (
                  account.relic_vault.map((r, idx) => (
                    <div
                      key={r.id}
                      className="bg-black/35 border border-slate-800 p-2 flex items-center justify-between gap-2"
                    >
                      <div>
                        <div className="text-sm font-semibold text-amber-200">
                          {r.display_name} ({r.rarity})
                        </div>
                        <div className="text-xs text-[#c7baa0]">{r.passive_description}</div>
                      </div>
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() =>
                          void withBusy(async () => {
                            const res = await gameApi.withdrawRelic(idx + 1);
                            onNotify(`Retirado do cofre: ${res.relic.display_name}.`);
                          })
                        }
                        className="stone-btn px-2 py-1 text-[10px] font-pixel shrink-0"
                      >
                        Retirar
                      </button>
                    </div>
                  ))
                )}
              </div>

              <div className="stone-inset p-3 space-y-2">
                <div className="font-pixel text-xs text-sky-200">
                  Bolsa de Relíquias ({character.relic_bag.length})
                </div>
                {character.relic_bag.length === 0 ? (
                  <div className="text-xs text-slate-400">Nenhuma relíquia na bolsa.</div>
                ) : (
                  character.relic_bag.map((r) => (
                    <div
                      key={r.id}
                      className="bg-black/35 border border-slate-800 p-2 flex items-center justify-between gap-2"
                    >
                      <div>
                        <div className="text-sm font-semibold text-white">
                          {r.display_name} ({r.rarity})
                        </div>
                        <div className="text-xs text-[#c7baa0]">{r.passive_description}</div>
                      </div>
                      <button
                        type="button"
                        disabled={
                          busy || account.relic_vault.length >= account.max_relic_vault_slots
                        }
                        onClick={() =>
                          void withBusy(async () => {
                            const res = await gameApi.depositRelic(r.id);
                            onNotify(`Guardado no cofre: ${res.relic.display_name}.`);
                          })
                        }
                        className="stone-btn stone-btn-gold px-2 py-1 text-[10px] font-pixel shrink-0"
                      >
                        Guardar
                      </button>
                    </div>
                  ))
                )}
              </div>
            </div>
          )}
        </div>
      )}

      {/* TAB 2: Idle & 9 Professions */}
      {tab === 'idle' && idleData && prof && (
        <div className="space-y-4">
          <div className="stone-inset p-3 flex flex-wrap items-center justify-between gap-3">
            <div>
              <div className="font-pixel text-xs text-emerald-200">
                Região: {idleData.region} ({idleData.biome}) · Teto Offline:{' '}
                {idleData.offline_cap_hours}h
              </div>
              {idleData.active_session && idleData.preview ? (
                <div className="text-sm text-emerald-300 mt-0.5">
                  Ativo: <strong>{idleData.preview.action_name}</strong> ·{' '}
                  {idleData.preview.cycles_completed} ciclos (+{idleData.preview.xp_gained} XP)
                </div>
              ) : (
                <div className="text-xs text-[#a89b82]">Nenhuma sessão Idle ativa.</div>
              )}
            </div>
            {idleData.active_session && (
              <div className="flex gap-2">
                <button
                  type="button"
                  disabled={busy}
                  onClick={() =>
                    void withBusy(async () => {
                      const rep = await gameApi.claimIdle();
                      onNotify(
                        `Idle resgatado: ${rep.cycles_completed} ciclos (+${rep.xp_gained} XP).`,
                      );
                    })
                  }
                  className="stone-btn stone-btn-emerald px-3 py-1.5 text-[10px] font-pixel flex items-center gap-1"
                >
                  <Download className="w-3.5 h-3.5" />
                  Resgatar
                </button>
                <button
                  type="button"
                  disabled={busy}
                  onClick={() =>
                    void withBusy(async () => {
                      const rep = await gameApi.stopIdle();
                      onNotify(`Idle encerrado (${rep.cycles_completed} ciclos).`);
                    })
                  }
                  className="stone-btn stone-btn-crimson px-3 py-1.5 text-[10px] font-pixel flex items-center gap-1"
                >
                  <Square className="w-3.5 h-3.5" />
                  Parar
                </button>
              </div>
            )}
          </div>

          <div className="grid grid-cols-3 sm:grid-cols-5 gap-1.5">
            {idleData.professions.map((p) => (
              <button
                key={p.key}
                type="button"
                onClick={() => {
                  setSelectedProf(p.key);
                  setSpendAction(p.actions[0]?.id ?? '');
                }}
                className={`stone-btn p-2 text-left ${
                  p.key === prof.key ? 'stone-btn-gold' : ''
                }`}
              >
                <div className="font-pixel text-[10px] truncate">
                  {p.emoji} {p.display_name}
                </div>
                <div className="text-xs text-[#d6c9b0]">
                  Nv.{p.level} · Pool {p.pool_percent.toFixed(0)}%
                </div>
              </button>
            ))}
          </div>

          <div className="stone-inset p-3 space-y-3">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div>
                <div className="font-pixel text-xs text-amber-200">
                  {prof.emoji} {prof.display_name} Nv.{prof.level}
                </div>
                <div className="text-xs text-[#c7baa0]">
                  Pool de Maestria: {prof.pool_xp}/{prof.max_pool_xp} ({prof.pool_percent.toFixed(1)}
                  %)
                </div>
              </div>
              <form
                onSubmit={(e) => {
                  e.preventDefault();
                  const target = spendAction || (prof.actions[0]?.id ?? '');
                  const amount = Math.floor(Number(spendAmount));
                  if (!target || !Number.isFinite(amount) || amount <= 0) return;
                  void withBusy(async () => {
                    const r = await gameApi.spendMastery(prof.key, target, amount);
                    onNotify(
                      `Maestria ${r.action_id}: Nv.${r.node_level_before} -> Nv.${r.node_level_after}.`,
                    );
                  });
                }}
                className="flex items-center gap-1.5"
              >
                <select
                  value={spendAction || (prof.actions[0]?.id ?? '')}
                  onChange={(e) => setSpendAction(e.target.value)}
                  className="stone-inset px-2 py-1 text-xs text-white"
                >
                  {prof.actions.map((a) => (
                    <option key={a.id} value={a.id}>
                      {a.display_name} (M.{a.node_mastery_level})
                    </option>
                  ))}
                </select>
                <input
                  type="number"
                  min={1}
                  value={spendAmount}
                  onChange={(e) => setSpendAmount(e.target.value)}
                  className="stone-inset w-16 px-2 py-1 text-xs text-white"
                />
                <button
                  type="submit"
                  disabled={busy || prof.pool_xp === 0}
                  className="stone-btn stone-btn-gold px-2.5 py-1 text-[10px] font-pixel"
                >
                  Investir
                </button>
              </form>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-2 gap-2 max-h-64 overflow-y-auto stone-scroll pr-1">
              {prof.actions.map((act) => {
                const isActive = idleData.active_session?.action_id === act.id;
                const disabled =
                  busy || !act.available_in_region || !act.level_met || !act.has_inputs;
                return (
                  <div
                    key={act.id}
                    className="bg-black/35 border border-slate-800 p-2.5 flex items-center justify-between gap-2"
                  >
                    <div className="min-w-0">
                      <div className="font-pixel text-[10px] text-white truncate">
                        {act.display_name} (Nv.{act.required_level} · M.{act.node_mastery_level})
                      </div>
                      <div className="text-xs text-[#a89b82]">
                        {(act.effective_interval_ms / 1000).toFixed(1)}s · +{act.base_xp} XP ·{' '}
                        {act.output_quantity}x {act.output_item_id}
                      </div>
                    </div>
                    <button
                      type="button"
                      disabled={disabled}
                      onClick={() =>
                        void withBusy(async () => {
                          await gameApi.startIdle(act.id);
                          onNotify(`Idle iniciado: ${act.display_name}.`);
                        })
                      }
                      className="stone-btn stone-btn-emerald px-2.5 py-1 text-[10px] font-pixel shrink-0 flex items-center gap-1"
                    >
                      <Play className="w-3 h-3" />
                      {isActive ? 'Ativo' : 'Iniciar'}
                    </button>
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      )}

      {/* TAB 3: Slayer Contracts & Shop */}
      {tab === 'slayer' && slayerData && (
        <div className="space-y-4">
          <div className="stone-inset p-3 flex flex-wrap items-center justify-between gap-2">
            <div className="text-sm">
              Slayer Nv.<strong>{slayerData.level}</strong> · Moedas:{' '}
              <strong className="text-amber-300">{slayerData.coins} 🪙</strong> · Sequência:{' '}
              <strong>{slayerData.streak}</strong> · Contratos: {slayerData.completed_contracts}
            </div>
            {slayerData.active_contract && (
              <div className="flex gap-1.5">
                <button
                  type="button"
                  disabled={busy}
                  onClick={() =>
                    void withBusy(async () => {
                      const r = await gameApi.slayerReroll();
                      onNotify(r.message);
                    })
                  }
                  className="stone-btn stone-btn-gold px-2.5 py-1 text-[10px] font-pixel flex items-center gap-1"
                >
                  <RefreshCw className="w-3 h-3" />
                  Reroll ({slayerData.reroll_cost} 🪙)
                </button>
                <button
                  type="button"
                  disabled={busy}
                  onClick={() =>
                    void withBusy(async () => {
                      const r = await gameApi.slayerCancel();
                      onNotify(r.message);
                    })
                  }
                  className="stone-btn stone-btn-crimson px-2.5 py-1 text-[10px] font-pixel"
                >
                  Cancelar
                </button>
              </div>
            )}
          </div>

          {slayerData.active_contract ? (
            <div className="stone-inset p-3 border-amber-700/70 space-y-1">
              <div className="font-pixel text-xs text-amber-200">
                Contrato Ativo: {slayerData.active_contract.enemy_name} (
                {slayerData.active_contract.tier})
              </div>
              <div className="text-sm text-[#d6c9b0]">
                Progresso:{' '}
                <strong>
                  {slayerData.active_contract.progress}/{slayerData.active_contract.required_kills}
                </strong>{' '}
                · Região: {slayerData.active_contract.region_name} · Recompensa:{' '}
                {slayerData.active_contract.coin_reward} 🪙 + {slayerData.active_contract.xp_reward}{' '}
                XP
              </div>
            </div>
          ) : (
            <div className="grid grid-cols-2 sm:grid-cols-4 gap-2">
              {slayerData.tiers.map((t) => (
                <button
                  key={t.key}
                  type="button"
                  disabled={busy || !t.unlocked}
                  onClick={() =>
                    void withBusy(async () => {
                      const r = await gameApi.slayerContract(t.key);
                      onNotify(r.message);
                    })
                  }
                  className="stone-btn stone-btn-gold p-2.5 text-left"
                >
                  <div className="font-pixel text-[10px]">
                    {t.emoji} {t.display_name}
                  </div>
                  <div className="text-xs text-[#e2d4b8]">
                    {t.unlocked
                      ? 'Pegar Contrato'
                      : `Req. Slayer ${t.required_level} ou PL ${t.required_pl}`}
                  </div>
                </button>
              ))}
            </div>
          )}

          <div className="space-y-2">
            <h3 className="font-pixel text-xs text-amber-200">Loja Slayer</h3>
            <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
              {slayerData.shop_items.map((item) => (
                <div
                  key={item.item_id}
                  className="stone-inset p-2.5 flex items-center justify-between gap-2"
                >
                  <div className="flex items-center gap-2 min-w-0">
                    <div className="slot-cell p-1 shrink-0">
                      <PixelIcon itemId={item.item_id} size={22} />
                    </div>
                    <div className="min-w-0">
                      <div className="font-pixel text-[10px] text-amber-200 truncate">
                        {item.quantity}x {item.display_name}
                      </div>
                      <div className="text-xs text-[#c7baa0] truncate">{item.description}</div>
                    </div>
                  </div>
                  <button
                    type="button"
                    disabled={busy || !item.affordable}
                    onClick={() =>
                      void withBusy(async () => {
                        const r = await gameApi.slayerBuy(item.item_id);
                        onNotify(r.message);
                      })
                    }
                    className="stone-btn stone-btn-gold px-2.5 py-1 text-[10px] font-pixel shrink-0"
                  >
                    {item.coin_cost} 🪙
                  </button>
                </div>
              ))}
            </div>
          </div>
        </div>
      )}

      {/* TAB 4: Auto-Farm */}
      {tab === 'autofarm' && afData && (
        <div className="space-y-4">
          <div className="stone-inset p-3 flex flex-wrap items-center justify-between gap-3">
            <div>
              <div className="font-pixel text-xs text-amber-200">Auto-Farm Determinístico</div>
              <div className="text-xs text-[#c7baa0]">
                Resistência: {afData.character_resistance}/{afData.character_max_resistance} · Teto:{' '}
                {afData.offline_cap_hours}h
              </div>
            </div>
            {afData.active_session && (
              <div className="flex gap-2">
                <button
                  type="button"
                  disabled={busy}
                  onClick={() =>
                    void withBusy(async () => {
                      const r = await gameApi.claimAutoFarm();
                      onNotify(`Auto-Farm resgatado: ${r.kills_completed} abates (+${r.orbs_gained} ◎).`);
                    })
                  }
                  className="stone-btn stone-btn-emerald px-3 py-1.5 text-[10px] font-pixel"
                >
                  Resgatar
                </button>
                <button
                  type="button"
                  disabled={busy}
                  onClick={() =>
                    void withBusy(async () => {
                      const r = await gameApi.stopAutoFarm();
                      onNotify(`Auto-Farm parado: ${r.kills_completed} abates.`);
                    })
                  }
                  className="stone-btn stone-btn-crimson px-3 py-1.5 text-[10px] font-pixel"
                >
                  Parar
                </button>
              </div>
            )}
          </div>

          {afData.active_session && afData.preview ? (
            <div className="stone-inset p-3 grid grid-cols-2 sm:grid-cols-4 gap-3 text-sm">
              <div>
                <div className="text-[#a89b82]">Alvo</div>
                <div className="text-amber-200 font-semibold">{afData.preview.target_name}</div>
              </div>
              <div>
                <div className="text-[#a89b82]">Abates</div>
                <div className="text-white font-semibold">{afData.preview.kills_completed}</div>
              </div>
              <div>
                <div className="text-[#a89b82]">Orbs / XP</div>
                <div className="text-emerald-300 font-semibold">
                  +{afData.preview.orbs_gained} ◎ · +{afData.preview.xp_gained} XP
                </div>
              </div>
              <div>
                <div className="text-[#a89b82]">Comida Usada</div>
                <div className="text-white font-semibold">{afData.preview.food_consumed}</div>
              </div>
            </div>
          ) : afData.available_targets.length === 0 ? (
            <div className="stone-inset p-4 text-sm text-[#c7baa0]">
              Derrote ao menos 1 inimigo ou Dungeon no combate manual para liberar alvos de Auto-Farm.
            </div>
          ) : (
            <form
              onSubmit={(e) => {
                e.preventDefault();
                if (!afTarget) return;
                void withBusy(async () => {
                  const r = await gameApi.startAutoFarm({
                    target: afTarget,
                    food_item_id: afFood || null,
                    safety_threshold_pct: afThreshold,
                    risky_mode: afRisky,
                  });
                  onNotify(`Auto-Farm iniciado contra ${r.session.target.display_name}.`);
                });
              }}
              className="stone-inset p-3 grid grid-cols-1 md:grid-cols-4 gap-2.5 items-center"
            >
              <select
                value={afTarget}
                onChange={(e) => setAfTarget(e.target.value)}
                className="stone-inset px-2.5 py-1.5 text-xs text-white"
              >
                {afData.available_targets.map((t) => (
                  <option key={t.target_key} value={t.query}>
                    {t.display_name} ({t.kind})
                  </option>
                ))}
              </select>

              <select
                value={afFood}
                onChange={(e) => setAfFood(e.target.value)}
                className="stone-inset px-2.5 py-1.5 text-xs text-white"
              >
                <option value="">Sem Auto-Eat</option>
                {afData.available_foods.map((f) => (
                  <option key={f.item_id} value={f.item_id}>
                    {f.display_name} ×{f.quantity} (+{f.heal_amount} Res)
                  </option>
                ))}
              </select>

              <div className="flex items-center gap-2 text-xs">
                <span>Limiar %:</span>
                <input
                  type="number"
                  min={15}
                  max={80}
                  value={afThreshold}
                  onChange={(e) => setAfThreshold(Number(e.target.value))}
                  className="stone-inset w-16 px-2 py-1 text-white"
                />
              </div>

              <div className="flex items-center justify-between gap-2">
                <label className="text-xs text-rose-300 flex items-center gap-1 cursor-pointer">
                  <input
                    type="checkbox"
                    checked={afRisky}
                    onChange={(e) => setAfRisky(e.target.checked)}
                  />
                  Arriscado
                </label>
                <button
                  type="submit"
                  disabled={busy}
                  className="stone-btn stone-btn-gold px-3 py-1.5 text-[10px] font-pixel"
                >
                  Iniciar
                </button>
              </div>
            </form>
          )}
        </div>
      )}
    </ModalFrame>
  );
}
