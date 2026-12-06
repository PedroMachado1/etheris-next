import { useEffect, useRef, useState } from 'react';
import { ArrowLeftRight, Plus, Users } from 'lucide-react';
import type {
  BattleFighterDto,
  PartyMemberDto,
  PartyRow,
  PartyStateDto,
} from '../api/types';
import { resolvePortraitUrl } from '../utils/assets';
import { PixelIcon } from './PixelIcon';

interface PartyGridPanelProps {
  party: PartyStateDto | null;
  battleAllies: BattleFighterDto[] | null;
  characterVersion: number;
  inBattle: boolean;
  selectedActorId: string | null;
  busy: boolean;
  onSelectActor: (actorId: string) => void;
  onQuickAttack: (actorId: string) => Promise<void>;
  onQuickSkill: (actorId: string, skillId: string) => Promise<void>;
  onSwapRow: (memberId: string, nextRow: PartyRow) => Promise<void>;
  onOpenPartyModal: () => void;
}

function CompactStatBar({
  value,
  max,
  color,
  label,
}: {
  value: number;
  max: number;
  color: string;
  label: string;
}) {
  const safeMax = Math.max(1, max);
  const pct = Math.max(0, Math.min(100, Math.round((value / safeMax) * 100)));
  return (
    <div className="space-y-0.5" title={`${label}: ${value}/${max}`}>
      <div className="flex justify-between text-[10px] leading-none text-[#d7cab0]">
        <span>{label}</span>
        <span className="tabular-nums">
          {value}/{max}
        </span>
      </div>
      <div className="h-1.5 bg-[#090b10] border border-black overflow-hidden">
        <div className={`h-full transition-all duration-200 ${color}`} style={{ width: `${pct}%` }} />
      </div>
    </div>
  );
}

