import { useEffect, useState } from 'react';
import { Compass, MapPin, Skull, Swords } from 'lucide-react';
import { gameApi } from '../api/client';
import type {
  CockpitResponse,
  DungeonsListResponse,
  WorldMapResponse,
  WorldRegionNodeDto,
} from '../api/types';
import { ModalFrame } from '../components/ModalFrame';
import { resolveSceneAssetUrl } from '../utils/assets';

interface WorldMapModalProps {
  initialTab?: 'map' | 'dungeons';
  inBattle: boolean;
  onClose: () => void;
  onCockpitRefresh: (cockpit: CockpitResponse, message?: string) => void;
  onError: (err: unknown) => void;
}

export function WorldMapModal({
  initialTab = 'map',
  inBattle,
  onClose,
  onCockpitRefresh,
  onError,
}: WorldMapModalProps) {
  const [tab, setTab] = useState<'map' | 'dungeons'>(initialTab);
  const [worldMap, setWorldMap] = useState<WorldMapResponse | null>(null);
  const [dungeonsData, setDungeonsData] = useState<DungeonsListResponse | null>(null);
  const [selectedRegion, setSelectedRegion] = useState<WorldRegionNodeDto | null>(null);
  const [busy, setBusy] = useState(false);

  async function load() {
    try {
      const [mapRes, dngRes] = await Promise.all([
        gameApi.getWorldMap(),
        gameApi.getDungeons(),
      ]);
      setWorldMap(mapRes);
      setDungeonsData(dngRes);
      const current =
        mapRes.regions.find((r) => r.is_current) ?? mapRes.regions[0] ?? null;
      setSelectedRegion((prev) =>
        prev ? mapRes.regions.find((r) => r.key === prev.key) ?? current : current,
      );
    } catch (err) {
      onError(err);
    }
  }

  useEffect(() => {
    void load();
  }, []);

  async function handleTravel(regionKey: string) {
    setBusy(true);
    try {
      const res = await gameApi.travelWorld(regionKey);
      onCockpitRefresh(res.cockpit, res.message);
      await load();
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleEnterDungeon(dungeonId: string) {
    setBusy(true);
    try {
      const res = await gameApi.enterDungeon(dungeonId);
      onCockpitRefresh(res.cockpit, res.message);
      onClose();
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleAbandonDungeon() {
    setBusy(true);
    try {
      const res = await gameApi.abandonDungeon();
      onCockpitRefresh(res.cockpit, res.message);
      await load();
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  return (
    <ModalFrame
      title="Atlas de Etheris (18 Regiões) & Dungeons (7)"
      subtitle={
        worldMap
          ? `Posição atual: ${worldMap.current_region} · Orbs: ${worldMap.orbs.toLocaleString('pt-BR')} ◎ · PL: ${worldMap.pl.toLocaleString('pt-BR')}`
          : 'Carregando cartografia...'
      }
      icon={<Compass className="w-5 h-5" />}
      onClose={onClose}
    >
      <div className="flex gap-2">
        <button
          type="button"
          onClick={() => setTab('map')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel ${
            tab === 'map' ? 'stone-btn-gold' : ''
          }`}
        >
          Mapa Mundi (18)
        </button>
        <button
          type="button"
          onClick={() => setTab('dungeons')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel ${
            tab === 'dungeons' ? 'stone-btn-ether' : ''
          }`}
        >
          Dungeons ({dungeonsData?.dungeons.length ?? 7})
        </button>
      </div>

      {tab === 'map' && worldMap && (
        <div className="grid grid-cols-1 lg:grid-cols-[1fr_290px] gap-4">
          {/* 5x4 Grid Map */}
          <div className="parchment-map p-3 overflow-x-auto">
            <div className="grid grid-cols-5 gap-2 min-w-[540px]">
              {Array.from({ length: 20 }).map((_, idx) => {
                const gx = idx % 5;
                const gy = Math.floor(idx / 5);
                const node = worldMap.regions.find(
                  (r) => r.coords[0] === gx && r.coords[1] === gy,
                );
                if (!node) {
                  return (
                    <div
                      key={`void-${gx}-${gy}`}
                      className="h-24 border border-dashed border-[#8a6d43]/35 bg-[#b29463]/30 flex items-center justify-center text-xs text-[#694f2a]/60"
                    >
                      Abismo
                    </div>
                  );
                }
                const isSelected = selectedRegion?.key === node.key;
                return (
                  <button
                    key={node.key}
                    type="button"
                    onClick={() => setSelectedRegion(node)}
                    className={`relative h-24 p-1.5 text-left border-2 transition flex flex-col justify-between cursor-pointer overflow-hidden ${
                      node.is_current
                        ? 'border-orange-700 bg-[#efe0bc] ring-2 ring-orange-500/70'
                        : isSelected
                          ? 'border-[#3c2b17] bg-[#f5e7c9]'
                          : 'border-[#6f5430] bg-[#dfc99d] hover:bg-[#ead6ae]'
                    }`}
                  >
                    <div className="flex items-start justify-between gap-1 z-10">
                      <span className="font-pixel text-[9px] leading-tight text-[#2b1b0a]">
                        {node.biome_emoji} {node.display_name}
                      </span>
                      {node.is_current && (
                        <MapPin className="w-3.5 h-3.5 text-orange-700 shrink-0" />
                      )}
                    </div>
                    <div className="z-10 flex items-center justify-between text-[11px] font-semibold text-[#473118]">
                      <span>PL {node.recommended_pl}</span>
                      <span>
                        {node.is_current
                          ? 'Atual'
                          : node.effective_price === 0
                            ? 'Grátis'
                            : `${node.effective_price}◎`}
                      </span>
                    </div>
                    {node.neighbors.right && (
                      <span className="absolute right-0.5 top-1/2 -translate-y-1/2 text-[10px] text-[#5e4220] opacity-65">
                        →
                      </span>
                    )}
                    {node.neighbors.down && (
                      <span className="absolute bottom-0.5 left-1/2 -translate-x-1/2 text-[10px] text-[#5e4220] opacity-65">
                        ↓
                      </span>
                    )}
                  </button>
                );
              })}
            </div>
          </div>

          {/* Selected Region Inspector */}
          <div className="stone-inset p-3 flex flex-col justify-between gap-3">
            {selectedRegion ? (
              <>
                <div className="space-y-2.5">
                  <div className="aspect-[16/10] border-2 border-black overflow-hidden bg-black">
                    <img
                      src={resolveSceneAssetUrl(selectedRegion.scene_asset_key)}
                      alt={selectedRegion.display_name}
                      className="w-full h-full object-cover pixelated"
                    />
                  </div>
                  <div>
                    <div className="font-pixel text-xs text-amber-200">
                      {selectedRegion.biome_emoji} {selectedRegion.display_name}
                    </div>
                    <div className="text-sm text-[#c2b59a]">
                      Bioma: {selectedRegion.biome} · Coords ({selectedRegion.coords[0]},{' '}
                      {selectedRegion.coords[1]})
                    </div>
                  </div>
                  <div className="space-y-1 text-sm">
                    <div>
                      PL Recomendado:{' '}
                      <strong className="text-amber-300">{selectedRegion.recommended_pl}</strong>
                    </div>
                    <div>
                      Custo de Viagem:{' '}
                      <strong className="text-emerald-300">
                        {selectedRegion.effective_price} ◎
                      </strong>{' '}
                      {selectedRegion.visited ? '(Já visitada)' : '(1ª descoberta)'}
                    </div>
                    {selectedRegion.faction_name && (
                      <div>
                        Domínio:{' '}
                        <strong className="text-sky-300">{selectedRegion.faction_name}</strong>
                      </div>
                    )}
                    {selectedRegion.is_city && (
                      <div className="text-emerald-300">Possui Loja e Trabalho de Cidade</div>
                    )}
                  </div>
                  <div className="text-xs text-[#9c8f77] border-t border-white/10 pt-2">
                    Conexões:{' '}
                    {[
                      selectedRegion.neighbors.up && `↑ ${selectedRegion.neighbors.up}`,
                      selectedRegion.neighbors.down && `↓ ${selectedRegion.neighbors.down}`,
                      selectedRegion.neighbors.left && `← ${selectedRegion.neighbors.left}`,
                      selectedRegion.neighbors.right && `→ ${selectedRegion.neighbors.right}`,
                    ]
                      .filter(Boolean)
                      .join(' · ') || '—'}
                  </div>
                </div>

                <button
                  type="button"
                  disabled={
                    busy ||
                    inBattle ||
                    selectedRegion.is_current ||
                    worldMap.orbs < selectedRegion.effective_price
                  }
                  onClick={() => void handleTravel(selectedRegion.key)}
                  className="stone-btn stone-btn-gold w-full py-2 text-xs font-pixel"
                >
                  {selectedRegion.is_current
                    ? 'Você está aqui'
                    : inBattle
                      ? 'Conclua o combate antes'
                      : `Viajar (${selectedRegion.effective_price} ◎)`}
                </button>
              </>
            ) : (
              <div className="text-sm text-slate-400">Selecione uma região no mapa.</div>
            )}
          </div>
        </div>
      )}

      {tab === 'dungeons' && dungeonsData && (
        <div className="space-y-3">
          {dungeonsData.active_dungeon && (
            <div className="stone-inset p-3 border-purple-600/70 flex flex-wrap items-center justify-between gap-3">
              <div>
                <div className="font-pixel text-xs text-purple-200">
                  Dungeon Ativa: {dungeonsData.active_dungeon.display_name}
                </div>
                <div className="text-sm text-[#c7baa0]">
                  Onda {dungeonsData.active_dungeon.current_wave}/
                  {dungeonsData.active_dungeon.total_waves}
                </div>
              </div>
              <button
                type="button"
                disabled={busy || inBattle}
                onClick={() => void handleAbandonDungeon()}
                className="stone-btn stone-btn-crimson px-3 py-1.5 text-xs font-pixel"
              >
                Abandonar Dungeon
              </button>
            </div>
          )}

          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            {dungeonsData.dungeons.map((d) => (
              <div
                key={d.id}
                className="stone-inset p-3 flex flex-col justify-between gap-2.5"
              >
                <div className="space-y-1">
                  <div className="flex items-center justify-between gap-2">
                    <span className="font-pixel text-xs text-amber-200">
                      {d.emoji} {d.display_name}
                    </span>
                    <span className="font-pixel text-[10px] px-1.5 py-0.5 bg-black/50 border border-slate-700 text-purple-200">
                      Tier {d.tier}
                    </span>
                  </div>
                  <div className="text-sm text-[#c7baa0]">
                    Região: <strong>{d.region_name}</strong> · PL Rec.{' '}
                    <strong className="text-amber-300">{d.recommended_pl}</strong> · {d.waves_count}{' '}
                    ondas · Custo: <strong>{d.ap_cost} PA</strong>
                  </div>
                  <div className="text-xs text-rose-300 flex items-center gap-1">
                    <Skull className="w-3.5 h-3.5" />
                    Anomalia: {d.anomaly} · Relíquia do Boss: {d.relic_boss_key}
                  </div>
                  <div className="text-xs text-emerald-300">
                    {d.cleared ? `Concluída (${d.kills}x)` : 'Ainda não concluída'}
                  </div>
                </div>

                <button
                  type="button"
                  disabled={
                    busy ||
                    inBattle ||
                    !d.can_enter_here ||
                    dungeonsData.action_points < d.ap_cost
                  }
                  onClick={() => void handleEnterDungeon(d.id)}
                  className="stone-btn stone-btn-ether py-1.5 px-3 text-xs font-pixel flex items-center justify-center gap-1.5"
                >
                  <Swords className="w-3.5 h-3.5" />
                  {d.can_enter_here
                    ? `Entrar (${d.ap_cost} PA)`
                    : `Viaje para ${d.region_name}`}
                </button>
              </div>
            ))}
          </div>
        </div>
      )}
    </ModalFrame>
  );
}
