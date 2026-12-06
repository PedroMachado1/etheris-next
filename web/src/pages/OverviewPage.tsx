import { useState } from 'react';
import { Sparkles, Vault, History, Skull, ArrowUpRight, ArrowDownLeft } from 'lucide-react';
import { api } from '../api/client';
import type { OverviewResponse } from '../api/types';

interface Props {
  overview: OverviewResponse;
  onRefresh: () => Promise<void>;
  onNotify: (msg: string) => void;
  onError: (err: unknown) => void;
}

function StatBar({
  label,
  value,
  max,
  colorClass,
}: {
  label: string;
  value: number;
  max: number;
  colorClass: string;
}) {
  const pct = max > 0 ? Math.min(100, Math.round((value / max) * 100)) : 0;
  return (
    <div className="space-y-1">
      <div className="flex justify-between text-xs">
        <span className="text-slate-300 font-medium">{label}</span>
        <span className="text-slate-400 tabular-nums">
          {value} / {max}
        </span>
      </div>
      <div className="h-2 rounded-full bg-slate-800 overflow-hidden">
        <div className={`h-full rounded-full transition-all ${colorClass}`} style={{ width: `${pct}%` }} />
      </div>
    </div>
  );
}

export function OverviewPage({ overview, onRefresh, onNotify, onError }: Props) {
  const [busy, setBusy] = useState(false);
  const { account, character } = overview;

  async function handleUpgrade(key: string) {
    setBusy(true);
    try {
      const res = await api.post<{ display_name: string; new_rank: number; max_rank: number }>(
        '/api/lineage/upgrade',
        { upgrade: key },
      );
      onNotify(`Upgrade adquirido: ${res.display_name} (Nv ${res.new_rank}/${res.max_rank}).`);
      await onRefresh();
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleDepositRelic(query: string) {
    setBusy(true);
    try {
      const res = await api.post<{ relic: { display_name: string } }>('/api/relics/deposit', {
        query,
      });
      onNotify(`Relíquia guardada no Baú: ${res.relic.display_name}.`);
      await onRefresh();
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleWithdrawRelic(slotOneBased: number) {
    setBusy(true);
    try {
      const res = await api.post<{ relic: { display_name: string } }>('/api/relics/withdraw', {
        slot: slotOneBased,
      });
      onNotify(`Relíquia retirada para sua bolsa: ${res.relic.display_name}.`);
      await onRefresh();
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="space-y-6">
      {character ? (
        <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-6 grid grid-cols-1 lg:grid-cols-[160px_1fr] gap-6 items-center">
          <div className="mx-auto lg:mx-0">
            <img
              src={`/api/me/avatar.png?v=${character.version}`}
              alt={`Retrato de ${character.name}`}
              className="w-36 h-36 rounded-xl border border-slate-700 bg-slate-950 object-cover shadow-lg"
            />
          </div>
          <div className="space-y-4">
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div>
                <div className="flex items-center gap-2">
                  <h2 className="text-2xl font-bold text-white">{character.name}</h2>
                  <span className="text-xs px-2 py-0.5 rounded-full bg-indigo-500/20 text-indigo-300 border border-indigo-500/30">
                    Geração #{character.generation}
                  </span>
                </div>
                <p className="text-sm text-slate-400">
                  {character.region_name} ({character.biome_name}) · {character.age} anos · PL{' '}
                  <strong className="text-slate-200">{character.pl.toLocaleString('pt-BR')}</strong>
                </p>
              </div>
              <div className="flex items-center gap-3">
                <div className="px-3 py-1.5 rounded-xl bg-amber-500/10 border border-amber-500/30 text-amber-300 text-sm font-semibold">
                  ◎ {character.orbs.toLocaleString('pt-BR')} Orbs
                </div>
                <div className="px-3 py-1.5 rounded-xl bg-slate-800 border border-slate-700 text-slate-200 text-sm">
                  AP {character.action_points}/{character.max_action_points}
                </div>
              </div>
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
              <StatBar
                label="Resistência"
                value={character.resistance.value}
                max={character.resistance.max}
                colorClass="bg-emerald-500"
              />
              <StatBar
                label="Vitalidade"
                value={character.vitality.value}
                max={character.vitality.max}
                colorClass="bg-rose-500"
              />
              <StatBar
                label="Éter"
                value={character.ether.value}
                max={character.ether.max}
                colorClass="bg-sky-500"
              />
            </div>

            <div className="flex flex-wrap gap-3 text-xs text-slate-300">
              <span className="px-2.5 py-1 rounded-lg bg-slate-800/80">
                Força Nv.{character.strength_level}
              </span>
              <span className="px-2.5 py-1 rounded-lg bg-slate-800/80">
                Saúde Nv.{character.health_level}
              </span>
              <span className="px-2.5 py-1 rounded-lg bg-slate-800/80">
                Inteligência Nv.{character.intelligence_level}
              </span>
              <span className="px-2.5 py-1 rounded-lg bg-slate-800/80">
                Conhecimento: {character.knowledge_points}
              </span>
              {character.has_active_idle && (
                <span className="px-2.5 py-1 rounded-lg bg-emerald-500/20 text-emerald-300 border border-emerald-500/30">
                  Idle Ativo
                </span>
              )}
              {character.has_active_autofarm && (
                <span className="px-2.5 py-1 rounded-lg bg-amber-500/20 text-amber-300 border border-amber-500/30">
                  Auto-Farm Ativo
                </span>
              )}
            </div>
          </div>
        </div>
      ) : (
        <div className="rounded-2xl border border-amber-500/30 bg-amber-500/10 p-6 text-amber-200">
          Nenhum personagem vivo encontrado na sua conta. Crie um novo sucessor usando{' '}
          <strong>/registrar</strong> no Discord — sua Linhagem (Geração #{account.generation}) e seu
          Baú de Relíquias continuam preservados abaixo.
        </div>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        {/* Linhagem & Upgrades */}
        <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-4">
          <div className="flex items-center justify-between">
            <h3 className="font-semibold text-white flex items-center gap-2">
              <Sparkles className="w-4 h-4 text-indigo-400" />
              Linhagem & Upgrades Permanentes
            </h3>
            <span className="text-sm font-semibold text-indigo-300">
              {account.lineage_points} pts
            </span>
          </div>
          <p className="text-xs text-slate-400">
            Geração atual: #{account.generation} · Teto offline efetivo: {account.offline_cap_hours}h
            · Orbs iniciais: +{account.starting_orbs}
          </p>
          <div className="space-y-3">
            {account.upgrades.map((up) => {
              const maxed = up.next_cost === null;
              const affordable = up.next_cost !== null && account.lineage_points >= up.next_cost;
              return (
                <div
                  key={up.key}
                  className="rounded-xl border border-slate-800 bg-slate-950/60 p-3 flex items-center justify-between gap-3"
                >
                  <div>
                    <div className="text-sm font-medium text-white">
                      {up.emoji} {up.display_name}{' '}
                      <span className="text-xs text-slate-400">
                        ({up.current_rank}/{up.max_rank})
                      </span>
                    </div>
                    <p className="text-xs text-slate-400">{up.description}</p>
                  </div>
                  <button
                    type="button"
                    disabled={busy || maxed || !affordable}
                    onClick={() => handleUpgrade(up.key)}
                    className="shrink-0 rounded-lg px-3 py-1.5 text-xs font-semibold bg-indigo-600 hover:bg-indigo-500 text-white disabled:opacity-40 cursor-pointer"
                  >
                    {maxed ? 'Máximo' : `Comprar (${up.next_cost} pts)`}
                  </button>
                </div>
              );
            })}
          </div>
        </section>

        {/* Baú de Relíquias */}
        <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-4">
          <div className="flex items-center justify-between">
            <h3 className="font-semibold text-white flex items-center gap-2">
              <Vault className="w-4 h-4 text-amber-400" />
              Baú de Relíquias ({account.relic_vault.length}/{account.max_relic_vault_slots})
            </h3>
          </div>
          <div className="space-y-2">
            {account.relic_vault.length === 0 ? (
              <p className="text-xs text-slate-500">Nenhuma relíquia guardada no cofre.</p>
            ) : (
              account.relic_vault.map((r, idx) => (
                <div
                  key={r.id}
                  className="rounded-xl border border-slate-800 bg-slate-950/60 p-3 flex items-center justify-between gap-3"
                >
                  <div>
                    <div className="text-sm font-medium text-amber-200">
                      🌟 {r.display_name} ({r.rarity})
                    </div>
                    <p className="text-xs text-slate-400">{r.passive_description}</p>
                  </div>
                  {character && (
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => handleWithdrawRelic(idx + 1)}
                      className="shrink-0 inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs bg-slate-800 hover:bg-slate-700 text-slate-200 cursor-pointer"
                    >
                      <ArrowDownLeft className="w-3.5 h-3.5" />
                      Retirar
                    </button>
                  )}
                </div>
              ))
            )}
          </div>

          {character && character.relic_bag.length > 0 && (
            <div className="pt-2 border-t border-slate-800 space-y-2">
              <div className="text-xs font-medium text-slate-400">Na bolsa do personagem:</div>
              {character.relic_bag.map((r) => (
                <div
                  key={r.id}
                  className="rounded-xl border border-slate-800 bg-slate-950/40 p-2.5 flex items-center justify-between gap-3"
                >
                  <div className="text-xs text-slate-200">
                    {r.display_name} ({r.rarity})
                  </div>
                  <button
                    type="button"
                    disabled={
                      busy || account.relic_vault.length >= account.max_relic_vault_slots
                    }
                    onClick={() => handleDepositRelic(r.id)}
                    className="inline-flex items-center gap-1 rounded-lg px-2.5 py-1 text-xs bg-amber-600/80 hover:bg-amber-500 text-white disabled:opacity-40 cursor-pointer"
                  >
                    <ArrowUpRight className="w-3.5 h-3.5" />
                    Guardar
                  </button>
                </div>
              ))}
            </div>
          )}
        </section>
      </div>

      {/* Histórico e Personagens Caídos */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-3">
          <h3 className="font-semibold text-white flex items-center gap-2">
            <History className="w-4 h-4 text-sky-400" />
            Event Log ({account.event_log.length})
          </h3>
          <div className="max-h-72 overflow-y-auto space-y-2 pr-1">
            {account.event_log.length === 0 ? (
              <p className="text-xs text-slate-500">Sem eventos registrados ainda.</p>
            ) : (
              account.event_log.map((ev, i) => (
                <div
                  key={`${ev.timestamp}-${i}`}
                  className="rounded-lg bg-slate-950/60 border border-slate-800/80 px-3 py-2 text-xs"
                >
                  <span className="text-slate-500 mr-2">[{ev.kind}]</span>
                  <span className="text-slate-200">{ev.message}</span>
                </div>
              ))
            )}
          </div>
        </section>

        <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-3">
          <h3 className="font-semibold text-white flex items-center gap-2">
            <Skull className="w-4 h-4 text-rose-400" />
            Personagens Caídos ({account.fallen_characters.length})
          </h3>
          <div className="max-h-72 overflow-y-auto space-y-2 pr-1">
            {account.fallen_characters.length === 0 ? (
              <p className="text-xs text-slate-500">Nenhum personagem caiu ainda nesta linhagem.</p>
            ) : (
              account.fallen_characters.map((f) => (
                <div
                  key={f.character_id}
                  className="rounded-lg bg-slate-950/60 border border-slate-800/80 px-3 py-2 text-xs space-y-0.5"
                >
                  <div className="flex justify-between font-medium text-slate-200">
                    <span>
                      {f.name} (Gen #{f.generation})
                    </span>
                    <span className="text-indigo-300">+{f.points_awarded} pts</span>
                  </div>
                  <div className="text-slate-400">
                    PL {f.power_level} · {f.age} anos · Causa: {f.cause}
                  </div>
                </div>
              ))
            )}
          </div>
        </section>
      </div>
    </div>
  );
}