export function PartyGridPanel({
  party,
  battleAllies,
  characterVersion,
  inBattle,
  selectedActorId,
  busy,
  onSelectActor,
  onQuickAttack,
  onQuickSkill,
  onSwapRow,
  onOpenPartyModal,
}: PartyGridPanelProps) {
  const prevHpRef = useRef<Record<string, number>>({});
  const [damageSplashes, setDamageSplashes] = useState<Record<string, number>>({});
  const [failedPortraits, setFailedPortraits] = useState<Record<string, boolean>>({});

  const members = party?.members ?? [];

  useEffect(() => {
    const nextHp: Record<string, number> = {};
    const newSplashes: Record<string, number> = {};

    for (const m of members) {
      const battleSnap = battleAllies?.find((a) => a.id === m.id);
      const totalHp = battleSnap
        ? battleSnap.resistance.value + battleSnap.vitality.value
        : m.resistance.value + m.vitality.value;
      const prev = prevHpRef.current[m.id];
      if (prev !== undefined && totalHp < prev) {
        newSplashes[m.id] = prev - totalHp;
      } else if (m.last_damage_taken && m.last_damage_taken > 0) {
        newSplashes[m.id] = m.last_damage_taken;
      }
      nextHp[m.id] = totalHp;
    }

    prevHpRef.current = nextHp;
    if (Object.keys(newSplashes).length > 0) {
      setDamageSplashes(newSplashes);
      const timer = window.setTimeout(() => setDamageSplashes({}), 1500);
      return () => window.clearTimeout(timer);
    }
  }, [members, battleAllies]);

  const slots = [0, 1, 2, 3];

  return (
    <section className="stone-frame p-2.5 flex flex-col gap-2">
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-1.5">
          <Users className="w-4 h-4 text-amber-300" />
          <h2 className="font-pixel text-[11px] uppercase tracking-wider text-amber-200">
            Grupo ({members.length}/4)
          </h2>
        </div>
        <button
          type="button"
          onClick={onOpenPartyModal}
          className="stone-btn px-2 py-0.5 text-[10px] font-pixel text-amber-200"
        >
          Gerenciar
        </button>
      </div>

      {/* 2x2 Grid: Slots 0-1 Frontline (Vanguarda), Slots 2-3 Backline (Retaguarda) */}
      <div className="grid grid-cols-2 gap-2">
        {slots.map((slotIndex) => {
          const member: PartyMemberDto | undefined =
            members.find((m) => m.slot === slotIndex) ?? members[slotIndex];
          const defaultZoneLabel = slotIndex < 2 ? 'Vanguarda' : 'Retaguarda';

          if (!member) {
            return (
              <button
                key={`empty-slot-${slotIndex}`}
                type="button"
                onClick={onOpenPartyModal}
                className="stone-inset p-2 min-h-[168px] flex flex-col items-center justify-center gap-1.5 border-dashed border-[#495266] hover:border-amber-500/70 transition cursor-pointer group"
              >
                <div className="w-10 h-10 rounded-none slot-cell flex items-center justify-center text-amber-300/70 group-hover:text-amber-200">
                  <Plus className="w-5 h-5" />
                </div>
                <span className="font-pixel text-[9px] text-[#9b8f77] group-hover:text-amber-200">
                  Recrutar ({defaultZoneLabel})
                </span>
              </button>
            );
          }

          const battleSnap = battleAllies?.find((a) => a.id === member.id);
          const resistance = battleSnap?.resistance ?? member.resistance;
          const vitality = battleSnap?.vitality ?? member.vitality;
          const ether = battleSnap?.ether ?? member.ether;
          const row = battleSnap?.row ?? member.row;
          const status = battleSnap?.status ?? member.status;
          const splash = damageSplashes[member.id];
          const isSelected = selectedActorId === member.id;
          const isDown = status !== 'Ready' || vitality.value <= 0;
          const portraitSrc = resolvePortraitUrl(
            member.origin,
            member.portrait_key,
            member.portrait_url,
            characterVersion,
          );

          const primarySkill = member.skills[0] ?? null;

          return (
            <div
              key={member.id}
              onClick={() => onSelectActor(member.id)}
              className={`stone-inset p-2 flex flex-col justify-between gap-1.5 relative cursor-pointer ${
                isSelected ? 'ring-1 ring-amber-400/80' : ''
              } ${isDown ? 'opacity-65 grayscale-[40%]' : ''}`}
            >
              {/* Header: Name + Row Badge + Swap */}
              <div className="flex items-center justify-between gap-1">
                <span className="font-pixel text-[10px] text-amber-200 truncate">
                  {member.name}
                </span>
                <button
                  type="button"
                  disabled={busy}
                  onClick={(e) => {
                    e.stopPropagation();
                    void onSwapRow(
                      member.id,
                      row === 'Frontline' ? 'Backline' : 'Frontline',
                    );
                  }}
                  title={`Mover para ${row === 'Frontline' ? 'Retaguarda' : 'Linha de Frente'}`}
                  className={`px-1 py-0.5 text-[9px] font-pixel border flex items-center gap-0.5 shrink-0 cursor-pointer ${
                    row === 'Frontline'
                      ? 'bg-rose-950/90 border-rose-700 text-rose-200'
                      : 'bg-sky-950/90 border-sky-700 text-sky-200'
                  }`}
                >
                  <ArrowLeftRight className="w-2.5 h-2.5" />
                  {row === 'Frontline' ? 'FR' : 'RT'}
                </button>
              </div>

              {/* Portrait + Damage Starburst */}
              <div className="relative flex items-center gap-2">
                <div className="slot-cell w-12 h-12 shrink-0 overflow-hidden flex items-center justify-center relative">
                  {!failedPortraits[member.id] ? (
                    <img
                      src={portraitSrc}
                      alt={member.name}
                      onError={() =>
                        setFailedPortraits((prev) => ({ ...prev, [member.id]: true }))
                      }
                      className="w-full h-full object-cover pixelated"
                    />
                  ) : (
                    <PixelIcon
                      kind={
                        member.style === 'Ether'
                          ? 'skill_ether'
                          : member.style === 'Ranged'
                            ? 'bow'
                            : 'helmet'
                      }
                      size={28}
                    />
                  )}
                  {member.origin === 'lineage_echo' && (
                    <span className="absolute bottom-0 inset-x-0 bg-purple-950/90 text-[8px] font-pixel text-center text-purple-200">
                      ECO
                    </span>
                  )}
                </div>

                {/* Animated -X Red Starburst */}
                {splash !== undefined && splash > 0 && (
                  <div className="damage-starburst absolute -top-2 left-8 z-20 w-9 h-9 flex items-center justify-center font-pixel text-[10px]">
                    -{splash}
                  </div>
                )}

                <div className="flex-1 min-w-0 space-y-1">
                  <CompactStatBar
                    label="RES"
                    value={resistance.value}
                    max={resistance.max}
                    color="bg-emerald-500"
                  />
                  <CompactStatBar
                    label="VIT"
                    value={vitality.value}
                    max={vitality.max}
                    color="bg-rose-500"
                  />
                  <CompactStatBar
                    label="ETR"
                    value={ether.value}
                    max={ether.max}
                    color="bg-sky-500"
                  />
                </div>
              </div>

              {/* 2 Clickable Pixel Weapon/Skill Quick-Buttons */}
              <div className="grid grid-cols-2 gap-1 pt-0.5">
                <button
                  type="button"
                  disabled={busy || isDown || !inBattle}
                  onClick={(e) => {
                    e.stopPropagation();
                    void onQuickAttack(member.id);
                  }}
                  title={inBattle ? `Ataque básico (${member.style})` : 'Disponível em combate'}
                  className="slot-cell py-1 px-1.5 flex items-center justify-center gap-1 text-[10px] font-pixel text-amber-100 disabled:opacity-45 cursor-pointer"
                >
                  <PixelIcon
                    itemId={member.equipped_weapon_id ?? member.style.toLowerCase()}
                    size={16}
                  />
                  <span>ATK</span>
                </button>

                <button
                  type="button"
                  disabled={busy || isDown || (!primarySkill && inBattle)}
                  onClick={(e) => {
                    e.stopPropagation();
                    if (inBattle && primarySkill) {
                      void onQuickSkill(member.id, primarySkill);
                    } else {
                      onOpenPartyModal();
                    }
                  }}
                  title={
                    primarySkill
                      ? `Habilidade rápida: ${member.skill_labels?.[0] ?? primarySkill}`
                      : 'Gerenciar habilidades'
                  }
                  className="slot-cell py-1 px-1.5 flex items-center justify-center gap-1 text-[10px] font-pixel text-sky-100 disabled:opacity-45 cursor-pointer"
                >
                  <PixelIcon itemId={primarySkill ?? 'ether'} size={16} />
                  <span className="truncate">SKL</span>
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </section>
  );
}
