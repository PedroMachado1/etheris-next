import { useEffect, useState } from 'react';
import { ArrowLeftRight, Heart, Sparkles, Trash2, UserPlus, Users } from 'lucide-react';
import { gameApi } from '../api/client';
import type { CockpitResponse, PartyOverviewResponse, PartyRow } from '../api/types';
import { ModalFrame } from '../components/ModalFrame';
import { resolvePortraitUrl } from '../utils/assets';

interface PartyModalProps {
  characterVersion: number;
  inBattle: boolean;
  onClose: () => void;
  onCockpitRefresh: (cockpit: CockpitResponse, message?: string) => void;
  onError: (err: unknown) => void;
}

export function PartyModal({
  characterVersion,
  inBattle,
  onClose,
  onCockpitRefresh,
  onError,
}: PartyModalProps) {
  const [data, setData] = useState<PartyOverviewResponse | null>(null);
  const [tab, setTab] = useState<'formation' | 'companions' | 'echoes'>('formation');
  const [busy, setBusy] = useState(false);

  async function load() {
    try {
      const res = await gameApi.getParty();
      setData(res);
    } catch (err) {
      onError(err);
    }
  }

  useEffect(() => {
    void load();
  }, []);

  async function runAction(
    fn: () => Promise<{ message: string; party: PartyOverviewResponse; cockpit: CockpitResponse }>,
  ) {
    setBusy(true);
    try {
      const res = await fn();
      setData(res.party);
      onCockpitRefresh(res.cockpit, res.message);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  return (
    <ModalFrame
      title="Grupo Tático (4 Slots), Companheiros & Ecos de Linhagem"
      subtitle={
        data
          ? `Membros ativos: ${data.party.members.length}/4 · Orbs: ${data.orbs.toLocaleString('pt-BR')} ◎`
          : 'Carregando grupo...'
      }
      icon={<Users className="w-5 h-5" />}
      onClose={onClose}
    >
      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          onClick={() => setTab('formation')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel ${
            tab === 'formation' ? 'stone-btn-gold' : ''
          }`}
        >
          Formação ({data?.party.members.length ?? 0}/4)
        </button>
        <button
          type="button"
          onClick={() => setTab('companions')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel ${
            tab === 'companions' ? 'stone-btn-gold' : ''
          }`}
        >
          Companheiros ({data?.companions.length ?? 8})
        </button>
        <button
          type="button"
          onClick={() => setTab('echoes')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel ${
            tab === 'echoes' ? 'stone-btn-ether' : ''
          }`}
        >
          Ecos de Linhagem ({data?.fallen_echoes.length ?? 0})
        </button>
      </div>

      {!data ? (
        <div className="text-sm text-slate-400">Carregando formação...</div>
      ) : tab === 'formation' ? (
        <div className="space-y-4">
          <div className="stone-inset p-3 flex flex-wrap items-center justify-between gap-3">
            <div className="text-sm text-[#d4c7ae]">
              <strong>Linha de Frente:</strong> +15% dano Melee, +15% mitigação física, maior agro.
              <br />
              <strong>Retaguarda:</strong> +15% dano Distância/Éter e +25% proteção enquanto houver
              Linha de Frente viva.
            </div>
            <button
              type="button"
              disabled={busy || inBattle}
              onClick={() => void runAction(() => gameApi.healParty())}
              className="stone-btn stone-btn-emerald px-3 py-1.5 text-xs font-pixel flex items-center gap-1.5"
            >
              <Heart className="w-3.5 h-3.5" />
              Curar / Reanimar Grupo
            </button>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            {data.party.members.map((m) => {
              const nextRow: PartyRow = m.row === 'Frontline' ? 'Backline' : 'Frontline';
              return (
                <div key={m.id} className="stone-inset p-3 flex gap-3 items-start">
                  <div className="slot-cell w-16 h-16 shrink-0 overflow-hidden">
                    <img
                      src={resolvePortraitUrl(
                        m.origin,
                        m.portrait_key,
                        m.portrait_url,
                        characterVersion,
                      )}
                      alt={m.name}
                      className="w-full h-full object-cover pixelated"
                    />
                  </div>
                  <div className="flex-1 min-w-0 space-y-1.5">
                    <div className="flex items-center justify-between gap-2">
                      <div>
                        <div className="font-pixel text-xs text-amber-200">{m.name}</div>
                        <div className="text-xs text-[#b5a78e]">
                          Slot #{m.slot + 1} · {m.style} · {m.row === 'Frontline' ? 'Vanguarda' : 'Retaguarda'} ·{' '}
                          <span
                            className={
                              m.status === 'Ready' ? 'text-emerald-300' : 'text-rose-300'
                            }
                          >
                            {m.status}
                          </span>
                        </div>
                      </div>
                    </div>

                    <div className="text-xs text-[#d6c9b0]">
                      RES {m.resistance.value}/{m.resistance.max} · VIT {m.vitality.value}/
                      {m.vitality.max} · Éter {m.ether.value}/{m.ether.max}
                    </div>

                    <div className="flex flex-wrap gap-1.5 pt-1">
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() =>
                          void runAction(() =>
                            gameApi.swapPartySlot({ member_id: m.id, row: nextRow }),
                          )
                        }
                        className="stone-btn px-2 py-1 text-[10px] font-pixel flex items-center gap-1"
                      >
                        <ArrowLeftRight className="w-3 h-3" />
                        Mover p/ {nextRow === 'Frontline' ? 'Frente' : 'Retaguarda'}
                      </button>

                      {m.origin !== 'hero' && (
                        <button
                          type="button"
                          disabled={busy || inBattle}
                          onClick={() =>
                            void runAction(() => gameApi.dismissPartyMember(m.id))
                          }
                          className="stone-btn stone-btn-crimson px-2 py-1 text-[10px] font-pixel flex items-center gap-1"
                        >
                          <Trash2 className="w-3 h-3" />
                          Dispensar
                        </button>
                      )}
                    </div>
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      ) : tab === 'companions' ? (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          {data.companions.map((c) => (
            <div key={c.id} className="stone-inset p-3 flex gap-3">
              <div className="slot-cell w-16 h-16 shrink-0 overflow-hidden">
                <img
                  src={resolvePortraitUrl('companion', c.id, c.portrait_url)}
                  alt={c.name}
                  className="w-full h-full object-cover pixelated"
                />
              </div>
              <div className="flex-1 min-w-0 flex flex-col justify-between gap-2">
                <div>
                  <div className="flex items-center justify-between gap-2">
                    <span className="font-pixel text-xs text-amber-200">
                      {c.name} — {c.title}
                    </span>
                  </div>
                  <div className="text-xs text-sky-300">
                    {c.style} · {c.preferred_row === 'Frontline' ? 'Vanguarda' : 'Retaguarda'} ·
                    Natal: {c.starting_region_name}
                  </div>
                  <p className="text-sm text-[#c7baa0] mt-1 leading-snug">{c.lore}</p>
                  <div className="text-xs text-[#9e9078] mt-1">
                    ATK {c.base_attack} · DEF {c.base_defense} · RES {c.base_resistance} · VIT{' '}
                    {c.base_vitality}
                  </div>
                  {!c.unlocked && (
                    <div className="text-xs text-rose-300 mt-1">{c.unlock_reason}</div>
                  )}
                </div>

                <button
                  type="button"
                  disabled={
                    busy ||
                    inBattle ||
                    c.in_party ||
                    !c.unlocked ||
                    data.party.members.length >= data.party.max_size ||
                    (!c.recruited && data.orbs < c.recruit_cost_orbs)
                  }
                  onClick={() => void runAction(() => gameApi.recruitCompanion(c.id))}
                  className="stone-btn stone-btn-gold py-1.5 px-3 text-[10px] font-pixel flex items-center justify-center gap-1"
                >
                  <UserPlus className="w-3.5 h-3.5" />
                  {c.in_party
                    ? 'Já está no grupo'
                    : c.recruited
                      ? 'Convocar ao Grupo (Grátis)'
                      : `Recrutar (${c.recruit_cost_orbs} ◎)`}
                </button>
              </div>
            </div>
          ))}
        </div>
      ) : (
        <div className="space-y-3">
          {data.fallen_echoes.length === 0 ? (
            <div className="stone-inset p-4 text-sm text-[#a89b82]">
              Nenhum herói tombou na sua linhagem ainda. Quando um herói cai em permadeath, seu Eco
              de Linhagem pode ser invocado aqui para lutar ao lado das gerações futuras!
            </div>
          ) : (
            <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
              {data.fallen_echoes.map((echo) => (
                <div
                  key={echo.character_id}
                  className="stone-inset p-3 flex flex-col justify-between gap-2"
                >
                  <div>
                    <div className="font-pixel text-xs text-purple-200">
                      Eco de {echo.name} (Gen #{echo.generation})
                    </div>
                    <div className="text-sm text-[#c7baa0]">
                      PL {echo.power_level.toLocaleString('pt-BR')} · Estilo: {echo.style}
                    </div>
                    {echo.appearance_summary && (
                      <div className="text-xs text-[#9a8e78]">{echo.appearance_summary}</div>
                    )}
                    <div className="text-xs text-sky-300 mt-1">
                      Skills: {echo.skills.join(', ') || 'Técnicas básicas'}
                    </div>
                  </div>
                  <button
                    type="button"
                    disabled={
                      busy ||
                      inBattle ||
                      echo.in_party ||
                      data.party.members.length >= data.party.max_size ||
                      (!echo.summoned_before && data.orbs < echo.summon_cost_orbs)
                    }
                    onClick={() => void runAction(() => gameApi.summonEcho(echo.character_id))}
                    className="stone-btn stone-btn-ether py-1.5 px-3 text-[10px] font-pixel flex items-center justify-center gap-1"
                  >
                    <Sparkles className="w-3.5 h-3.5" />
                    {echo.in_party
                      ? 'Eco ativo no grupo'
                      : echo.summoned_before
                        ? 'Invocar Eco (Grátis)'
                        : `Despertar Eco (${echo.summon_cost_orbs} ◎)`}
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </ModalFrame>
  );
}
