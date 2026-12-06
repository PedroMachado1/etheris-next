import { useEffect, useState } from 'react';
import { Shield, Hammer, Wand2, ArrowUpCircle, X } from 'lucide-react';
import { api } from '../api/client';
import type { EquipmentOverviewResponse } from '../api/types';

interface Props {
  onRefreshOverview: () => Promise<void>;
  onNotify: (msg: string) => void;
  onError: (err: unknown) => void;
}

export function EquipmentPage({ onRefreshOverview, onNotify, onError }: Props) {
  const [data, setData] = useState<EquipmentOverviewResponse | null>(null);
  const [subTab, setSubTab] = useState<'gear' | 'forge'>('gear');
  const [enchantSlot, setEnchantSlot] = useState<string>('main_hand');
  const [busy, setBusy] = useState(false);

  async function load() {
    try {
      const res = await api.get<EquipmentOverviewResponse>('/api/equipment');
      setData(res);
      const firstStandard = res.slots.find((s) => s.item?.kind === 'standard');
      if (firstStandard && !res.slots.some((s) => s.slot_key === enchantSlot && s.item?.kind === 'standard')) {
        setEnchantSlot(firstStandard.slot_key);
      }
    } catch (err) {
      onError(err);
    }
  }

  useEffect(() => {
    void load();
  }, []);

  async function handleEquip(query: string) {
    setBusy(true);
    try {
      const res = await api.post<{ equipped_label: string; slot: string }>(
        '/api/equipment/equip',
        { query },
      );
      onNotify(`Equipado em ${res.slot}: ${res.equipped_label}.`);
      await Promise.all([load(), onRefreshOverview()]);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleUnequip(slotKey: string) {
    setBusy(true);
    try {
      const res = await api.post<{ removed_label: string; slot: string }>(
        '/api/equipment/unequip',
        { slot: slotKey },
      );
      onNotify(`Desequipado de ${res.slot}: ${res.removed_label}.`);
      await Promise.all([load(), onRefreshOverview()]);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleRefine(slotKey: string) {
    setBusy(true);
    try {
      const res = await api.post<{ item_label: string; new_level: number }>(
        '/api/equipment/refine',
        { slot: slotKey },
      );
      onNotify(`Refinado para +${res.new_level}: ${res.item_label}.`);
      await Promise.all([load(), onRefreshOverview()]);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleEnchant(enchantmentKey: string) {
    setBusy(true);
    try {
      const res = await api.post<{ item_label: string; enchantment_name: string }>(
        '/api/equipment/enchant',
        { slot: enchantSlot, enchantment: enchantmentKey },
      );
      onNotify(`Encantamento '${res.enchantment_name}' aplicado em ${res.item_label}.`);
      await Promise.all([load(), onRefreshOverview()]);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleForge(itemId: string) {
    setBusy(true);
    try {
      const res = await api.post<{ display_name: string; quantity_forged: number; xp_gained: number }>(
        '/api/equipment/forge',
        { item_id: itemId, quantity: 1 },
      );
      onNotify(`Forjado ${res.quantity_forged}x ${res.display_name} (+${res.xp_gained} XP).`);
      await Promise.all([load(), onRefreshOverview()]);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  if (!data) {
    return <div className="text-sm text-slate-400">Carregando arsenal e receitas...</div>;
  }

  return (
    <div className="space-y-6">
      <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 flex flex-wrap items-center justify-between gap-4">
        <div>
          <h2 className="text-lg font-semibold text-white flex items-center gap-2">
            <Shield className="w-4 h-4 text-indigo-400" />
            Arsenal (8 Slots) & Forja
          </h2>
          <p className="text-xs text-slate-400">
            Estilo ativo: <strong className="text-white">{data.active_style}</strong> · Poder de
            Gear: <strong className="text-indigo-300">{data.combat_power_score}</strong> · Ferraria
            Nv.{data.smithing_level} · Alquimia Nv.{data.alchemy_level} · ◎{' '}
            {data.orbs.toLocaleString('pt-BR')}
          </p>
        </div>
        <div className="flex gap-2">
          <button
            type="button"
            onClick={() => setSubTab('gear')}
            className={`rounded-xl px-3.5 py-2 text-xs font-semibold cursor-pointer ${
              subTab === 'gear'
                ? 'bg-indigo-600 text-white'
                : 'bg-slate-800 text-slate-300 hover:bg-slate-700'
            }`}
          >
            Equipar & Refinar
          </button>
          <button
            type="button"
            onClick={() => setSubTab('forge')}
            className={`inline-flex items-center gap-1.5 rounded-xl px-3.5 py-2 text-xs font-semibold cursor-pointer ${
              subTab === 'forge'
                ? 'bg-indigo-600 text-white'
                : 'bg-slate-800 text-slate-300 hover:bg-slate-700'
            }`}
          >
            <Hammer className="w-3.5 h-3.5" />
            Forja ({data.forgeable.length})
          </button>
        </div>
      </div>

      {/* Resumo de Stats */}
      <div className="grid grid-cols-2 sm:grid-cols-4 lg:grid-cols-6 gap-3 text-xs">
        {[
          ['ATK Físico', data.total_stats.physical_attack],
          ['ATK Dist.', data.total_stats.ranged_attack],
          ['ATK Éter', data.total_stats.ether_attack],
          ['Defesa', data.total_stats.defense],
          ['Redução', `${data.total_stats.damage_reduction_pct}%`],
          ['Crítico', `${data.total_stats.crit_chance_pct}%`],
        ].map(([label, value]) => (
          <div
            key={String(label)}
            className="rounded-xl border border-slate-800 bg-slate-900/60 p-3"
          >
            <div className="text-slate-400">{label}</div>
            <div className="text-base font-bold text-white">{value}</div>
          </div>
        ))}
      </div>

      {subTab === 'gear' ? (
        <div className="space-y-6">
          {/* 8 Slots */}
          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            {data.slots.map((slot) => (
              <div
                key={slot.slot_key}
                className="rounded-xl border border-slate-800 bg-slate-900/70 p-4 space-y-2"
              >
                <div className="flex items-center justify-between">
                  <span className="text-xs font-semibold uppercase tracking-wider text-slate-400">
                    {slot.slot_emoji} {slot.slot_name}
                  </span>
                  {slot.item && (
                    <div className="flex items-center gap-1.5">
                      {slot.item.next_refine_cost && (
                        <button
                          type="button"
                          disabled={busy}
                          onClick={() => handleRefine(slot.slot_key)}
                          className="inline-flex items-center gap-1 rounded-lg bg-amber-600/80 hover:bg-amber-500 px-2.5 py-1 text-[11px] font-semibold text-white cursor-pointer disabled:opacity-40"
                        >
                          <ArrowUpCircle className="w-3 h-3" />
                          Refinar +{slot.item.refine_level + 1} ({slot.item.next_refine_cost.orbs}{' '}
                          ◎)
                        </button>
                      )}
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() => handleUnequip(slot.slot_key)}
                        className="inline-flex items-center gap-1 rounded-lg bg-slate-800 hover:bg-slate-700 px-2 py-1 text-[11px] text-slate-300 cursor-pointer"
                      >
                        <X className="w-3 h-3" />
                      </button>
                    </div>
                  )}
                </div>

                {slot.item ? (
                  <div className="space-y-1">
                    <div className="text-sm font-medium text-white">{slot.item.label}</div>
                    {slot.item.passive_description && (
                      <div className="text-xs text-amber-300">{slot.item.passive_description}</div>
                    )}
                    {slot.item.next_refine_cost && (
                      <div className="text-[11px] text-slate-400">
                        Próx. refino:{' '}
                        {slot.item.next_refine_cost.materials
                          .map((m) => `${m.quantity}x ${m.item_id} (tem ${m.available})`)
                          .join(', ')}
                      </div>
                    )}
                  </div>
                ) : (
                  <div className="text-xs text-slate-500">Slot vazio</div>
                )}
              </div>
            ))}
          </div>

          {/* Inventário Equipável */}
          <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-3">
            <h3 className="text-sm font-semibold text-white">
              Peças no Inventário & Relíquias ({data.inventory_gear.length})
            </h3>
            {data.inventory_gear.length === 0 ? (
              <p className="text-xs text-slate-500">
                Nenhuma peça sobressalente no inventário. Forje equipamentos na aba{' '}
                <strong>Forja</strong>!
              </p>
            ) : (
              <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                {data.inventory_gear.map((item, idx) => (
                  <div
                    key={`${item.query_key}-${idx}`}
                    className="rounded-xl border border-slate-800 bg-slate-950/60 p-3 flex items-center justify-between gap-3"
                  >
                    <div className="space-y-0.5">
                      <div className="text-sm font-medium text-white">
                        {item.display_name}{' '}
                        <span className="text-xs text-slate-400">
                          ×{item.quantity} · {item.slot_name} · T{item.tier}
                        </span>
                      </div>
                      {item.delta_lines.length > 0 && (
                        <div className="text-[11px] text-emerald-300">
                          {item.delta_lines.join(' · ')}
                        </div>
                      )}
                    </div>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => handleEquip(item.query_key)}
                      className="shrink-0 rounded-lg bg-indigo-600 hover:bg-indigo-500 px-3 py-1.5 text-xs font-semibold text-white cursor-pointer disabled:opacity-40"
                    >
                      Equipar
                    </button>
                  </div>
                ))}
              </div>
            )}
          </section>

          {/* Encantamentos */}
          <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-3">
            <div className="flex flex-wrap items-center justify-between gap-3">
              <h3 className="text-sm font-semibold text-white flex items-center gap-2">
                <Wand2 className="w-4 h-4 text-purple-400" />
                Encantamentos
              </h3>
              <select
                value={enchantSlot}
                onChange={(e) => setEnchantSlot(e.target.value)}
                className="rounded-lg bg-slate-950 border border-slate-700 px-3 py-1.5 text-xs text-white"
              >
                {data.slots
                  .filter((s) => s.item?.kind === 'standard')
                  .map((s) => (
                    <option key={s.slot_key} value={s.slot_key}>
                      {s.slot_name}: {s.item?.label}
                    </option>
                  ))}
              </select>
            </div>
            <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
              {data.enchantments.map((ench) => (
                <div
                  key={ench.key}
                  className="rounded-xl border border-slate-800 bg-slate-950/60 p-3 flex flex-col justify-between gap-2"
                >
                  <div>
                    <div className="text-sm font-medium text-white">
                      {ench.emoji} {ench.display_name}
                    </div>
                    <div className="text-xs text-slate-400">{ench.description}</div>
                    <div className="text-[11px] text-slate-500 mt-1">
                      {ench.cost.orbs} ◎ ·{' '}
                      {ench.cost.materials
                        .map((m) => `${m.quantity}x ${m.item_id} (${m.available})`)
                        .join(', ')}
                    </div>
                  </div>
                  <button
                    type="button"
                    disabled={busy}
                    onClick={() => handleEnchant(ench.key)}
                    className="rounded-lg bg-purple-600/80 hover:bg-purple-500 px-3 py-1.5 text-xs font-semibold text-white cursor-pointer disabled:opacity-40"
                  >
                    Encantar Slot
                  </button>
                </div>
              ))}
            </div>
          </section>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          {data.forgeable.map((item) => (
            <div
              key={item.item_id}
              className="rounded-xl border border-slate-800 bg-slate-900/70 p-4 flex items-center justify-between gap-3"
            >
              <div className="space-y-1">
                <div className="text-sm font-medium text-white">
                  {item.display_name}{' '}
                  <span className="text-xs text-slate-400">
                    ({item.slot_name} · T{item.tier} · {item.profession} Nv.{item.required_level})
                  </span>
                </div>
                <div className="text-xs text-slate-400">
                  Materiais:{' '}
                  {item.inputs
                    .map((m) => `${m.quantity}x ${m.item_id} (tem ${m.available})`)
                    .join(', ')}
                </div>
              </div>
              <button
                type="button"
                disabled={busy || !item.can_forge}
                onClick={() => handleForge(item.item_id)}
                className="shrink-0 rounded-lg bg-amber-600 hover:bg-amber-500 px-3.5 py-1.5 text-xs font-semibold text-white disabled:opacity-40 cursor-pointer"
              >
                Forjar
              </button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
