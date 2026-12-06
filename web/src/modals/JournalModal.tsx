import { useEffect, useState } from 'react';
import { BookOpen, Crown, Flag, ScrollText, Shield } from 'lucide-react';
import { gameApi } from '../api/client';
import type {
  BestiaryResponse,
  CockpitResponse,
  FactionsResponse,
  QuestsResponse,
} from '../api/types';
import { ModalFrame } from '../components/ModalFrame';

interface JournalModalProps {
  onClose: () => void;
  onCockpitRefresh: (cockpit: CockpitResponse, message?: string) => void;
  onError: (err: unknown) => void;
}

export function JournalModal({ onClose, onCockpitRefresh, onError }: JournalModalProps) {
  const [tab, setTab] = useState<'quests' | 'factions' | 'endings' | 'bestiary'>('quests');
  const [questsData, setQuestsData] = useState<QuestsResponse | null>(null);
  const [factionsData, setFactionsData] = useState<FactionsResponse | null>(null);
  const [bestiaryData, setBestiaryData] = useState<BestiaryResponse | null>(null);
  const [search, setSearch] = useState('');
  const [busy, setBusy] = useState(false);

  async function loadAll() {
    try {
      const [q, f, b] = await Promise.all([
        gameApi.getQuests(),
        gameApi.getFactions(),
        gameApi.getBestiary(),
      ]);
      setQuestsData(q);
      setFactionsData(f);
      setBestiaryData(b);
    } catch (err) {
      onError(err);
    }
  }

  useEffect(() => {
    void loadAll();
  }, []);

  async function handleQuestAction(
    action: 'start' | 'deliver' | 'abandon',
    questId: string,
  ) {
    setBusy(true);
    try {
      const res =
        action === 'start'
          ? await gameApi.startQuest(questId)
          : action === 'deliver'
            ? await gameApi.deliverQuest(questId)
            : await gameApi.abandonQuest(questId);
      setQuestsData(res.quests);
      onCockpitRefresh(res.cockpit, res.message);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handlePledge(factionId: string) {
    setBusy(true);
    try {
      const res = await gameApi.pledgeFaction(factionId);
      setFactionsData(res.factions);
      onCockpitRefresh(res.cockpit, res.message);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleClaimEnding(endingId: string) {
    setBusy(true);
    try {
      const res = await gameApi.claimEnding(endingId);
      setFactionsData(res.factions);
      onCockpitRefresh(res.cockpit, res.message);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  const filteredEnemies =
    bestiaryData?.enemies.filter((e) => {
      if (!search.trim()) return true;
      const q = search.trim().toLowerCase();
      return e.name.toLowerCase().includes(q) || e.id.toLowerCase().includes(q);
    }) ?? [];

  return (
    <ModalFrame
      title="Diário do Aventureiro — Quests, Facções, Finais & Bestiário"
      subtitle="Acompanhe contratos narrativos, reputação política, legados finais e o códice completo"
      icon={<ScrollText className="w-5 h-5" />}
      onClose={onClose}
    >
      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          onClick={() => setTab('quests')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'quests' ? 'stone-btn-gold' : ''
          }`}
        >
          <Flag className="w-3.5 h-3.5" />
          Quests ({questsData?.quests.filter((q) => q.status === 'active').length ?? 0})
        </button>
        <button
          type="button"
          onClick={() => setTab('factions')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'factions' ? 'stone-btn-gold' : ''
          }`}
        >
          <Shield className="w-3.5 h-3.5" />
          Facções (4)
        </button>
        <button
          type="button"
          onClick={() => setTab('endings')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'endings' ? 'stone-btn-ether' : ''
          }`}
        >
          <Crown className="w-3.5 h-3.5" />
          Finais ({factionsData?.unlocked_endings.length ?? 0}/5)
        </button>
        <button
          type="button"
          onClick={() => setTab('bestiary')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'bestiary' ? 'stone-btn-gold' : ''
          }`}
        >
          <BookOpen className="w-3.5 h-3.5" />
          Bestiário ({bestiaryData?.overview.completion_pct ?? 0}%)
        </button>
      </div>

      {tab === 'quests' && (
        <div className="space-y-3">
          {!questsData ? (
            <div className="text-sm text-slate-400">Carregando quests...</div>
          ) : (
            <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
              {questsData.quests.map((q) => (
                <div
                  key={q.id}
                  className={`stone-inset p-3 flex flex-col justify-between gap-2.5 ${
                    q.status === 'completed' ? 'opacity-75' : ''
                  }`}
                >
                  <div className="space-y-1.5">
                    <div className="flex items-center justify-between gap-2">
                      <span className="font-pixel text-xs text-amber-200">
                        {q.category_emoji} {q.title}
                      </span>
                      <span
                        className={`font-pixel text-[9px] px-1.5 py-0.5 border ${
                          q.status === 'active'
                            ? 'bg-emerald-950 border-emerald-700 text-emerald-200'
                            : q.status === 'completed'
                              ? 'bg-amber-950 border-amber-700 text-amber-200'
                              : q.status === 'available'
                                ? 'bg-sky-950 border-sky-700 text-sky-200'
                                : 'bg-slate-900 border-slate-700 text-slate-400'
                        }`}
                      >
                        {q.status.toUpperCase()}
                      </span>
                    </div>
                    <p className="text-sm text-[#c7baa0] leading-snug">{q.description}</p>
                    <div className="space-y-1">
                      {q.objectives.map((obj) => (
                        <div key={obj.id} className="text-xs flex justify-between gap-2">
                          <span className={obj.done ? 'text-emerald-300 line-through' : 'text-[#efe4cc]'}>
                            • {obj.description}
                          </span>
                          <span className="text-amber-300 tabular-nums shrink-0">
                            {obj.current}/{obj.required}
                          </span>
                        </div>
                      ))}
                    </div>
                    <div className="text-xs text-purple-300">
                      Recompensas: {q.rewards_summary.join(' · ')}
                    </div>
                    {q.locked_reason && (
                      <div className="text-xs text-rose-300">Requisito: {q.locked_reason}</div>
                    )}
                  </div>

                  <div className="flex gap-2">
                    {q.status === 'available' && (
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() => void handleQuestAction('start', q.id)}
                        className="stone-btn stone-btn-gold flex-1 py-1.5 text-[10px] font-pixel"
                      >
                        Aceitar Quest
                      </button>
                    )}
                    {q.status === 'active' && (
                      <>
                        <button
                          type="button"
                          disabled={busy || !q.can_deliver}
                          onClick={() => void handleQuestAction('deliver', q.id)}
                          className="stone-btn stone-btn-emerald flex-1 py-1.5 text-[10px] font-pixel"
                        >
                          Entregar
                        </button>
                        <button
                          type="button"
                          disabled={busy}
                          onClick={() => void handleQuestAction('abandon', q.id)}
                          className="stone-btn stone-btn-crimson px-3 py-1.5 text-[10px] font-pixel"
                        >
                          Abandonar
                        </button>
                      </>
                    )}
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      )}

      {tab === 'factions' && factionsData && (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          {factionsData.factions.map((f) => {
            const pct = Math.round(
              ((f.reputation - f.min_reputation) /
                Math.max(1, f.max_reputation - f.min_reputation)) *
                100,
            );
            return (
              <div
                key={f.id}
                className="stone-inset p-3 flex flex-col justify-between gap-2.5"
              >
                <div className="space-y-1.5">
                  <div className="flex items-center justify-between gap-2">
                    <span className="font-pixel text-xs text-amber-200">
                      {f.emoji} {f.display_name}
                    </span>
                    <span className="font-pixel text-[10px] px-1.5 py-0.5 bg-black/50 border border-amber-700/60 text-amber-200">
                      {f.rank_label} ({f.reputation})
                    </span>
                  </div>
                  <p className="text-sm text-[#c7baa0] leading-snug">{f.description}</p>
                  <div className="h-2 bg-black border border-slate-800 overflow-hidden">
                    <div
                      className={`h-full ${
                        f.reputation >= 100
                          ? 'bg-emerald-500'
                          : f.reputation < 0
                            ? 'bg-rose-500'
                            : 'bg-amber-400'
                      }`}
                      style={{ width: `${Math.max(2, Math.min(100, pct))}%` }}
                    />
                  </div>
                  <div className="text-xs text-[#9c8f77] flex justify-between">
                    <span>Sede: {f.headquarters_region}</span>
                    <span>Loja: {(f.discount_multiplier * 100).toFixed(0)}% preço</span>
                  </div>
                  {f.rival_name && (
                    <div className="text-xs text-rose-300">Rival: {f.rival_name}</div>
                  )}
                </div>

                <button
                  type="button"
                  disabled={busy || f.pledged}
                  onClick={() => void handlePledge(f.id)}
                  className={`stone-btn py-1.5 text-[10px] font-pixel ${
                    f.pledged ? 'stone-btn-emerald' : 'stone-btn-gold'
                  }`}
                >
                  {f.pledged ? 'Juramento Ativo' : 'Firmar Juramento'}
                </button>
              </div>
            );
          })}
        </div>
      )}

      {tab === 'endings' && factionsData && (
        <div className="space-y-3">
          {factionsData.lineage_ending_bonuses.length > 0 && (
            <div className="stone-inset p-3 text-sm text-purple-200">
              <strong>Bônus Ativos de Finais Desbloqueados:</strong>{' '}
              {factionsData.lineage_ending_bonuses.join(' · ')}
            </div>
          )}

          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            {factionsData.endings.map((end) => (
              <div
                key={end.id}
                className="stone-inset p-3 flex flex-col justify-between gap-2.5"
              >
                <div className="space-y-1.5">
                  <div className="flex items-center justify-between gap-2">
                    <span className="font-pixel text-xs text-amber-200">
                      {end.emoji} {end.display_name}
                    </span>
                    <span
                      className={`font-pixel text-[9px] px-1.5 py-0.5 border ${
                        end.unlocked
                          ? 'bg-purple-950 border-purple-600 text-purple-200'
                          : end.eligible
                            ? 'bg-emerald-950 border-emerald-600 text-emerald-200'
                            : 'bg-slate-900 border-slate-700 text-slate-400'
                      }`}
                    >
                      {end.unlocked ? 'CONQUISTADO' : end.eligible ? 'ELEGÍVEL' : 'BLOQUEADO'}
                    </span>
                  </div>
                  <p className="text-sm text-[#d6c9b0] leading-snug">{end.summary}</p>
                  <div className="text-xs text-emerald-300">
                    Bônus de Linhagem: {end.lineage_bonus_description}
                  </div>
                  {end.missing_requirements.length > 0 && (
                    <ul className="text-xs text-rose-300 list-disc list-inside">
                      {end.missing_requirements.map((req, idx) => (
                        <li key={idx}>{req}</li>
                      ))}
                    </ul>
                  )}
                </div>

                <button
                  type="button"
                  disabled={busy || end.unlocked || !end.eligible}
                  onClick={() => void handleClaimEnding(end.id)}
                  className="stone-btn stone-btn-ether py-1.5 text-[10px] font-pixel"
                >
                  {end.unlocked
                    ? 'Final Registrado na Linhagem'
                    : end.eligible
                      ? 'Reivindicar Final'
                      : 'Requisitos Pendentes'}
                </button>
              </div>
            ))}
          </div>
        </div>
      )}

      {tab === 'bestiary' && bestiaryData && (
        <div className="space-y-4">
          <div className="stone-inset p-3 flex flex-wrap items-center justify-between gap-3">
            <div className="text-sm text-[#e0d3b8]">
              Inimigos: {bestiaryData.overview.discovered_enemies}/
              {bestiaryData.overview.total_enemies} · Bosses:{' '}
              {bestiaryData.overview.defeated_bosses}/{bestiaryData.overview.total_bosses} ·
              Dungeons: {bestiaryData.overview.cleared_dungeons}/
              {bestiaryData.overview.total_dungeons} · Abates: {bestiaryData.overview.total_kills}
            </div>
            <input
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Buscar no bestiário..."
              className="stone-inset px-2.5 py-1 text-sm text-[#efe4cc] placeholder-[#82755f] focus:outline-none"
            />
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-2.5 max-h-64 overflow-y-auto stone-scroll pr-1">
            {filteredEnemies.map((e) => (
              <div
                key={e.id}
                className={`stone-inset p-2.5 text-sm space-y-0.5 ${
                  e.discovered ? '' : 'opacity-60'
                }`}
              >
                <div className="flex justify-between font-pixel text-[10px] text-amber-200">
                  <span>
                    {e.is_boss ? '👑 ' : ''}
                    {e.name}
                  </span>
                  <span className="text-sky-300">{e.combat_style}</span>
                </div>
                <div className="text-xs text-[#b5a78e]">
                  Abates: {e.kills} · Auto-Farm: {e.auto_farm_unlocked ? 'Liberado' : 'Bloqueado'}
                </div>
                {e.weaknesses.length > 0 && (
                  <div className="text-xs text-emerald-300">
                    Fraquezas: {e.weaknesses.join(', ')}
                  </div>
                )}
              </div>
            ))}
          </div>

          <div className="space-y-2">
            <h3 className="font-pixel text-xs text-amber-200">
              Códice de Lore ({bestiaryData.lore.filter((l) => l.discovered).length}/
              {bestiaryData.lore.length})
            </h3>
            <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5">
              {bestiaryData.lore.map((l) => (
                <div
                  key={l.id}
                  className={`stone-inset p-2.5 ${l.discovered ? '' : 'opacity-55'}`}
                >
                  <div className="font-pixel text-[10px] text-amber-200">{l.title}</div>
                  <p className="text-sm text-[#c7baa0] leading-snug mt-0.5">{l.summary}</p>
                </div>
              ))}
            </div>
          </div>
        </div>
      )}
    </ModalFrame>
  );
}
