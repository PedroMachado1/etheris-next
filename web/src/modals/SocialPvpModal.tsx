import { useEffect, useState } from 'react';
import { Send, Skull, Sparkles, Swords, Trophy } from 'lucide-react';
import { gameApi } from '../api/client';
import type {
  AccountOverviewDto,
  CockpitInventoryItemDto,
  CockpitResponse,
  PvpOverviewResponse,
  RankingsResponse,
} from '../api/types';
import { ModalFrame } from '../components/ModalFrame';

interface SocialPvpModalProps {
  account: AccountOverviewDto;
  inventory: CockpitInventoryItemDto[];
  orbs: number;
  onClose: () => void;
  onCockpitRefresh: (cockpit: CockpitResponse, message?: string) => void;
  onRefreshCockpitOnly: () => Promise<unknown>;
  onNotify: (msg: string) => void;
  onError: (err: unknown) => void;
}

export function SocialPvpModal({
  account,
  inventory,
  orbs,
  onClose,
  onCockpitRefresh,
  onRefreshCockpitOnly,
  onNotify,
  onError,
}: SocialPvpModalProps) {
  const [tab, setTab] = useState<'pvp' | 'send' | 'lineage' | 'rankings'>('pvp');
  const [pvpData, setPvpData] = useState<PvpOverviewResponse | null>(null);
  const [rankings, setRankings] = useState<RankingsResponse | null>(null);
  const [rankRegion, setRankRegion] = useState('global');
  const [rankMode, setRankMode] = useState<'pl' | 'orbs'>('pl');

  const [pvpTargetId, setPvpTargetId] = useState('');
  const [pvpWager, setPvpWager] = useState('0');
  const [pvpCasual, setPvpCasual] = useState(true);

  const [sendTargetId, setSendTargetId] = useState('');
  const [sendKind, setSendKind] = useState<'orbs' | 'item'>('orbs');
  const [sendAmount, setSendAmount] = useState('100');
  const [sendItemId, setSendItemId] = useState(inventory[0]?.item_id ?? '');

  const [busy, setBusy] = useState(false);

  async function loadPvp() {
    try {
      const res = await gameApi.getPvp();
      setPvpData(res);
    } catch (err) {
      onError(err);
    }
  }

  async function loadRankings(region: string) {
    try {
      const res = await gameApi.getRankings(region);
      setRankings(res);
    } catch (err) {
      onError(err);
    }
  }

  useEffect(() => {
    void loadPvp();
  }, []);

  useEffect(() => {
    if (tab === 'rankings') {
      void loadRankings(rankRegion);
    }
  }, [tab, rankRegion]);

  async function handleChallenge(e: React.FormEvent) {
    e.preventDefault();
    if (!pvpTargetId.trim()) return;
    setBusy(true);
    try {
      const res = await gameApi.createPvpChallenge({
        target_user_id: pvpTargetId.trim(),
        wager_orbs: Math.max(0, Math.floor(Number(pvpWager) || 0)),
        casual: pvpCasual,
      });
      setPvpData(res.pvp);
      onNotify(res.message);
      setPvpTargetId('');
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleSend(e: React.FormEvent) {
    e.preventDefault();
    if (!sendTargetId.trim()) return;
    setBusy(true);
    try {
      const res = await gameApi.sendSocial({
        target_user_id: sendTargetId.trim(),
        kind: sendKind,
        amount: sendKind === 'orbs' ? Math.max(1, Math.floor(Number(sendAmount) || 1)) : undefined,
        item_id: sendKind === 'item' ? sendItemId : undefined,
      });
      onCockpitRefresh(res.cockpit, res.message);
      setSendTargetId('');
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleUpgradeLineage(key: string) {
    setBusy(true);
    try {
      const res = await gameApi.upgradeLineage(key);
      onNotify(`Linhagem melhorada: ${res.display_name} (${res.new_rank}/${res.max_rank}).`);
      await onRefreshCockpitOnly();
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  const rankingRows =
    rankMode === 'pl' ? (rankings?.pl_ranking ?? []) : (rankings?.orbs_ranking ?? []);

  return (
    <ModalFrame
      title="PvP Cruzado, Social, Linhagem & Rankings"
      subtitle={`Geração #${account.generation} · Pontos de Linhagem: ${account.lineage_points} · Orbs: ${orbs.toLocaleString('pt-BR')} ◎`}
      icon={<Swords className="w-5 h-5" />}
      onClose={onClose}
    >
      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          onClick={() => setTab('pvp')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'pvp' ? 'stone-btn-crimson' : ''
          }`}
        >
          <Swords className="w-3.5 h-3.5" />
          Duelos PvP
        </button>
        <button
          type="button"
          onClick={() => setTab('send')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'send' ? 'stone-btn-gold' : ''
          }`}
        >
          <Send className="w-3.5 h-3.5" />
          Enviar Orbs/Itens
        </button>
        <button
          type="button"
          onClick={() => setTab('lineage')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'lineage' ? 'stone-btn-ether' : ''
          }`}
        >
          <Sparkles className="w-3.5 h-3.5" />
          Linhagem & Caídos
        </button>
        <button
          type="button"
          onClick={() => setTab('rankings')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'rankings' ? 'stone-btn-gold' : ''
          }`}
        >
          <Trophy className="w-3.5 h-3.5" />
          Rankings
        </button>
      </div>

      {/* TAB 1: PvP */}
      {tab === 'pvp' && (
        <div className="space-y-4">
          <form onSubmit={handleChallenge} className="stone-inset p-3 grid grid-cols-1 sm:grid-cols-4 gap-2 items-center">
            <input
              type="text"
              required
              value={pvpTargetId}
              onChange={(e) => setPvpTargetId(e.target.value)}
              placeholder="Discord User ID do oponente"
              className="stone-inset px-2.5 py-1.5 text-sm text-white"
            />
            <input
              type="number"
              min={0}
              value={pvpWager}
              onChange={(e) => setPvpWager(e.target.value)}
              placeholder="Aposta em Orbs"
              className="stone-inset px-2.5 py-1.5 text-sm text-white"
            />
            <label className="text-sm text-[#e0d3b8] flex items-center gap-1.5 cursor-pointer">
              <input
                type="checkbox"
                checked={pvpCasual}
                onChange={(e) => setPvpCasual(e.target.checked)}
              />
              Duelo Casual (Sem Permadeath)
            </label>
            <button
              type="submit"
              disabled={busy}
              className="stone-btn stone-btn-crimson py-1.5 text-xs font-pixel"
            >
              Desafiar
            </button>
          </form>

          {pvpData?.active_match && (
            <div className="stone-inset p-3 border-rose-700/80 space-y-2.5">
              <div className="flex items-center justify-between">
                <span className="font-pixel text-xs text-rose-200">
                  Duelo Ativo vs {pvpData.active_match.opponent_name} (Turno{' '}
                  {pvpData.active_match.battle.turn})
                </span>
                <span className="font-pixel text-[10px] px-2 py-0.5 bg-black/50 text-amber-200">
                  {pvpData.active_match.is_my_turn ? 'SEU TURNO' : 'AGUARDANDO OPONENTE'}
                </span>
              </div>

              <div className="grid grid-cols-2 gap-3 text-sm">
                {pvpData.active_match.battle.allies[0] && (
                  <div className="bg-black/35 p-2 border border-slate-800">
                    <div className="font-semibold text-emerald-300">
                      {pvpData.active_match.battle.allies[0].name}
                    </div>
                    <div>
                      RES {pvpData.active_match.battle.allies[0].resistance.value}/
                      {pvpData.active_match.battle.allies[0].resistance.max} · VIT{' '}
                      {pvpData.active_match.battle.allies[0].vitality.value}
                    </div>
                  </div>
                )}
                {pvpData.active_match.battle.enemies[0] && (
                  <div className="bg-black/35 p-2 border border-slate-800">
                    <div className="font-semibold text-rose-300">
                      {pvpData.active_match.battle.enemies[0].name}
                    </div>
                    <div>
                      RES {pvpData.active_match.battle.enemies[0].resistance.value}/
                      {pvpData.active_match.battle.enemies[0].resistance.max} · VIT{' '}
                      {pvpData.active_match.battle.enemies[0].vitality.value}
                    </div>
                  </div>
                )}
              </div>

              {pvpData.active_match.is_my_turn &&
                pvpData.active_match.battle.allies[0] &&
                pvpData.active_match.battle.enemies[0] && (
                  <div className="flex gap-2">
                    <button
                      type="button"
                      disabled={busy}
                      onClick={async () => {
                        setBusy(true);
                        try {
                          const res = await gameApi.pvpTurn(pvpData.active_match!.match_id, {
                            type: 'BasicAttack',
                            actor_id: pvpData.active_match!.battle.allies[0].id,
                            target_id: pvpData.active_match!.battle.enemies[0].id,
                          });
                          setPvpData(res.pvp);
                          if (res.cockpit) onCockpitRefresh(res.cockpit, res.message);
                          else onNotify(res.message);
                        } catch (err) {
                          onError(err);
                        } finally {
                          setBusy(false);
                        }
                      }}
                      className="stone-btn stone-btn-crimson px-3 py-1.5 text-xs font-pixel"
                    >
                      Atacar
                    </button>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={async () => {
                        setBusy(true);
                        try {
                          const res = await gameApi.pvpTurn(pvpData.active_match!.match_id, {
                            type: 'Guard',
                            actor_id: pvpData.active_match!.battle.allies[0].id,
                          });
                          setPvpData(res.pvp);
                          if (res.cockpit) onCockpitRefresh(res.cockpit, res.message);
                          else onNotify(res.message);
                        } catch (err) {
                          onError(err);
                        } finally {
                          setBusy(false);
                        }
                      }}
                      className="stone-btn px-3 py-1.5 text-xs font-pixel"
                    >
                      Defender
                    </button>
                  </div>
                )}
            </div>
          )}

          <div className="space-y-2">
            <h3 className="font-pixel text-xs text-amber-200">
              Desafios Pendentes ({pvpData?.challenges.length ?? 0})
            </h3>
            {!pvpData || pvpData.challenges.length === 0 ? (
              <div className="stone-inset p-3 text-sm text-[#9c8f77]">
                Nenhum desafio PvP aberto no momento.
              </div>
            ) : (
              pvpData.challenges.map((ch) => (
                <div
                  key={ch.id}
                  className="stone-inset p-2.5 flex flex-wrap items-center justify-between gap-2"
                >
                  <div className="text-sm">
                    <strong>{ch.challenger_name}</strong> vs <strong>{ch.target_name}</strong> ·{' '}
                    {ch.casual ? 'Casual' : 'Mortal'} · Aposta: {ch.wager_orbs} ◎ ({ch.status})
                  </div>
                  {ch.is_incoming && ch.status === 'pending' && (
                    <div className="flex gap-1.5">
                      <button
                        type="button"
                        disabled={busy}
                        onClick={async () => {
                          setBusy(true);
                          try {
                            const r = await gameApi.acceptPvpChallenge(ch.id);
                            setPvpData(r.pvp);
                            if (r.cockpit) onCockpitRefresh(r.cockpit, r.message);
                            else onNotify(r.message);
                          } catch (err) {
                            onError(err);
                          } finally {
                            setBusy(false);
                          }
                        }}
                        className="stone-btn stone-btn-emerald px-2.5 py-1 text-[10px] font-pixel"
                      >
                        Aceitar
                      </button>
                      <button
                        type="button"
                        disabled={busy}
                        onClick={async () => {
                          setBusy(true);
                          try {
                            const r = await gameApi.declinePvpChallenge(ch.id);
                            setPvpData(r.pvp);
                            onNotify(r.message);
                          } catch (err) {
                            onError(err);
                          } finally {
                            setBusy(false);
                          }
                        }}
                        className="stone-btn stone-btn-crimson px-2.5 py-1 text-[10px] font-pixel"
                      >
                        Recusar
                      </button>
                    </div>
                  )}
                </div>
              ))
            )}
          </div>
        </div>
      )}

      {/* TAB 2: Social Send */}
      {tab === 'send' && (
        <form onSubmit={handleSend} className="stone-inset p-4 space-y-3 max-w-xl">
          <div className="font-pixel text-xs text-amber-200">
            Enviar Orbs ou Itens para outro Aventureiro
          </div>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
            <input
              type="text"
              required
              value={sendTargetId}
              onChange={(e) => setSendTargetId(e.target.value)}
              placeholder="Discord User ID do destinatário"
              className="stone-inset px-3 py-2 text-sm text-white"
            />
            <select
              value={sendKind}
              onChange={(e) => setSendKind(e.target.value as 'orbs' | 'item')}
              className="stone-inset px-3 py-2 text-sm text-white"
            >
              <option value="orbs">Enviar Orbs (◎)</option>
              <option value="item">Enviar Item do Inventário</option>
            </select>
          </div>
          {sendKind === 'orbs' ? (
            <input
              type="number"
              min={1}
              max={Math.max(1, orbs)}
              value={sendAmount}
              onChange={(e) => setSendAmount(e.target.value)}
              className="stone-inset w-full px-3 py-2 text-sm text-white"
              placeholder="Quantidade de Orbs"
            />
          ) : (
            <select
              value={sendItemId}
              onChange={(e) => setSendItemId(e.target.value)}
              className="stone-inset w-full px-3 py-2 text-sm text-white"
            >
              {inventory.map((i) => (
                <option key={i.item_id} value={i.item_id}>
                  {i.display_name} (tem {i.quantity})
                </option>
              ))}
            </select>
          )}
          <button
            type="submit"
            disabled={busy}
            className="stone-btn stone-btn-gold px-4 py-2 text-xs font-pixel"
          >
            Enviar Transferência
          </button>
        </form>
      )}

      {/* TAB 3: Lineage & Fallen Characters */}
      {tab === 'lineage' && (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <div className="space-y-2">
            <h3 className="font-pixel text-xs text-purple-200">
              Upgrades Permanentes ({account.lineage_points} pts)
            </h3>
            {account.upgrades.map((up) => {
              const maxed = up.next_cost === null;
              const affordable =
                up.next_cost !== null && account.lineage_points >= up.next_cost;
              return (
                <div
                  key={up.key}
                  className="stone-inset p-2.5 flex items-center justify-between gap-2"
                >
                  <div>
                    <div className="font-pixel text-[10px] text-amber-200">
                      {up.emoji} {up.display_name} ({up.current_rank}/{up.max_rank})
                    </div>
                    <div className="text-xs text-[#c7baa0]">{up.description}</div>
                  </div>
                  <button
                    type="button"
                    disabled={busy || maxed || !affordable}
                    onClick={() => void handleUpgradeLineage(up.key)}
                    className="stone-btn stone-btn-ether px-2.5 py-1 text-[10px] font-pixel shrink-0"
                  >
                    {maxed ? 'Máx' : `${up.next_cost} pts`}
                  </button>
                </div>
              );
            })}
          </div>

          <div className="space-y-2">
            <h3 className="font-pixel text-xs text-rose-200 flex items-center gap-1.5">
              <Skull className="w-4 h-4 text-rose-400" />
              Heróis Caídos ({account.fallen_characters.length})
            </h3>
            <div className="space-y-2 max-h-72 overflow-y-auto stone-scroll pr-1">
              {account.fallen_characters.length === 0 ? (
                <div className="stone-inset p-3 text-sm text-[#9c8f77]">
                  Nenhum herói tombou nesta linhagem.
                </div>
              ) : (
                account.fallen_characters.map((f) => (
                  <div key={f.character_id} className="stone-inset p-2.5 text-sm">
                    <div className="flex justify-between font-semibold text-amber-200">
                      <span>
                        {f.name} (Gen #{f.generation})
                      </span>
                      <span className="text-purple-300">+{f.points_awarded} pts</span>
                    </div>
                    <div className="text-xs text-[#c7baa0]">
                      PL {f.power_level} · {f.age} anos · Causa: {f.cause}
                    </div>
                  </div>
                ))
              )}
            </div>
          </div>
        </div>
      )}

      {/* TAB 4: Rankings */}
      {tab === 'rankings' && (
        <div className="space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <select
              value={rankRegion}
              onChange={(e) => setRankRegion(e.target.value)}
              className="stone-inset px-3 py-1.5 text-xs text-white"
            >
              {(rankings?.available_regions ?? [{ key: 'global', label: 'Global' }]).map((r) => (
                <option key={r.key} value={r.key}>
                  {r.label}
                </option>
              ))}
            </select>
            <div className="flex gap-1.5">
              <button
                type="button"
                onClick={() => setRankMode('pl')}
                className={`stone-btn px-3 py-1 text-[10px] font-pixel ${
                  rankMode === 'pl' ? 'stone-btn-ether' : ''
                }`}
              >
                Poder (PL)
              </button>
              <button
                type="button"
                onClick={() => setRankMode('orbs')}
                className={`stone-btn px-3 py-1 text-[10px] font-pixel ${
                  rankMode === 'orbs' ? 'stone-btn-gold' : ''
                }`}
              >
                Orbs (◎)
              </button>
            </div>
          </div>

          <div className="stone-inset overflow-x-auto">
            <table className="w-full text-left text-sm">
              <thead className="bg-black/50 font-pixel text-[10px] text-[#b5a78e]">
                <tr>
                  <th className="px-3 py-2">#</th>
                  <th className="px-3 py-2">Herói</th>
                  <th className="px-3 py-2">Gen</th>
                  <th className="px-3 py-2">Região</th>
                  <th className="px-3 py-2 text-right">PL</th>
                  <th className="px-3 py-2 text-right">Orbs</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-black/40">
                {rankingRows.length === 0 ? (
                  <tr>
                    <td colSpan={6} className="px-3 py-4 text-center text-[#9c8f77]">
                      Nenhum personagem vivo nesta seleção.
                    </td>
                  </tr>
                ) : (
                  rankingRows.map((r) => (
                    <tr key={`${r.rank}-${r.name}`}>
                      <td className="px-3 py-2 text-amber-300 font-semibold">#{r.rank}</td>
                      <td className="px-3 py-2 text-white">{r.name}</td>
                      <td className="px-3 py-2 text-[#c7baa0]">Gen #{r.generation}</td>
                      <td className="px-3 py-2 text-[#c7baa0]">{r.region}</td>
                      <td className="px-3 py-2 text-right text-sky-300">
                        {r.pl.toLocaleString('pt-BR')}
                      </td>
                      <td className="px-3 py-2 text-right text-amber-300">
                        {r.orbs.toLocaleString('pt-BR')} ◎
                      </td>
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>
        </div>
      )}
    </ModalFrame>
  );
}
