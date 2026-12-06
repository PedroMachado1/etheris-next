import { useEffect, useState } from 'react';
import {
  BookOpen,
  Briefcase,
  Building2,
  Dumbbell,
  FlaskConical,
  Gift,
  ShoppingBag,
  Sparkles,
  Wand2,
} from 'lucide-react';
import { gameApi } from '../api/client';
import type {
  CityOverviewResponse,
  CockpitResponse,
  CraftOverviewResponse,
  SkillsOverviewResponse,
} from '../api/types';
import { ModalFrame } from '../components/ModalFrame';
import { PixelIcon } from '../components/PixelIcon';

interface CityAndTrainingModalProps {
  cockpit: CockpitResponse;
  inBattle: boolean;
  onClose: () => void;
  onCockpitRefresh: (cockpit: CockpitResponse, message?: string) => void;
  onError: (err: unknown) => void;
}

export function CityAndTrainingModal({
  cockpit,
  inBattle,
  onClose,
  onCockpitRefresh,
  onError,
}: CityAndTrainingModalProps) {
  const [tab, setTab] = useState<'city' | 'training' | 'skills' | 'craft'>('city');
  const [cityData, setCityData] = useState<CityOverviewResponse | null>(null);
  const [skillsData, setSkillsData] = useState<SkillsOverviewResponse | null>(null);
  const [craftData, setCraftData] = useState<CraftOverviewResponse | null>(null);
  const [busy, setBusy] = useState(false);

  async function loadAll() {
    try {
      const [c, s, cr] = await Promise.all([
        gameApi.getCity(),
        gameApi.getSkills(),
        gameApi.getCraft(),
      ]);
      setCityData(c);
      setSkillsData(s);
      setCraftData(cr);
    } catch (err) {
      onError(err);
    }
  }

  useEffect(() => {
    void loadAll();
  }, []);

  const character = cockpit.character;

  async function runCharAction(
    fn: () => Promise<{ message: string; cockpit: CockpitResponse }>,
  ) {
    setBusy(true);
    try {
      const res = await fn();
      onCockpitRefresh(res.cockpit, res.message);
      await loadAll();
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  return (
    <ModalFrame
      title="Cidade, Treino, Habilidades & Artesanato"
      subtitle={
        character
          ? `${character.region_name} · Orbs: ${character.orbs.toLocaleString('pt-BR')} ◎ · PA: ${character.action_points}/${character.max_action_points} · Conhecimento: ${character.knowledge_points}`
          : 'Carregando...'
      }
      icon={<Building2 className="w-5 h-5" />}
      onClose={onClose}
    >
      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          onClick={() => setTab('city')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'city' ? 'stone-btn-gold' : ''
          }`}
        >
          <ShoppingBag className="w-3.5 h-3.5" />
          Cidade & Daily
        </button>
        <button
          type="button"
          onClick={() => setTab('training')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'training' ? 'stone-btn-gold' : ''
          }`}
        >
          <Dumbbell className="w-3.5 h-3.5" />
          Treino & Cinto
        </button>
        <button
          type="button"
          onClick={() => setTab('skills')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'skills' ? 'stone-btn-ether' : ''
          }`}
        >
          <Wand2 className="w-3.5 h-3.5" />
          Skills & Bênçãos
        </button>
        <button
          type="button"
          onClick={() => setTab('craft')}
          className={`stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1 ${
            tab === 'craft' ? 'stone-btn-emerald' : ''
          }`}
        >
          <FlaskConical className="w-3.5 h-3.5" />
          Artesanato
        </button>
      </div>

      {/* Tab 1: City & Daily */}
      {tab === 'city' && (
        <div className="space-y-4">
          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            <div className="stone-inset p-3 flex items-center justify-between gap-3">
              <div>
                <div className="font-pixel text-xs text-emerald-200 flex items-center gap-1.5">
                  <Gift className="w-4 h-4 text-emerald-400" />
                  Benefício Diário (12h)
                </div>
                <p className="text-sm text-[#c7baa0]">
                  Regenera PA, Resistência, Vitalidade e Éter ao máximo.
                </p>
              </div>
              <button
                type="button"
                disabled={busy || inBattle || !cockpit.can_claim_daily}
                onClick={() => void runCharAction(() => gameApi.claimDaily())}
                className="stone-btn stone-btn-emerald px-3 py-1.5 text-xs font-pixel shrink-0"
              >
                {cockpit.can_claim_daily ? 'Resgatar Daily' : 'Em Recarga'}
              </button>
            </div>

            <div className="stone-inset p-3 flex items-center justify-between gap-3">
              <div>
                <div className="font-pixel text-xs text-amber-200 flex items-center gap-1.5">
                  <Briefcase className="w-4 h-4 text-amber-400" />
                  Trabalhar na Cidade
                </div>
                <p className="text-sm text-[#c7baa0]">
                  {cityData?.is_city
                    ? `${cityData.region_name}: ${cityData.work_wage_range[0]}–${cityData.work_wage_range[1]} ◎ (${cityData.work_ap_cost} PA)`
                    : 'Disponível apenas em Metrolis ou Sword Town.'}
                </p>
              </div>
              <button
                type="button"
                disabled={busy || inBattle || !cityData?.is_city}
                onClick={() =>
                  void runCharAction(async () => {
                    const r = await gameApi.cityWork();
                    setCityData(r.city);
                    return r;
                  })
                }
                className="stone-btn stone-btn-gold px-3 py-1.5 text-xs font-pixel shrink-0"
              >
                Trabalhar
              </button>
            </div>
          </div>

          {cityData && !cityData.is_city && (
            <div className="stone-inset p-4 text-sm text-amber-200">
              Você está em <strong>{cityData.region_name}</strong>. Viaje para{' '}
              <strong>Metrolis</strong> ou <strong>Sword Town</strong> no Mapa Mundi para comprar
              ou vender na Loja da Cidade!
            </div>
          )}

          {cityData && cityData.is_city && (
            <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
              <div className="space-y-2">
                <h3 className="font-pixel text-xs text-amber-200">
                  Loja de {cityData.region_name} (Desconto:{' '}
                  {(cityData.discount_multiplier * 100).toFixed(0)}%)
                </h3>
                <div className="space-y-2 max-h-80 overflow-y-auto stone-scroll pr-1">
                  {cityData.shop_items.map((item) => (
                    <div
                      key={item.item_id}
                      className="stone-inset p-2.5 flex items-center justify-between gap-2"
                    >
                      <div className="flex items-center gap-2.5 min-w-0">
                        <div className="slot-cell p-1 shrink-0">
                          <PixelIcon
                            itemId={item.item_id}
                            category={item.category}
                            size={24}
                          />
                        </div>
                        <div className="min-w-0">
                          <div className="font-pixel text-[10px] text-amber-200 truncate">
                            {item.display_name}{' '}
                            <span className="text-[#a89b82]">(tem {item.owned})</span>
                          </div>
                          <div className="text-xs text-[#c7baa0] truncate">
                            {item.description}
                          </div>
                        </div>
                      </div>
                      <button
                        type="button"
                        disabled={
                          busy || (character ? character.orbs < item.effective_price : true)
                        }
                        onClick={() =>
                          void runCharAction(async () => {
                            const r = await gameApi.cityBuy(item.item_id, 1);
                            setCityData(r.city);
                            return r;
                          })
                        }
                        className="stone-btn stone-btn-gold px-2.5 py-1 text-[10px] font-pixel shrink-0"
                      >
                        {item.effective_price} ◎
                      </button>
                    </div>
                  ))}
                </div>
              </div>

              <div className="space-y-2">
                <h3 className="font-pixel text-xs text-emerald-200">
                  Vender Itens (Multiplicador: {cityData.sell_multiplier.toFixed(1)}x)
                </h3>
                <div className="space-y-2 max-h-80 overflow-y-auto stone-scroll pr-1">
                  {cityData.sellable_items.length === 0 ? (
                    <div className="stone-inset p-3 text-sm text-[#9c8f77]">
                      Nenhum item vendável no inventário.
                    </div>
                  ) : (
                    cityData.sellable_items.map((item) => (
                      <div
                        key={item.item_id}
                        className="stone-inset p-2.5 flex items-center justify-between gap-2"
                      >
                        <div className="flex items-center gap-2 min-w-0">
                          <div className="slot-cell p-1 shrink-0">
                            <PixelIcon
                              itemId={item.item_id}
                              category={item.category}
                              size={22}
                            />
                          </div>
                          <div className="min-w-0">
                            <div className="font-pixel text-[10px] text-white truncate">
                              {item.display_name} ×{item.quantity}
                            </div>
                            <div className="text-xs text-emerald-300">
                              +{item.unit_sell_price} ◎ / unid.
                            </div>
                          </div>
                        </div>
                        <div className="flex gap-1 shrink-0">
                          <button
                            type="button"
                            disabled={busy}
                            onClick={() =>
                              void runCharAction(async () => {
                                const r = await gameApi.citySell(item.item_id, 1);
                                setCityData(r.city);
                                return r;
                              })
                            }
                            className="stone-btn px-2 py-1 text-[10px] font-pixel"
                          >
                            Vender 1
                          </button>
                          {item.quantity > 1 && (
                            <button
                              type="button"
                              disabled={busy}
                              onClick={() =>
                                void runCharAction(async () => {
                                  const r = await gameApi.citySell(item.item_id, item.quantity);
                                  setCityData(r.city);
                                  return r;
                                })
                              }
                              className="stone-btn stone-btn-gold px-2 py-1 text-[10px] font-pixel"
                            >
                              Tudo
                            </button>
                          )}
                        </div>
                      </div>
                    ))
                  )}
                </div>
              </div>
            </div>
          )}
        </div>
      )}

      {/* Tab 2: Training, Study, Rest, Meditate & Battle Allocation */}
      {tab === 'training' && character && (
        <div className="space-y-4">
          <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
            <div className="stone-inset p-3 space-y-2">
              <div className="font-pixel text-xs text-rose-200">
                Força Nv.{character.strength_level}
              </div>
              <div className="text-xs text-[#c7baa0]">XP: {character.strength_xp}/100</div>
              <button
                type="button"
                disabled={busy || inBattle || character.action_points < 1}
                onClick={() => void runCharAction(() => gameApi.train('strength'))}
                className="stone-btn stone-btn-crimson w-full py-1.5 text-[10px] font-pixel"
              >
                Treinar Força (1 PA)
              </button>
            </div>

            <div className="stone-inset p-3 space-y-2">
              <div className="font-pixel text-xs text-emerald-200">
                Saúde Nv.{character.health_level}
              </div>
              <div className="text-xs text-[#c7baa0]">XP: {character.health_xp}/100</div>
              <button
                type="button"
                disabled={busy || inBattle || character.action_points < 1}
                onClick={() => void runCharAction(() => gameApi.train('health'))}
                className="stone-btn stone-btn-emerald w-full py-1.5 text-[10px] font-pixel"
              >
                Treinar Saúde (1 PA)
              </button>
            </div>

            <div className="stone-inset p-3 space-y-2">
              <div className="font-pixel text-xs text-sky-200">
                Inteligência Nv.{character.intelligence_level}
              </div>
              <div className="text-xs text-[#c7baa0]">
                XP: {character.intelligence_xp}/100 · Conhecimento: {character.knowledge_points} (
                {character.knowledge_xp}/200)
              </div>
              <button
                type="button"
                disabled={busy || inBattle || character.action_points < 2}
                onClick={() => void runCharAction(() => gameApi.study())}
                className="stone-btn stone-btn-ether w-full py-1.5 text-[10px] font-pixel flex items-center justify-center gap-1"
              >
                <BookOpen className="w-3.5 h-3.5" />
                Estudar (2 PA)
              </button>
            </div>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            <div className="stone-inset p-3 flex items-center justify-between gap-2">
              <div>
                <div className="font-pixel text-xs text-purple-200">
                  Meditar · Nível Mental: {character.mental_level}
                </div>
                <div className="text-sm text-[#c7baa0]">
                  Potencial atual: {character.potential.toFixed(2)}x (3 PA)
                </div>
              </div>
              <button
                type="button"
                disabled={busy || inBattle || character.action_points < 3}
                onClick={() => void runCharAction(() => gameApi.meditate())}
                className="stone-btn stone-btn-ether px-3 py-1.5 text-xs font-pixel shrink-0"
              >
                Meditar
              </button>
            </div>

            <div className="stone-inset p-3 flex items-center justify-between gap-2">
              <div>
                <div className="font-pixel text-xs text-emerald-200">Descansar</div>
                <div className="text-sm text-[#c7baa0]">
                  Recupera Resistência, Vitalidade e Éter ({character.is_city ? 'Grátis na Cidade' : '3 PA'})
                </div>
              </div>
              <button
                type="button"
                disabled={
                  busy ||
                  inBattle ||
                  (!character.is_city && character.action_points < 3)
                }
                onClick={() => void runCharAction(() => gameApi.rest())}
                className="stone-btn stone-btn-emerald px-3 py-1.5 text-xs font-pixel shrink-0"
              >
                Descansar
              </button>
            </div>
          </div>

          {/* Cinto de Batalha (Alocar / Desalocar) */}
          <div className="stone-inset p-3 space-y-2.5">
            <h3 className="font-pixel text-xs text-amber-200">
              Cinto de Batalha (Alocar / Desalocar Consumíveis)
            </h3>
            <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
              <div className="space-y-1.5">
                <div className="text-xs text-[#a89b82]">No Cinto ({cockpit.battle_inventory.length}/6):</div>
                {cockpit.battle_inventory.length === 0 ? (
                  <div className="text-xs text-slate-500">Nenhum item alocado.</div>
                ) : (
                  cockpit.battle_inventory.map((bi) => (
                    <div
                      key={bi.item_id}
                      className="flex items-center justify-between bg-black/35 px-2.5 py-1.5 border border-slate-800"
                    >
                      <span className="text-sm">
                        {bi.display_name} ×{bi.quantity}
                      </span>
                      <button
                        type="button"
                        disabled={busy || inBattle}
                        onClick={() =>
                          void runCharAction(() => gameApi.deallocateItem(bi.item_id, 1))
                        }
                        className="stone-btn px-2 py-0.5 text-[10px] font-pixel"
                      >
                        -1 Desalocar
                      </button>
                    </div>
                  ))
                )}
              </div>

              <div className="space-y-1.5">
                <div className="text-xs text-[#a89b82]">Disponíveis no Inventário:</div>
                {cockpit.inventory
                  .filter((i) => i.usable_in_battle)
                  .map((i) => (
                    <div
                      key={i.item_id}
                      className="flex items-center justify-between bg-black/35 px-2.5 py-1.5 border border-slate-800"
                    >
                      <span className="text-sm">
                        {i.display_name} ×{i.quantity}
                      </span>
                      <button
                        type="button"
                        disabled={busy || inBattle}
                        onClick={() =>
                          void runCharAction(() => gameApi.allocateItem(i.item_id, 1))
                        }
                        className="stone-btn stone-btn-gold px-2 py-0.5 text-[10px] font-pixel"
                      >
                        +1 Alocar
                      </button>
                    </div>
                  ))}
              </div>
            </div>
          </div>
        </div>
      )}

      {/* Tab 3: Skills & Ether Blessings */}
      {tab === 'skills' && skillsData && (
        <div className="space-y-4">
          <div className="stone-inset p-3 flex flex-wrap items-center justify-between gap-2">
            <div className="text-sm text-[#e0d3b8]">
              Pontos de Conhecimento:{' '}
              <strong className="text-amber-300">{skillsData.knowledge_points}</strong> · XP
              Conhecimento: {skillsData.knowledge_xp}/200
            </div>
            <div className="text-xs text-sky-300">
              Bênçãos Ativas: {skillsData.active_blessings.length}/
              {skillsData.max_active_blessings}
            </div>
          </div>

          <div className="space-y-2">
            <h3 className="font-pixel text-xs text-sky-200 flex items-center gap-1.5">
              <Sparkles className="w-4 h-4 text-sky-400" />
              Bênçãos de Éter (até {skillsData.max_active_blessings} ativas)
            </h3>
            <div className="grid grid-cols-1 md:grid-cols-3 gap-2.5">
              {skillsData.all_blessings.map((b) => (
                <div
                  key={b.key}
                  className={`stone-inset p-2.5 flex flex-col justify-between gap-2 ${
                    b.active ? 'ring-1 ring-sky-400/70' : ''
                  }`}
                >
                  <div>
                    <div className="font-pixel text-[10px] text-amber-200">
                      {b.emoji} {b.display_name}
                    </div>
                    <div className="text-xs text-[#c7baa0] mt-0.5">{b.description}</div>
                    <div className="text-xs text-sky-300 mt-0.5">
                      Custo: {b.ether_per_turn} Éter/turno
                    </div>
                  </div>
                  <button
                    type="button"
                    disabled={busy || inBattle}
                    onClick={() =>
                      void runCharAction(async () => {
                        const r = await gameApi.toggleBlessing(b.key);
                        setSkillsData(r.skills);
                        return r;
                      })
                    }
                    className={`stone-btn py-1 text-[10px] font-pixel ${
                      b.active ? 'stone-btn-emerald' : 'stone-btn-ether'
                    }`}
                  >
                    {b.active ? 'Ativa (Desativar)' : 'Ativar'}
                  </button>
                </div>
              ))}
            </div>
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            <div className="space-y-2">
              <h3 className="font-pixel text-xs text-amber-200">
                Habilidades Aprendidas ({skillsData.learned_skills.length})
              </h3>
              <div className="space-y-2 max-h-72 overflow-y-auto stone-scroll pr-1">
                {skillsData.learned_skills.map((sk) => (
                  <div
                    key={sk.id}
                    className="stone-inset p-2.5 flex items-center justify-between gap-2"
                  >
                    <div className="flex items-center gap-2 min-w-0">
                      <PixelIcon itemId={sk.id} size={22} />
                      <div className="min-w-0">
                        <div className="font-pixel text-[10px] text-white truncate">
                          {sk.display_name}{' '}
                          <span className="text-sky-300">({sk.ether_cost} ETR)</span>
                        </div>
                        <div className="text-xs text-[#a89b82] truncate">{sk.description}</div>
                      </div>
                    </div>
                    <button
                      type="button"
                      disabled={busy || inBattle}
                      onClick={() =>
                        void runCharAction(async () => {
                          const r = await gameApi.toggleSkill(sk.id);
                          setSkillsData(r.skills);
                          return r;
                        })
                      }
                      className={`stone-btn px-2.5 py-1 text-[10px] font-pixel shrink-0 ${
                        sk.equipped ? 'stone-btn-emerald' : ''
                      }`}
                    >
                      {sk.equipped ? 'Equipada' : 'Equipar'}
                    </button>
                  </div>
                ))}
              </div>
            </div>

            <div className="space-y-2">
              <h3 className="font-pixel text-xs text-purple-200">
                Aprender Novas Habilidades ({skillsData.learnable_skills.length})
              </h3>
              <div className="space-y-2 max-h-72 overflow-y-auto stone-scroll pr-1">
                {skillsData.learnable_skills.length === 0 ? (
                  <div className="stone-inset p-3 text-sm text-[#9c8f77]">
                    Estude ou medite para descobrir novas habilidades!
                  </div>
                ) : (
                  skillsData.learnable_skills.map((sk) => (
                    <div
                      key={sk.id}
                      className="stone-inset p-2.5 flex items-center justify-between gap-2"
                    >
                      <div className="flex items-center gap-2 min-w-0">
                        <PixelIcon itemId={sk.id} size={22} />
                        <div className="min-w-0">
                          <div className="font-pixel text-[10px] text-amber-200 truncate">
                            {sk.display_name} ({sk.knowledge_cost} pts)
                          </div>
                          <div className="text-xs text-[#a89b82] truncate">{sk.description}</div>
                        </div>
                      </div>
                      <button
                        type="button"
                        disabled={busy || inBattle || !sk.can_learn}
                        onClick={() =>
                          void runCharAction(async () => {
                            const r = await gameApi.learnSkill(sk.id);
                            setSkillsData(r.skills);
                            return r;
                          })
                        }
                        className="stone-btn stone-btn-gold px-2.5 py-1 text-[10px] font-pixel shrink-0"
                      >
                        Aprender
                      </button>
                    </div>
                  ))
                )}
              </div>
            </div>
          </div>
        </div>
      )}

      {/* Tab 4: Craft */}
      {tab === 'craft' && craftData && (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          {craftData.recipes.map((rec) => (
            <div
              key={rec.output_item_id}
              className="stone-inset p-3 flex items-center justify-between gap-3"
            >
              <div className="flex items-center gap-2.5 min-w-0">
                <div className="slot-cell p-1 shrink-0">
                  <PixelIcon itemId={rec.output_item_id} size={26} />
                </div>
                <div className="min-w-0">
                  <div className="font-pixel text-[10px] text-amber-200 truncate">
                    {rec.output_quantity}x {rec.display_name}
                  </div>
                  <div className="text-xs text-[#c7baa0]">
                    {rec.ingredients
                      .map((ing) => `${ing.quantity}x ${ing.display_name} (${ing.available})`)
                      .join(', ')}
                  </div>
                </div>
              </div>
              <button
                type="button"
                disabled={busy || inBattle || !rec.can_craft}
                onClick={() =>
                  void runCharAction(() => gameApi.craftItem(rec.output_item_id, 1))
                }
                className="stone-btn stone-btn-emerald px-3 py-1.5 text-[10px] font-pixel shrink-0"
              >
                Fabricar
              </button>
            </div>
          ))}
        </div>
      )}
    </ModalFrame>
  );
}
