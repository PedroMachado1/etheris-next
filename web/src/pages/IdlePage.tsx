import { useEffect, useState } from 'react';
import { Play, Square, Download, Sparkles } from 'lucide-react';
import { api } from '../api/client';
import type { IdleSettlement, IdleStateResponse } from '../api/types';

interface Props {
  onRefreshOverview: () => Promise<void>;
  onNotify: (msg: string) => void;
  onError: (err: unknown) => void;
}

export function IdlePage({ onRefreshOverview, onNotify, onError }: Props) {
  const [data, setData] = useState<IdleStateResponse | null>(null);
  const [selectedProf, setSelectedProf] = useState<string>('mining');
  const [spendAction, setSpendAction] = useState<string>('');
  const [spendAmount, setSpendAmount] = useState<string>('100');
  const [busy, setBusy] = useState(false);

  async function load() {
    try {
      const res = await api.get<IdleStateResponse>('/api/idle');
      setData(res);
      if (res.professions.length > 0 && !res.professions.some((p) => p.key === selectedProf)) {
        setSelectedProf(res.professions[0].key);
      }
    } catch (err) {
      onError(err);
    }
  }

  useEffect(() => {
    void load();
  }, []);

  async function handleStart(actionId: string) {
    setBusy(true);
    try {
      await api.post('/api/idle/start', { action_id: actionId });
      onNotify(`Sessão Idle iniciada em '${actionId}'.`);
      await Promise.all([load(), onRefreshOverview()]);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleClaimOrStop(kind: 'claim' | 'stop') {
    setBusy(true);
    try {
      const rep = await api.post<IdleSettlement>(`/api/idle/${kind}`);
      onNotify(
        `${kind === 'claim' ? 'Resgate' : 'Idle encerrado'}: ${rep.cycles_completed} ciclos (+${rep.xp_gained} XP em ${rep.profession}).`,
      );
      await Promise.all([load(), onRefreshOverview()]);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleSpendMastery(e: React.FormEvent) {
    e.preventDefault();
    const currentProf = data?.professions.find((p) => p.key === selectedProf) ?? data?.professions[0];
    const targetAction = spendAction || (currentProf?.actions[0]?.id ?? '');
    const amount = Number(spendAmount);
    if (!Number.isFinite(amount) || amount <= 0 || !targetAction) return;
    setBusy(true);
    try {
      const res = await api.post<{
        profession: string;
        action_id: string;
        node_level_before: number;
        node_level_after: number;
      }>('/api/mastery/spend', {
        profession: selectedProf,
        action_id: targetAction,
        amount: Math.floor(amount),
      });
      onNotify(
        `Maestria de ${res.action_id} (${res.profession}) subiu de Nv.${res.node_level_before} para Nv.${res.node_level_after}.`,
      );
      await load();
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  if (!data) {
    return <div className="text-sm text-slate-400">Carregando profissões e sessão Idle...</div>;
  }

  const prof = data.professions.find((p) => p.key === selectedProf) ?? data.professions[0];

  return (
    <div className="space-y-6">
      {/* Sessão Ativa */}
      <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h2 className="text-lg font-semibold text-white">Idle Offline & 9 Profissões</h2>
            <p className="text-xs text-slate-400">
              Região atual: <strong className="text-slate-200">{data.region}</strong> ({data.biome})
              · Teto offline: <strong className="text-slate-200">{data.offline_cap_hours}h</strong>
            </p>
          </div>
          {data.active_session && (
            <div className="flex items-center gap-2">
              <button
                type="button"
                disabled={busy}
                onClick={() => handleClaimOrStop('claim')}
                className="inline-flex items-center gap-1.5 rounded-xl bg-emerald-600 hover:bg-emerald-500 px-3.5 py-2 text-xs font-semibold text-white cursor-pointer disabled:opacity-50"
              >
                <Download className="w-3.5 h-3.5" />
                Resgatar Agora
              </button>
              <button
                type="button"
                disabled={busy}
                onClick={() => handleClaimOrStop('stop')}
                className="inline-flex items-center gap-1.5 rounded-xl bg-rose-600/80 hover:bg-rose-500 px-3.5 py-2 text-xs font-semibold text-white cursor-pointer disabled:opacity-50"
              >
                <Square className="w-3.5 h-3.5" />
                Parar
              </button>
            </div>
          )}
        </div>

        {data.active_session && data.preview ? (
          <div className="rounded-xl border border-emerald-500/30 bg-emerald-500/10 p-4 grid grid-cols-2 sm:grid-cols-4 gap-4 text-xs">
            <div>
              <div className="text-emerald-300 font-semibold">{data.preview.action_name}</div>
              <div className="text-slate-300">{data.preview.profession}</div>
            </div>
            <div>
              <div className="text-slate-400">Ciclos Acumulados</div>
              <div className="text-white font-semibold">{data.preview.cycles_completed}</div>
            </div>
            <div>
              <div className="text-slate-400">XP Pendente</div>
              <div className="text-white font-semibold">+{data.preview.xp_gained} XP</div>
            </div>
            <div>
              <div className="text-slate-400">Itens Produzidos</div>
              <div className="text-white font-semibold">
                {data.preview.produced_items.map(([id, q]) => `${q}x ${id}`).join(', ') || '—'}
              </div>
            </div>
          </div>
        ) : (
          <div className="rounded-xl border border-slate-800 bg-slate-950/60 p-4 text-xs text-slate-400">
            Nenhuma atividade Idle ativa no momento. Escolha uma profissão e clique em{' '}
            <strong>Iniciar</strong> abaixo.
          </div>
        )}
      </section>

      {/* Seletor das 9 Profissões */}
      <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-2.5">
        {data.professions.map((p) => {
          const active = p.key === prof.key;
          return (
            <button
              key={p.key}
              type="button"
              onClick={() => {
                setSelectedProf(p.key);
                setSpendAction(p.actions[0]?.id ?? '');
              }}
              className={`rounded-xl border p-3 text-left transition cursor-pointer ${
                active
                  ? 'border-indigo-500 bg-indigo-500/15'
                  : 'border-slate-800 bg-slate-900/70 hover:border-slate-700'
              }`}
            >
              <div className="flex items-center justify-between text-xs font-semibold text-white">
                <span>
                  {p.emoji} {p.display_name}
                </span>
                <span className="text-indigo-300">Nv.{p.level}</span>
              </div>
              <div className="mt-1 text-[11px] text-slate-400">
                Pool: {p.pool_percent.toFixed(1)}%
              </div>
            </button>
          );
        })}
      </div>

      {/* Detalhes da Profissão Selecionada */}
      {prof && (
        <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-5">
          <div className="flex flex-wrap items-center justify-between gap-4">
            <div>
              <h3 className="text-lg font-semibold text-white">
                {prof.emoji} {prof.display_name} · Nível {prof.level}
              </h3>
              <p className="text-xs text-slate-400">
                Categoria: {prof.category} · XP: {prof.xp.toLocaleString('pt-BR')} / Próximo:{' '}
                {prof.next_level_xp.toLocaleString('pt-BR')} · Pool de Maestria:{' '}
                {prof.pool_xp.toLocaleString('pt-BR')} / {prof.max_pool_xp.toLocaleString('pt-BR')} (
                {prof.pool_percent.toFixed(1)}%)
              </p>
              <div className="flex gap-1.5 mt-2">
                {[10, 25, 50, 95].map((cp) => {
                  const unlocked = prof.checkpoints_unlocked.includes(cp);
                  return (
                    <span
                      key={cp}
                      className={`text-[11px] px-2 py-0.5 rounded-full border ${
                        unlocked
                          ? 'border-amber-500/40 bg-amber-500/15 text-amber-300'
                          : 'border-slate-800 bg-slate-950 text-slate-500'
                      }`}
                    >
                      Marco {cp}%
                    </span>
                  );
                })}
              </div>
            </div>

            <form
              onSubmit={handleSpendMastery}
              className="flex flex-wrap items-center gap-2 rounded-xl border border-slate-800 bg-slate-950/60 p-2.5"
            >
              <Sparkles className="w-4 h-4 text-amber-400" />
              <select
                value={spendAction || (prof.actions[0]?.id ?? '')}
                onChange={(e) => setSpendAction(e.target.value)}
                className="rounded-lg bg-slate-900 border border-slate-700 px-2 py-1 text-xs text-white"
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
                className="w-24 rounded-lg bg-slate-900 border border-slate-700 px-2 py-1 text-xs text-white"
              />
              <button
                type="submit"
                disabled={busy || prof.pool_xp === 0}
                className="rounded-lg bg-amber-600 hover:bg-amber-500 px-3 py-1 text-xs font-semibold text-white disabled:opacity-40 cursor-pointer"
              >
                Investir Pool
              </button>
            </form>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            {prof.actions.map((act) => {
              const isActive = data.active_session?.action_id === act.id;
              const disabled =
                busy || !act.available_in_region || !act.level_met || !act.has_inputs;
              return (
                <div
                  key={act.id}
                  className={`rounded-xl border p-4 flex items-center justify-between gap-3 ${
                    isActive
                      ? 'border-emerald-500/40 bg-emerald-500/10'
                      : 'border-slate-800 bg-slate-950/60'
                  }`}
                >
                  <div className="space-y-1">
                    <div className="text-sm font-medium text-white">
                      {act.display_name}{' '}
                      <span className="text-xs text-slate-400">
                        (Nv.{act.required_level} · Maestria {act.node_mastery_level})
                      </span>
                    </div>
                    <div className="text-xs text-slate-400">
                      {(act.effective_interval_ms / 1000).toFixed(1)}s · +{act.base_xp} XP ·
                      Produz {act.output_quantity}x <code>{act.output_item_id}</code>
                    </div>
                    {act.inputs.length > 0 && (
                      <div className="text-[11px] text-slate-400">
                        Insumos:{' '}
                        {act.inputs
                          .map((i) => `${i.quantity}x ${i.item_id} (tem ${i.available})`)
                          .join(', ')}
                      </div>
                    )}
                    {!act.available_in_region && (
                      <div className="text-[11px] text-amber-400">Indisponível neste bioma</div>
                    )}
                  </div>
                  <button
                    type="button"
                    disabled={disabled}
                    onClick={() => handleStart(act.id)}
                    className="shrink-0 inline-flex items-center gap-1 rounded-lg bg-indigo-600 hover:bg-indigo-500 px-3 py-1.5 text-xs font-semibold text-white disabled:opacity-40 cursor-pointer"
                  >
                    <Play className="w-3.5 h-3.5" />
                    {isActive ? 'Ativo' : 'Iniciar'}
                  </button>
                </div>
              );
            })}
          </div>
        </section>
      )}
    </div>
  );
}
