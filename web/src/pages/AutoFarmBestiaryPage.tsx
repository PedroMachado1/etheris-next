import { useEffect, useState } from 'react';
import { Swords, BookOpen, Play, Download, Square, AlertTriangle } from 'lucide-react';
import { api } from '../api/client';
import type { AutoFarmOverviewResponse, AutoFarmSettlement, BestiaryResponse } from '../api/types';

interface Props {
  onRefreshOverview: () => Promise<void>;
  onNotify: (msg: string) => void;
  onError: (err: unknown) => void;
}

export function AutoFarmBestiaryPage({ onRefreshOverview, onNotify, onError }: Props) {
  const [af, setAf] = useState<AutoFarmOverviewResponse | null>(null);
  const [bestiary, setBestiary] = useState<BestiaryResponse | null>(null);
  const [selectedTarget, setSelectedTarget] = useState('');
  const [selectedFood, setSelectedFood] = useState('');
  const [safetyPct, setSafetyPct] = useState(30);
  const [riskyMode, setRiskyMode] = useState(false);
  const [search, setSearch] = useState('');
  const [filterKind, setFilterKind] = useState<'all' | 'discovered' | 'bosses'>('all');
  const [busy, setBusy] = useState(false);

  async function loadAll() {
    try {
      const [afRes, bestRes] = await Promise.all([
        api.get<AutoFarmOverviewResponse>('/api/autofarm'),
        api.get<BestiaryResponse>('/api/bestiary'),
      ]);
      setAf(afRes);
      setBestiary(bestRes);
      if (!selectedTarget && afRes.available_targets.length > 0) {
        setSelectedTarget(afRes.available_targets[0].query);
      }
      if (!selectedFood && afRes.available_foods.length > 0) {
        setSelectedFood(afRes.available_foods[0].item_id);
      }
    } catch (err) {
      onError(err);
    }
  }

  useEffect(() => {
    void loadAll();
  }, []);

  async function handleStartAutoFarm(e: React.FormEvent) {
    e.preventDefault();
    if (!selectedTarget) return;
    setBusy(true);
    try {
      const res = await api.post<{ session: { target: { display_name: string } } }>(
        '/api/autofarm/start',
        {
          target: selectedTarget,
          food_item_id: selectedFood || null,
          safety_threshold_pct: safetyPct,
          risky_mode: riskyMode,
        },
      );
      onNotify(`Auto-Farm iniciado contra ${res.session.target.display_name}.`);
      await Promise.all([loadAll(), onRefreshOverview()]);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleSettle(mode: 'claim' | 'stop') {
    setBusy(true);
    try {
      const rep = await api.post<AutoFarmSettlement>(`/api/autofarm/${mode}`);
      onNotify(
        `${mode === 'claim' ? 'Resgate' : 'Auto-Farm parado'}: ${rep.kills_completed} abates (+${rep.orbs_gained} ◎, +${rep.xp_gained} XP).`,
      );
      await Promise.all([loadAll(), onRefreshOverview()]);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  const filteredEnemies =
    bestiary?.enemies.filter((e) => {
      if (filterKind === 'discovered' && !e.discovered) return false;
      if (filterKind === 'bosses' && !e.is_boss) return false;
      if (search.trim()) {
        const q = search.trim().toLowerCase();
        return e.name.toLowerCase().includes(q) || e.id.toLowerCase().includes(q);
      }
      return true;
    }) ?? [];

  return (
    <div className="space-y-6">
      {/* Auto-Farm */}
      <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h2 className="text-lg font-semibold text-white flex items-center gap-2">
              <Swords className="w-4 h-4 text-amber-400" />
              Auto-Farm Determinístico
            </h2>
            {af && (
              <p className="text-xs text-slate-400">
                Resistência atual: {af.character_resistance}/{af.character_max_resistance} · Teto
                offline: {af.offline_cap_hours}h
              </p>
            )}
          </div>
          {af?.active_session && (
            <div className="flex gap-2">
              <button
                type="button"
                disabled={busy}
                onClick={() => handleSettle('claim')}
                className="inline-flex items-center gap-1.5 rounded-xl bg-emerald-600 hover:bg-emerald-500 px-3.5 py-2 text-xs font-semibold text-white cursor-pointer"
              >
                <Download className="w-3.5 h-3.5" />
                Resgatar
              </button>
              <button
                type="button"
                disabled={busy}
                onClick={() => handleSettle('stop')}
                className="inline-flex items-center gap-1.5 rounded-xl bg-rose-600/80 hover:bg-rose-500 px-3.5 py-2 text-xs font-semibold text-white cursor-pointer"
              >
                <Square className="w-3.5 h-3.5" />
                Parar
              </button>
            </div>
          )}
        </div>

        {af?.active_session && af.preview ? (
          <div className="rounded-xl border border-amber-500/30 bg-amber-500/10 p-4 grid grid-cols-2 sm:grid-cols-4 gap-4 text-xs">
            <div>
              <div className="font-semibold text-amber-200">{af.preview.target_name}</div>
              <div className="text-slate-300">
                {af.preview.risky_mode ? 'Modo Arriscado' : 'Modo Seguro'}
              </div>
            </div>
            <div>
              <div className="text-slate-400">Abates</div>
              <div className="text-white font-semibold">{af.preview.kills_completed}</div>
            </div>
            <div>
              <div className="text-slate-400">Orbs / XP</div>
              <div className="text-white font-semibold">
                +{af.preview.orbs_gained} ◎ · +{af.preview.xp_gained} XP
              </div>
            </div>
            <div>
              <div className="text-slate-400">Comida gasta</div>
              <div className="text-white font-semibold">{af.preview.food_consumed}</div>
            </div>
          </div>
        ) : af ? (
          af.available_targets.length === 0 ? (
            <p className="text-xs text-slate-400">
              Vença ao menos 1 inimigo ou Dungeon manualmente no Discord para liberar o Auto-Farm no
              Bestiário.
            </p>
          ) : (
            <form onSubmit={handleStartAutoFarm} className="grid grid-cols-1 md:grid-cols-4 gap-3">
              <select
                value={selectedTarget}
                onChange={(e) => setSelectedTarget(e.target.value)}
                className="rounded-xl bg-slate-950 border border-slate-700 px-3 py-2 text-xs text-white"
              >
                {af.available_targets.map((t) => (
                  <option key={t.target_key} value={t.query}>
                    {t.display_name} ({t.kind} · {t.kills} abates)
                  </option>
                ))}
              </select>

              <select
                value={selectedFood}
                onChange={(e) => setSelectedFood(e.target.value)}
                className="rounded-xl bg-slate-950 border border-slate-700 px-3 py-2 text-xs text-white"
              >
                <option value="">Sem Auto-Eat</option>
                {af.available_foods.map((f) => (
                  <option key={f.item_id} value={f.item_id}>
                    {f.display_name} ×{f.quantity} (+{f.heal_amount} Res)
                  </option>
                ))}
              </select>

              <div className="flex items-center gap-2 rounded-xl bg-slate-950 border border-slate-700 px-3 py-2 text-xs">
                <span className="text-slate-400">Limiar:</span>
                <input
                  type="number"
                  min={15}
                  max={80}
                  value={safetyPct}
                  onChange={(e) => setSafetyPct(Number(e.target.value))}
                  className="w-14 bg-slate-900 border border-slate-700 rounded px-1.5 py-0.5 text-white"
                />
                <span className="text-slate-400">%</span>
              </div>

              <div className="flex items-center justify-between gap-2">
                <label className="inline-flex items-center gap-1.5 text-xs text-rose-300 cursor-pointer">
                  <input
                    type="checkbox"
                    checked={riskyMode}
                    onChange={(e) => setRiskyMode(e.target.checked)}
                  />
                  <AlertTriangle className="w-3.5 h-3.5" />
                  Arriscado
                </label>
                <button
                  type="submit"
                  disabled={busy}
                  className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-600 hover:bg-indigo-500 px-3.5 py-2 text-xs font-semibold text-white cursor-pointer"
                >
                  <Play className="w-3.5 h-3.5" />
                  Iniciar
                </button>
              </div>
            </form>
          )
        ) : null}
      </section>

      {/* Bestiário & Lore */}
      {bestiary && (
        <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h3 className="text-lg font-semibold text-white flex items-center gap-2">
                <BookOpen className="w-4 h-4 text-sky-400" />
                Bestiário ({bestiary.overview.completion_pct}% completo)
              </h3>
              <p className="text-xs text-slate-400">
                Inimigos: {bestiary.overview.discovered_enemies}/{bestiary.overview.total_enemies} ·
                Bosses: {bestiary.overview.defeated_bosses}/{bestiary.overview.total_bosses} ·
                Dungeons: {bestiary.overview.cleared_dungeons}/{bestiary.overview.total_dungeons} ·
                Total abates: {bestiary.overview.total_kills}
              </p>
            </div>
            <div className="flex flex-wrap gap-2">
              <input
                type="text"
                value={search}
                onChange={(e) => setSearch(e.target.value)}
                placeholder="Buscar inimigo..."
                className="rounded-lg bg-slate-950 border border-slate-700 px-3 py-1.5 text-xs text-white"
              />
              {(['all', 'discovered', 'bosses'] as const).map((kind) => (
                <button
                  key={kind}
                  type="button"
                  onClick={() => setFilterKind(kind)}
                  className={`rounded-lg px-2.5 py-1.5 text-xs cursor-pointer ${
                    filterKind === kind
                      ? 'bg-indigo-600 text-white'
                      : 'bg-slate-800 text-slate-300'
                  }`}
                >
                  {kind === 'all' ? 'Todos' : kind === 'discovered' ? 'Descobertos' : 'Bosses'}
                </button>
              ))}
            </div>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3 max-h-96 overflow-y-auto pr-1">
            {filteredEnemies.map((e) => (
              <div
                key={e.id}
                className={`rounded-xl border p-3 text-xs space-y-1 ${
                  e.discovered
                    ? 'border-slate-700 bg-slate-950/70'
                    : 'border-slate-800/60 bg-slate-950/30 opacity-65'
                }`}
              >
                <div className="flex items-center justify-between font-semibold text-white">
                  <span>
                    {e.is_boss ? '👑 ' : ''}
                    {e.name}
                  </span>
                  <span className="text-slate-400">{e.combat_style}</span>
                </div>
                <div className="text-slate-400">
                  Abates: {e.kills} · Auto-Farm: {e.auto_farm_unlocked ? 'Liberado' : 'Bloqueado'}
                </div>
                {e.weaknesses.length > 0 && (
                  <div className="text-emerald-300">Fraquezas: {e.weaknesses.join(', ')}</div>
                )}
              </div>
            ))}
          </div>

          <div className="pt-3 border-t border-slate-800 grid grid-cols-1 md:grid-cols-2 gap-3">
            {bestiary.dungeons.map((d) => (
              <div
                key={d.id}
                className="rounded-xl border border-slate-800 bg-slate-950/60 p-3 text-xs flex justify-between"
              >
                <span>
                  {d.emoji} <strong>{d.display_name}</strong> (T{d.tier} · PL {d.recommended_pl})
                </span>
                <span className={d.cleared ? 'text-emerald-400' : 'text-slate-500'}>
                  {d.cleared ? `Concluída (${d.kills}x)` : 'Não concluída'}
                </span>
              </div>
            ))}
          </div>

          <div className="pt-3 border-t border-slate-800 space-y-2">
            <div className="text-xs font-semibold text-slate-300">Códice de Lore</div>
            <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
              {bestiary.lore.map((l) => (
                <div
                  key={l.id}
                  className="rounded-lg border border-slate-800 bg-slate-950/50 p-2.5 text-xs"
                >
                  <div className="font-semibold text-slate-200">{l.title}</div>
                  <div className="text-slate-400">{l.summary}</div>
                </div>
              ))}
            </div>
          </div>
        </section>
      )}
    </div>
  );
}
