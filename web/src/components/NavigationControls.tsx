import { useEffect, useState } from 'react';
import {
  ArrowDown,
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  RotateCcw,
  RotateCw,
} from 'lucide-react';
import type { GridMoveCommand } from '../api/types';
import { PixelIcon } from './PixelIcon';

interface NavigationControlsProps {
  disabled: boolean;
  inBattle: boolean;
  hasActiveModal: boolean;
  canClaimDaily: boolean;
  onMove: (command: GridMoveCommand) => Promise<void>;
  onWait: () => Promise<void>;
  onRest: () => Promise<void>;
  onMeditate: () => Promise<void>;
  onCamp: () => Promise<void>;
  onOpenJournal: () => void;
  onOpenWorldMap: () => void;
  onOpenCityTraining: () => void;
  onOpenIdleEquipment: () => void;
  onOpenSocialPvp: () => void;
}

export function NavigationControls({
  disabled,
  inBattle,
  hasActiveModal,
  canClaimDaily,
  onMove,
  onWait,
  onRest,
  onMeditate,
  onCamp,
  onOpenJournal,
  onOpenWorldMap,
  onOpenCityTraining,
  onOpenIdleEquipment,
  onOpenSocialPvp,
}: NavigationControlsProps) {
  const [drawerOpen, setDrawerOpen] = useState<'wait' | 'menu' | null>(null);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (disabled || inBattle || hasActiveModal) return;
      const target = e.target as HTMLElement | null;
      if (
        target &&
        (target.tagName === 'INPUT' ||
          target.tagName === 'TEXTAREA' ||
          target.tagName === 'SELECT' ||
          target.isContentEditable)
      ) {
        return;
      }

      let cmd: GridMoveCommand | null = null;
      switch (e.key) {
        case 'w':
        case 'W':
        case 'ArrowUp':
          cmd = 'Forward';
          break;
        case 's':
        case 'S':
        case 'ArrowDown':
          cmd = 'Backward';
          break;
        case 'a':
        case 'A':
          cmd = 'StrafeLeft';
          break;
        case 'd':
        case 'D':
          cmd = 'StrafeRight';
          break;
        case 'q':
        case 'Q':
        case 'ArrowLeft':
          cmd = 'TurnLeft';
          break;
        case 'e':
        case 'E':
        case 'ArrowRight':
          cmd = 'TurnRight';
          break;
      }
      if (cmd) {
        e.preventDefault();
        void onMove(cmd);
      }
    };

    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [disabled, inBattle, hasActiveModal, onMove]);

  const moveDisabled = disabled || inBattle;

  return (
    <section className="stone-frame p-2.5 flex flex-col gap-2.5 relative">
      {/* 6-Button Stone D-Pad */}
      <div className="stone-inset p-2 space-y-1.5">
        <div className="flex items-center justify-between text-[10px] font-pixel text-[#a89b82]">
          <span>NAVEGAÇÃO</span>
          <span>WASD / QE / SETAS</span>
        </div>

        <div className="grid grid-cols-3 gap-1.5">
          <button
            type="button"
            disabled={moveDisabled}
            onClick={() => void onMove('TurnLeft')}
            title="Girar à Esquerda (Q / ←)"
            className="stone-btn py-2.5 flex flex-col items-center justify-center gap-0.5"
          >
            <RotateCcw className="w-5 h-5 text-amber-200" />
            <span className="font-pixel text-[9px] text-[#b8aa90]">Q</span>
          </button>

          <button
            type="button"
            disabled={moveDisabled}
            onClick={() => void onMove('Forward')}
            title="Avançar (W / ↑)"
            className="stone-btn stone-btn-gold py-2.5 flex flex-col items-center justify-center gap-0.5"
          >
            <ArrowUp className="w-5 h-5" />
            <span className="font-pixel text-[9px]">W</span>
          </button>

          <button
            type="button"
            disabled={moveDisabled}
            onClick={() => void onMove('TurnRight')}
            title="Girar à Direita (E / →)"
            className="stone-btn py-2.5 flex flex-col items-center justify-center gap-0.5"
          >
            <RotateCw className="w-5 h-5 text-amber-200" />
            <span className="font-pixel text-[9px] text-[#b8aa90]">E</span>
          </button>

          <button
            type="button"
            disabled={moveDisabled}
            onClick={() => void onMove('StrafeLeft')}
            title="Deslizar à Esquerda (A)"
            className="stone-btn py-2.5 flex flex-col items-center justify-center gap-0.5"
          >
            <ArrowLeft className="w-5 h-5 text-amber-200" />
            <span className="font-pixel text-[9px] text-[#b8aa90]">A</span>
          </button>

          <button
            type="button"
            disabled={moveDisabled}
            onClick={() => void onMove('Backward')}
            title="Recuar (S / ↓)"
            className="stone-btn py-2.5 flex flex-col items-center justify-center gap-0.5"
          >
            <ArrowDown className="w-5 h-5 text-amber-200" />
            <span className="font-pixel text-[9px] text-[#b8aa90]">S</span>
          </button>

          <button
            type="button"
            disabled={moveDisabled}
            onClick={() => void onMove('StrafeRight')}
            title="Deslizar à Direita (D)"
            className="stone-btn py-2.5 flex flex-col items-center justify-center gap-0.5"
          >
            <ArrowRight className="w-5 h-5 text-amber-200" />
            <span className="font-pixel text-[9px] text-[#b8aa90]">D</span>
          </button>
        </div>
      </div>

      {/* Expandable Wait/Meditate/Rest Drawer */}
      {drawerOpen === 'wait' && (
        <div className="stone-inset p-2 grid grid-cols-3 gap-1.5">
          <button
            type="button"
            disabled={disabled || inBattle}
            onClick={() => {
              setDrawerOpen(null);
              void onWait();
            }}
            className="stone-btn py-1.5 px-1 text-[10px] font-pixel text-sky-200"
          >
            Esperar
          </button>
          <button
            type="button"
            disabled={disabled || inBattle}
            onClick={() => {
              setDrawerOpen(null);
              void onMeditate();
            }}
            className="stone-btn stone-btn-ether py-1.5 px-1 text-[10px] font-pixel"
          >
            Meditar
          </button>
          <button
            type="button"
            disabled={disabled || inBattle}
            onClick={() => {
              setDrawerOpen(null);
              void onRest();
            }}
            className="stone-btn stone-btn-emerald py-1.5 px-1 text-[10px] font-pixel"
          >
            Descansar
          </button>
        </div>
      )}

      {/* Expandable Menu Drawer */}
      {drawerOpen === 'menu' && (
        <div className="stone-inset p-2 grid grid-cols-2 gap-1.5">
          <button
            type="button"
            onClick={() => {
              setDrawerOpen(null);
              onOpenWorldMap();
            }}
            className="stone-btn py-1.5 px-2 text-[10px] font-pixel text-amber-200"
          >
            Mapa & Dungeons
          </button>
          <button
            type="button"
            onClick={() => {
              setDrawerOpen(null);
              onOpenCityTraining();
            }}
            className="stone-btn py-1.5 px-2 text-[10px] font-pixel text-emerald-200"
          >
            Cidade & Treino
          </button>
          <button
            type="button"
            onClick={() => {
              setDrawerOpen(null);
              onOpenIdleEquipment();
            }}
            className="stone-btn py-1.5 px-2 text-[10px] font-pixel text-sky-200"
          >
            Idle, Forja & Slayer
          </button>
          <button
            type="button"
            onClick={() => {
              setDrawerOpen(null);
              onOpenSocialPvp();
            }}
            className="stone-btn py-1.5 px-2 text-[10px] font-pixel text-rose-200"
          >
            PvP, Social & Linhagem
          </button>
        </div>
      )}

      {/* 4 Iconic Bottom Utility Buttons */}
      <div className="grid grid-cols-4 gap-1.5">
        <button
          type="button"
          onClick={() => setDrawerOpen((d) => (d === 'wait' ? null : 'wait'))}
          title="Esperar / Meditar / Descansar"
          className={`stone-btn py-2 flex flex-col items-center justify-center gap-1 ${
            drawerOpen === 'wait' ? 'stone-btn-gold' : ''
          }`}
        >
          <PixelIcon kind="hourglass" size={20} />
          <span className="font-pixel text-[9px]">Descanso</span>
        </button>

        <button
          type="button"
          disabled={disabled || inBattle}
          onClick={() => {
            setDrawerOpen(null);
            void onCamp();
          }}
          title="Acampar / Fogueira (Cura grupo & reanima companheiros)"
          className="stone-btn py-2 flex flex-col items-center justify-center gap-1"
        >
          <PixelIcon kind="campfire" size={20} />
          <span className="font-pixel text-[9px]">Acampar</span>
        </button>

        <button
          type="button"
          onClick={() => {
            setDrawerOpen(null);
            onOpenJournal();
          }}
          title="Diário: Quests, Facções, Finais & Bestiário"
          className="stone-btn py-2 flex flex-col items-center justify-center gap-1"
        >
          <PixelIcon kind="scroll" size={20} />
          <span className="font-pixel text-[9px]">Diário</span>
        </button>

        <button
          type="button"
          onClick={() => setDrawerOpen((d) => (d === 'menu' ? null : 'menu'))}
          title="Menu: Mapa, Cidade, Forja, Idle, PvP, Linhagem"
          className={`stone-btn py-2 flex flex-col items-center justify-center gap-1 relative ${
            drawerOpen === 'menu' ? 'stone-btn-gold' : ''
          }`}
        >
          <PixelIcon kind="cog" size={20} />
          <span className="font-pixel text-[9px]">Menu</span>
          {canClaimDaily && (
            <span
              className="absolute top-1 right-1 w-2 h-2 rounded-full bg-emerald-400"
              title="Daily disponível!"
            />
          )}
        </button>
      </div>
    </section>
  );
}
