import { useEffect, useRef } from 'react';
import {
  Building2,
  Coins,
  Drumstick,
  Hammer,
  RefreshCw,
  Swords,
  Users,
  Zap,
} from 'lucide-react';
import type { NarrativeKind, NarrativeLogEntryDto } from '../api/types';
import type { SyncTransportStatus } from '../hooks/useCockpitSync';

interface NarrativeLogPanelProps {
  entries: NarrativeLogEntryDto[];
  orbs: number;
  provisions: number;
  actionPoints: number;
  maxActionPoints: number;
  syncStatus: SyncTransportStatus;
  onSyncNow: () => void;
  onOpenWorldMap: () => void;
  onOpenParty: () => void;
  onOpenCityTraining: () => void;
  onOpenIdleEquipment: () => void;
  onOpenSocialPvp: () => void;
}

const LOG_COLOR: Record<NarrativeKind, string> = {
  damage: 'text-rose-400',
  hit: 'text-slate-100',
  heal: 'text-emerald-400',
  craft: 'text-emerald-300',
  xp: 'text-purple-300',
  loot: 'text-amber-300',
  quest: 'text-amber-300',
  combo: 'text-cyan-300 font-semibold',
  status: 'text-orange-300',
  dialogue: 'text-[#fef3c7] italic',
  idle: 'text-emerald-300',
  death: 'text-rose-500 font-semibold',
  system: 'text-slate-400',
};

const LOG_TAG: Record<NarrativeKind, string> = {
  damage: 'DANO',
  hit: 'GOLPE',
  heal: 'CURA',
  craft: 'FORJA',
  xp: 'XP',
  loot: 'SAQUE',
  quest: 'QUEST',
  combo: 'COMBO',
  status: 'STATUS',
  dialogue: 'VOZ',
  idle: 'IDLE',
  death: 'MORTE',
  system: 'SIST',
};

export function NarrativeLogPanel({
  entries,
  orbs,
  provisions,
  actionPoints,
  maxActionPoints,
  syncStatus,
  onSyncNow,
  onOpenWorldMap,
  onOpenParty,
  onOpenCityTraining,
  onOpenIdleEquipment,
  onOpenSocialPvp,
}: NarrativeLogPanelProps) {
  const scrollRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (scrollRef.current) {
      scrollRef.current.scrollTop = scrollRef.current.scrollHeight;
    }
  }, [entries.length]);

  const syncBadge =
    syncStatus === 'sse'
      ? { dot: 'bg-emerald-400', text: 'Web ↔ Bot (Live)' }
      : syncStatus === 'polling'
        ? { dot: 'bg-amber-400', text: 'Web ↔ Bot (Poll)' }
        : syncStatus === 'conflict'
          ? { dot: 'bg-orange-400 animate-ping', text: 'Re-sincronizando CAS' }
          : syncStatus === 'syncing'
            ? { dot: 'bg-sky-400 animate-pulse', text: 'Sincronizando...' }
            : { dot: 'bg-rose-500', text: 'Offline' };

  return (
    <section className="stone-frame p-2.5 flex flex-col gap-2">
      {/* Scrollable Narrative Log */}
      <div
        ref={scrollRef}
        className="stone-inset p-2.5 h-44 sm:h-48 overflow-y-auto stone-scroll space-y-1 text-[17px] leading-snug"
      >
        {entries.length === 0 ? (
          <p className="text-slate-400">
            Sua jornada começa agora. Use o direcional ou WASD/QE para explorar o corredor.
          </p>
        ) : (
          entries.map((entry) => (
            <div
              key={entry.id}
              className={`flex items-baseline gap-2 ${LOG_COLOR[entry.kind] ?? 'text-slate-300'}`}
            >
              <span className="font-pixel text-[9px] px-1 py-0.5 bg-black/45 border border-white/10 shrink-0 text-[#b7aa92]">
                {LOG_TAG[entry.kind] ?? 'LOG'}
              </span>
              <span className="break-words">{entry.text}</span>
            </div>
          ))
        )}
      </div>

      {/* Footer Resources + Sync Indicator + Quick Drawers */}
      <div className="flex flex-wrap items-center justify-between gap-2 pt-0.5">
        <div className="flex flex-wrap items-center gap-2 text-sm">
          <span
            className="stone-inset px-2 py-0.5 inline-flex items-center gap-1.5 text-amber-300 font-semibold"
            title="Orbs disponíveis"
          >
            <Coins className="w-3.5 h-3.5 text-amber-400" />
            {orbs.toLocaleString('pt-BR')} ◎
          </span>
          <span
            className="stone-inset px-2 py-0.5 inline-flex items-center gap-1.5 text-orange-200 font-semibold"
            title="Provisões para acampar (Fogueira)"
          >
            <Drumstick className="w-3.5 h-3.5 text-orange-400" />
            {provisions} Prov.
          </span>
          <span
            className="stone-inset px-2 py-0.5 inline-flex items-center gap-1.5 text-sky-200 font-semibold"
            title="Pontos de Ação (PA)"
          >
            <Zap className="w-3.5 h-3.5 text-sky-400" />
            PA {actionPoints}/{maxActionPoints}
          </span>
          <button
            type="button"
            onClick={onSyncNow}
            title="Sincronizar agora com o MongoDB / Bot Discord"
            className="stone-btn px-2 py-0.5 text-[11px] inline-flex items-center gap-1.5"
          >
            <span className={`w-2 h-2 rounded-full ${syncBadge.dot}`} />
            <span>{syncBadge.text}</span>
            <RefreshCw className="w-3 h-3 opacity-75" />
          </button>
        </div>

        <div className="flex flex-wrap items-center gap-1">
          <button
            type="button"
            onClick={onOpenParty}
            className="stone-btn px-2 py-1 text-[10px] font-pixel inline-flex items-center gap-1"
          >
            <Users className="w-3 h-3 text-amber-300" />
            Grupo
          </button>
          <button
            type="button"
            onClick={onOpenCityTraining}
            className="stone-btn px-2 py-1 text-[10px] font-pixel inline-flex items-center gap-1"
          >
            <Building2 className="w-3 h-3 text-emerald-300" />
            Cidade/Treino
          </button>
          <button
            type="button"
            onClick={onOpenIdleEquipment}
            className="stone-btn px-2 py-1 text-[10px] font-pixel inline-flex items-center gap-1"
          >
            <Hammer className="w-3 h-3 text-sky-300" />
            Idle/Forja
          </button>
          <button
            type="button"
            onClick={onOpenWorldMap}
            className="stone-btn px-2 py-1 text-[10px] font-pixel"
          >
            Mapa
          </button>
          <button
            type="button"
            onClick={onOpenSocialPvp}
            className="stone-btn px-2 py-1 text-[10px] font-pixel inline-flex items-center gap-1"
          >
            <Swords className="w-3 h-3 text-rose-300" />
            PvP/Linhagem
          </button>
        </div>
      </div>
    </section>
  );
}
