import { Compass, Map } from 'lucide-react';
import type { CardinalDirection, GridSessionDto, GridTileKind } from '../api/types';

interface ParchmentMinimapProps {
  grid: GridSessionDto | null;
  regionName: string;
  onOpenWorldMap: () => void;
  onOpenDungeons: () => void;
}

const FACING_ROTATION: Record<CardinalDirection, number> = {
  North: 0,
  East: 90,
  South: 180,
  West: 270,
};

const FACING_PT: Record<CardinalDirection, string> = {
  North: 'N',
  East: 'L',
  South: 'S',
  West: 'O',
};

function renderTileGlyph(kind: GridTileKind, consumed: boolean) {
  switch (kind) {
    case 'Void':
      return null;
    case 'Door':
      return <span className="text-[10px] font-bold text-[#5a3b18]">▯</span>;
    case 'Chest':
      return consumed ? null : <span className="text-[10px] text-amber-800 font-bold">◆</span>;
    case 'Campfire':
      return <span className="text-[10px] text-orange-700 font-bold">▲</span>;
    case 'Trap':
      return consumed ? null : <span className="text-[10px] text-rose-800 font-bold">✕</span>;
    case 'Npc':
      return <span className="text-[10px] text-sky-900 font-bold">●</span>;
    case 'Encounter':
      return consumed ? null : <span className="text-[10px] text-red-800 font-bold">⚔</span>;
    case 'DungeonEntrance':
      return <span className="text-[10px] text-purple-900 font-bold">▼</span>;
    case 'BossLair':
      return consumed ? null : <span className="text-[10px] text-red-900 font-bold">☠</span>;
    case 'Exit':
      return <span className="text-[10px] text-emerald-900 font-bold">◈</span>;
    default:
      return null;
  }
}

export function ParchmentMinimap({
  grid,
  regionName,
  onOpenWorldMap,
  onOpenDungeons,
}: ParchmentMinimapProps) {
  const width = grid?.width ?? 9;
  const height = grid?.height ?? 9;

  return (
    <section className="stone-frame p-2.5 flex flex-col gap-2">
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-1.5 min-w-0">
          <Compass className="w-4 h-4 text-amber-300 shrink-0" />
          <h2 className="font-pixel text-[11px] uppercase tracking-wider text-amber-200 truncate">
            {grid?.title ?? regionName}
          </h2>
        </div>
        <span className="text-[10px] font-pixel px-1.5 py-0.5 bg-[#0f131a] border border-amber-700/50 text-amber-200">
          {grid ? `${grid.player_x},${grid.player_y} · ${FACING_PT[grid.facing]}` : '0,0'}
        </span>
      </div>

      {/* Weathered Parchment Grid */}
      <div className="parchment-map p-2 relative">
        {/* Compass Rose N */}
        <div
          className="absolute top-1.5 right-1.5 z-10 px-1.5 py-0.5 bg-[#3c2b17] text-[#f4e4c1] font-pixel text-[9px] border border-[#1f1408] shadow"
          title="Norte no topo"
        >
          N ↑
        </div>

        {grid ? (
          <div
            className="grid gap-[1px] mx-auto max-w-[230px]"
            style={{
              gridTemplateColumns: `repeat(${width}, minmax(0, 1fr))`,
            }}
          >
            {Array.from({ length: width * height }).map((_, idx) => {
              const x = idx % width;
              const y = Math.floor(idx / width);
              const tile = grid.tiles.find((t) => t.x === x && t.y === y);
              const isPlayer = grid.player_x === x && grid.player_y === y;
              const discovered = tile?.discovered ?? false;
              const kind: GridTileKind = tile?.kind ?? 'Void';
              const isWall = kind === 'Void';

              let bgClass = 'bg-[#7d6440]/70'; // fog-of-war
              if (discovered) {
                bgClass = isWall
                  ? 'bg-[#4f3920] border border-[#3a2815]/70'
                  : 'bg-[#e6d2a7] border border-[#bfa16f]';
              }

              return (
                <div
                  key={`${x}-${y}`}
                  title={
                    discovered
                      ? tile?.poi_label ?? (isWall ? 'Parede / Obstáculo' : 'Caminho')
                      : 'Área inexplorada'
                  }
                  className={`aspect-square flex items-center justify-center relative select-none ${bgClass}`}
                >
                  {isPlayer ? (
                    <svg
                      viewBox="0 0 16 16"
                      className="w-3.5 h-3.5 drop-shadow-[0_1px_1px_rgba(0,0,0,0.8)]"
                      style={{
                        transform: `rotate(${FACING_ROTATION[grid.facing]}deg)`,
                        transition: 'transform 120ms ease',
                      }}
                    >
                      <polygon
                        points="8,1 14,14 8,11 2,14"
                        fill="#ea580c"
                        stroke="#2e1102"
                        strokeWidth="1.5"
                      />
                    </svg>
                  ) : discovered ? (
                    renderTileGlyph(kind, tile?.poi_consumed ?? false)
                  ) : (
                    <span className="text-[8px] text-[#45311a]/60">·</span>
                  )}
                </div>
              );
            })}
          </div>
        ) : (
          <div className="h-36 flex items-center justify-center text-sm text-[#4a351c]">
            Carregando mapa local...
          </div>
        )}

        <div className="mt-1.5 flex flex-wrap items-center justify-center gap-x-2.5 gap-y-0.5 text-[11px] text-[#3d2914] font-semibold">
          <span>◆ Baú</span>
          <span>▲ Fogueira</span>
          <span>● NPC</span>
          <span>▼ Dungeon</span>
          <span>☠ Boss</span>
        </div>
      </div>

      {/* World Map & Dungeons Quick Triggers */}
      <div className="grid grid-cols-2 gap-1.5">
        <button
          type="button"
          onClick={onOpenWorldMap}
          className="stone-btn stone-btn-gold py-1.5 px-2 text-[10px] font-pixel flex items-center justify-center gap-1"
        >
          <Map className="w-3.5 h-3.5" />
          Mapa (18)
        </button>
        <button
          type="button"
          onClick={onOpenDungeons}
          className="stone-btn stone-btn-ether py-1.5 px-2 text-[10px] font-pixel flex items-center justify-center gap-1"
        >
          ▼ Dungeons (7)
        </button>
      </div>
    </section>
  );
}
