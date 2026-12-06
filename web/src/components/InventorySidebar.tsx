import { useMemo, useState } from 'react';
import { Backpack, Shield, Sparkles, Swords } from 'lucide-react';
import type { CockpitInventoryItemDto, UiInventoryCategory } from '../api/types';
import { PixelIcon } from './PixelIcon';

interface InventorySidebarProps {
  items: CockpitInventoryItemDto[];
  inBattle: boolean;
  busy: boolean;
  onEquipItem: (queryKey: string) => Promise<void>;
  onUseItem: (itemId: string) => Promise<void>;
  onReadLore: (itemId: string) => Promise<void>;
  onAllocateBattleItem: (itemId: string) => Promise<void>;
  onOpenEquipmentModal: () => void;
}

const CATEGORIES: { key: UiInventoryCategory; label: string }[] = [
  { key: 'weapons', label: 'Armas' },
  { key: 'armor', label: 'Armaduras' },
  { key: 'apparel', label: 'Acessórios' },
  { key: 'potions', label: 'Poções' },
];

const MIN_SLOTS = 12;

export function InventorySidebar({
  items,
  inBattle,
  busy,
  onEquipItem,
  onUseItem,
  onReadLore,
  onAllocateBattleItem,
  onOpenEquipmentModal,
}: InventorySidebarProps) {
  const [activeCategory, setActiveCategory] = useState<UiInventoryCategory>('weapons');
  const [selectedKey, setSelectedKey] = useState<string | null>(null);
  const [hoveredKey, setHoveredKey] = useState<string | null>(null);

  const categorized = useMemo(() => {
    const map: Record<UiInventoryCategory, CockpitInventoryItemDto[]> = {
      weapons: [],
      armor: [],
      apparel: [],
      potions: [],
    };
    for (const item of items) {
      map[item.category]?.push(item);
    }
    return map;
  }, [items]);

  const currentItems = categorized[activeCategory];
  const inspectKey = hoveredKey ?? selectedKey;
  const selectedItem =
    currentItems.find((i) => i.query_key === inspectKey) ??
    currentItems.find((i) => i.query_key === selectedKey) ??
    currentItems[0] ??
    null;
  const emptyCount = Math.max(0, MIN_SLOTS - currentItems.length);

  return (
    <section className="stone-frame p-2.5 flex flex-col gap-2.5 h-full min-h-[300px]">
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-1.5">
          <Backpack className="w-4 h-4 text-amber-300" />
          <h2 className="font-pixel text-[11px] uppercase tracking-wider text-amber-200">
            Inventário
          </h2>
        </div>
        <button
          type="button"
          onClick={onOpenEquipmentModal}
          className="stone-btn px-2 py-0.5 text-[10px] font-pixel flex items-center gap-1 text-sky-200"
          title="Abrir Arsenal de 8 Slots e Forja"
        >
          <Shield className="w-3 h-3" />
          Arsenal
        </button>
      </div>

      {/* Category Tabs */}
      <div className="grid grid-cols-4 gap-1">
        {CATEGORIES.map((cat) => {
          const count = categorized[cat.key].length;
          const active = activeCategory === cat.key;
          return (
            <button
              key={cat.key}
              type="button"
              onClick={() => {
                setActiveCategory(cat.key);
                setSelectedKey(null);
              }}
              className={`stone-btn px-1 py-1 text-[10px] font-pixel leading-tight text-center ${
                active ? 'stone-btn-gold ring-1 ring-amber-300/60' : 'text-[#bfb297]'
              }`}
            >
              <span className="block truncate">{cat.label}</span>
              <span className="text-[9px] opacity-80">({count})</span>
            </button>
          );
        })}
      </div>

      {/* Dark Blue Slot Grid */}
      <div className="stone-inset p-2 grid grid-cols-4 gap-1.5 content-start max-h-[210px] overflow-y-auto stone-scroll">
        {currentItems.map((item) => {
          const isSelected = selectedItem?.query_key === item.query_key;
          return (
            <button
              key={item.query_key}
              type="button"
              onClick={() => setSelectedKey(item.query_key)}
              onMouseEnter={() => setHoveredKey(item.query_key)}
              onMouseLeave={() => setHoveredKey(null)}
              onDoubleClick={() => {
                if (busy) return;
                if (item.is_equipable) {
                  void onEquipItem(item.query_key);
                } else if (item.is_lore) {
                  void onReadLore(item.item_id);
                } else if (item.usable_out_of_battle || inBattle) {
                  void onUseItem(item.item_id);
                }
              }}
              title={`${item.display_name} (${item.quantity}x)`}
              className={`slot-cell relative aspect-square flex items-center justify-center p-1 cursor-pointer ${
                isSelected ? 'slot-cell-active' : ''
              }`}
            >
              <PixelIcon
                itemId={item.item_id}
                category={item.category}
                slotKey={item.slot_key}
                size={28}
              />
              {item.quantity > 1 && (
                <span className="absolute bottom-0.5 right-0.5 px-1 bg-black/85 border border-slate-700 text-[10px] font-pixel text-amber-200 leading-none">
                  {item.quantity}
                </span>
              )}
              {item.refine_level > 0 && (
                <span className="absolute top-0.5 left-0.5 px-1 bg-amber-900/90 text-[9px] font-pixel text-amber-200 leading-none">
                  +{item.refine_level}
                </span>
              )}
              {item.battle_allocated_qty > 0 && (
                <span className="absolute top-0.5 right-0.5 px-1 bg-emerald-900/95 text-[9px] font-pixel text-emerald-200 leading-none">
                  B{item.battle_allocated_qty}
                </span>
              )}
            </button>
          );
        })}
        {Array.from({ length: emptyCount }).map((_, idx) => (
          <div
            key={`empty-${idx}`}
            className="slot-cell aspect-square opacity-45 pointer-events-none"
            aria-hidden="true"
          />
        ))}
      </div>

      {/* Hover / Click Inspector */}
      <div className="stone-inset p-2.5 flex-1 flex flex-col justify-between gap-2 min-h-[116px]">
        {selectedItem ? (
          <>
            <div className="space-y-1">
              <div className="flex items-start justify-between gap-2">
                <div className="flex items-center gap-2 min-w-0">
                  <div className="slot-cell p-1 shrink-0">
                    <PixelIcon
                      itemId={selectedItem.item_id}
                      category={selectedItem.category}
                      slotKey={selectedItem.slot_key}
                      size={24}
                    />
                  </div>
                  <div className="min-w-0">
                    <div className="font-pixel text-[11px] text-amber-200 truncate">
                      {selectedItem.display_name}
                      {selectedItem.refine_level > 0 ? ` +${selectedItem.refine_level}` : ''}
                    </div>
                    <div className="text-xs text-[#a89b82] leading-none mt-0.5">
                      {selectedItem.slot_name ?? 'Item'} · Qtd {selectedItem.quantity}
                      {selectedItem.tier > 0 ? ` · Tier ${selectedItem.tier}` : ''}
                    </div>
                  </div>
                </div>
              </div>

              {selectedItem.delta_lines.length > 0 ? (
                <div className="flex flex-wrap gap-1 pt-0.5">
                  {selectedItem.delta_lines.slice(0, 4).map((line, i) => (
                    <span
                      key={i}
                      className={`text-[12px] px-1.5 py-0.2 border leading-tight ${
                        line.includes('-') && !line.includes('+-')
                          ? 'border-rose-700/60 bg-rose-950/60 text-rose-300'
                          : 'border-emerald-700/60 bg-emerald-950/60 text-emerald-300'
                      }`}
                    >
                      {line}
                    </span>
                  ))}
                </div>
              ) : (
                <p className="text-sm text-[#c7baa0] leading-snug line-clamp-2">
                  {selectedItem.description}
                </p>
              )}
            </div>

            <div className="flex flex-wrap gap-1.5">
              {selectedItem.is_equipable && (
                <button
                  type="button"
                  disabled={busy || inBattle}
                  onClick={() => void onEquipItem(selectedItem.query_key)}
                  className="stone-btn stone-btn-gold flex-1 px-2 py-1 text-[10px] font-pixel flex items-center justify-center gap-1"
                >
                  <Swords className="w-3 h-3" />
                  Equipar
                </button>
              )}
              {(selectedItem.usable_out_of_battle ||
                (inBattle && selectedItem.usable_in_battle)) && (
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void onUseItem(selectedItem.item_id)}
                  className="stone-btn stone-btn-emerald flex-1 px-2 py-1 text-[10px] font-pixel flex items-center justify-center gap-1"
                >
                  <Sparkles className="w-3 h-3" />
                  Usar
                </button>
              )}
              {selectedItem.is_lore && (
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void onReadLore(selectedItem.item_id)}
                  className="stone-btn stone-btn-ether flex-1 px-2 py-1 text-[10px] font-pixel"
                >
                  Ler Códice
                </button>
              )}
              {selectedItem.usable_in_battle && !inBattle && (
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void onAllocateBattleItem(selectedItem.item_id)}
                  className="stone-btn px-2 py-1 text-[10px] font-pixel text-sky-200"
                  title="Alocar 1x para o cinto de batalha"
                >
                  +Batalha
                </button>
              )}
            </div>
          </>
        ) : (
          <div className="text-sm text-[#8a7f6b] flex items-center justify-center h-full text-center">
            Nenhum item nesta aba. Explore, forje ou visite uma loja de cidade.
          </div>
        )}
      </div>
    </section>
  );
}
