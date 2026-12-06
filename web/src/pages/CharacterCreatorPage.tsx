import { useEffect, useState } from 'react';
import { Dices, LogOut, Sparkles, Swords, UserPlus } from 'lucide-react';
import { buildAppearancePreviewUrl, gameApi } from '../api/client';
import type {
  AccountOverviewDto,
  CharacterAppearanceInput,
  CharacterCreationOptionsResponse,
  CockpitResponse,
  CombatStyleKey,
} from '../api/types';
import { PixelIcon } from '../components/PixelIcon';

interface CharacterCreatorPageProps {
  username: string;
  account: AccountOverviewDto;
  onCreated: (cockpit: CockpitResponse, message: string) => void;
  onRefreshAccount: () => Promise<unknown>;
  onLogout: () => Promise<void>;
  onError: (err: unknown) => void;
}

const FALLBACK_OPTIONS: CharacterCreationOptionsResponse = {
  personalities: [
    {
      key: 'Courage',
      display_name: 'Coragem',
      description: 'Alta chance de arriscar a vida e afinidade com golpes diretos.',
      exclusive_keys: ['Cowardice'],
      initial_skill: 'Soco Imbuído',
    },
    {
      key: 'Calm',
      display_name: 'Calma',
      description: 'Foco defensivo e controle de fluxo de Éter.',
      exclusive_keys: ['Aggressiveness'],
      initial_skill: 'Empurrão Ciclônico',
    },
    {
      key: 'Intelligence',
      display_name: 'Inteligência',
      description: 'Precisão tática e eficiência arcana.',
      exclusive_keys: ['Insanity'],
      initial_skill: 'Empurrão Ciclônico',
    },
    {
      key: 'Aggressiveness',
      display_name: 'Agressividade',
      description: 'Pressão ofensiva contínua.',
      exclusive_keys: ['Calm'],
      initial_skill: 'Chute Tornado',
    },
    {
      key: 'Arrogance',
      display_name: 'Arrogância',
      description: 'Estilo audacioso com lâminas.',
      exclusive_keys: [],
      initial_skill: 'Corte Simples',
    },
    {
      key: 'Cowardice',
      display_name: 'Covardia',
      description: 'Prioriza evasão e sobrevivência.',
      exclusive_keys: ['Courage'],
      initial_skill: 'Salto Defensivo',
    },
    {
      key: 'Insanity',
      display_name: 'Insanidade',
      description: 'Frenesi imprevisível sem recuo.',
      exclusive_keys: ['Intelligence'],
      initial_skill: 'Mordida',
    },
  ],
  combat_styles: [
    {
      key: 'Melee',
      display_name: 'Corpo-a-Corpo',
      emoji: '⚔️',
      description: 'Domina espadas, machados e a Linha de Frente.',
    },
    {
      key: 'Ranged',
      display_name: 'Distância',
      emoji: '🏹',
      description: 'Arcos e rajadas da Retaguarda contra conjuradores.',
    },
    {
      key: 'Ether',
      display_name: 'Éter',
      emoji: '🔮',
      description: 'Artes arcanas, cura e quebra de armaduras pesadas.',
    },
  ],
  appearance_options: {
    hairs: [
      'short_1',
      'short_2',
      'short_3',
      'short_4',
      'short_5',
      'short_6',
      'short_7',
      'short_8',
      'medium_1',
      'long_1',
      'long_2',
      'long_3',
      'long_4',
      'long_5',
    ],
    eyes: ['1', '2'],
    eyebrows: ['default', 'angry'],
    scars: ['', 'tiny_1', 'tiny_2', 'medium_1', 'big_eye_1'],
    face_cosmetics: ['empty', 'glasses_1', 'eye_bandana'],
    head_cosmetics: ['empty', 'strawhat'],
    skin_colors: ['#ebbba4', '#f0ab95', '#c27155', '#9e5f4a', '#4a1f15'],
    eye_colors: ['#36211c', '#3f85e8', '#15e83f', '#f55718', '#9e30f2', '#f5f5f5'],
    hair_colors: ['#171615', '#33160d', '#9e4226', '#f5c32f', '#f52f25', '#3485f7', '#a535e6'],
  },
  lineage_summary: {
    generation: 1,
    lineage_points: 0,
    starting_orbs: 0,
    offline_cap_hours: 8,
    unlocked_endings: [],
    bonus_summary: [],
  },
};

export function CharacterCreatorPage({
  username,
  account,
  onCreated,
  onRefreshAccount,
  onLogout,
  onError,
}: CharacterCreatorPageProps) {
  const [options, setOptions] = useState<CharacterCreationOptionsResponse>(FALLBACK_OPTIONS);
  const [name, setName] = useState('');
  const [selectedPersonalities, setSelectedPersonalities] = useState<string[]>([
    'Courage',
    'Intelligence',
    'Calm',
  ]);
  const [combatStyle, setCombatStyle] = useState<CombatStyleKey>('Melee');
  const [appearance, setAppearance] = useState<CharacterAppearanceInput>({
    hair: 'short_1',
    eyes: '1',
    eyebrow: 'default',
    scar: null,
    face_cosmetic: 'empty',
    head_cosmetic: 'empty',
    skin_color: '#ebbba4',
    eye_color: '#3f85e8',
    hair_color: '#33160d',
  });
  const [previewFailed, setPreviewFailed] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [upgrading, setUpgrading] = useState(false);

  useEffect(() => {
    gameApi
      .getCreationOptions()
      .then((res) => {
        setOptions(res);
        setAppearance((prev) => ({
          ...prev,
          hair: res.appearance_options.hairs[0] ?? prev.hair,
          eyes: res.appearance_options.eyes[0] ?? prev.eyes,
          eyebrow: res.appearance_options.eyebrows[0] ?? prev.eyebrow,
          skin_color: res.appearance_options.skin_colors[0] ?? prev.skin_color,
          eye_color: res.appearance_options.eye_colors[0] ?? prev.eye_color,
          hair_color: res.appearance_options.hair_colors[0] ?? prev.hair_color,
        }));
      })
      .catch(() => {
        // Fallback options stay active if server options endpoint isn't available yet
      });
  }, []);

  const previewUrl = buildAppearancePreviewUrl(appearance);

  useEffect(() => {
    setPreviewFailed(false);
  }, [previewUrl]);

  function togglePersonality(key: string) {
    if (selectedPersonalities.includes(key)) {
      setSelectedPersonalities((prev) => prev.filter((k) => k !== key));
      return;
    }
    const def = options.personalities.find((p) => p.key === key);
    const hasConflict = selectedPersonalities.some((chosen) => {
      const chosenDef = options.personalities.find((p) => p.key === chosen);
      return (
        def?.exclusive_keys.includes(chosen) || chosenDef?.exclusive_keys.includes(key)
      );
    });
    if (hasConflict || selectedPersonalities.length >= 3) return;
    setSelectedPersonalities((prev) => [...prev, key]);
  }

  function randomizeAppearance() {
    const pick = <T,>(arr: T[], fallback: T): T =>
      arr.length > 0 ? arr[Math.floor(Math.random() * arr.length)] : fallback;
    const opts = options.appearance_options;
    const scarPool = opts.scars.includes('') ? opts.scars : ['', ...opts.scars];
    const scarChoice = pick(scarPool, '');
    setAppearance({
      hair: pick(opts.hairs, 'short_1'),
      eyes: pick(opts.eyes, '1'),
      eyebrow: pick(opts.eyebrows, 'default'),
      scar: scarChoice ? scarChoice : null,
      face_cosmetic: pick(opts.face_cosmetics, 'empty'),
      head_cosmetic: pick(opts.head_cosmetics, 'empty'),
      skin_color: pick(opts.skin_colors, '#ebbba4'),
      eye_color: pick(opts.eye_colors, '#3f85e8'),
      hair_color: pick(opts.hair_colors, '#33160d'),
    });
  }

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    if (name.trim().length < 2 || selectedPersonalities.length !== 3) return;
    setSubmitting(true);
    try {
      const res = await gameApi.createCharacter({
        name: name.trim(),
        personalities: selectedPersonalities,
        combat_style: combatStyle,
        appearance,
      });
      onCreated(res.cockpit, res.message);
    } catch (err) {
      onError(err);
    } finally {
      setSubmitting(false);
    }
  }

  async function handleSpendLineage(upgradeKey: string) {
    setUpgrading(true);
    try {
      await gameApi.upgradeLineage(upgradeKey);
      await onRefreshAccount();
    } catch (err) {
      onError(err);
    } finally {
      setUpgrading(false);
    }
  }

  return (
    <div className="min-h-screen p-4 sm:p-6 max-w-6xl mx-auto space-y-5">
      <header className="stone-frame px-4 py-3 flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="font-pixel text-sm sm:text-base text-amber-200 flex items-center gap-2">
            <UserPlus className="w-5 h-5 text-amber-300" />
            Despertar Sucessor da Linhagem (Geração #{account.generation})
          </h1>
          <p className="text-sm text-[#c7baa0]">
            Conta: <strong>{username}</strong> · Nenhum herói vivo encontrado. Forje seu novo
            aventureiro diretamente na Web!
          </p>
        </div>
        <button
          type="button"
          onClick={() => void onLogout()}
          className="stone-btn px-3 py-1.5 text-xs font-pixel flex items-center gap-1.5"
        >
          <LogOut className="w-3.5 h-3.5" />
          Sair
        </button>
      </header>

      <div className="grid grid-cols-1 lg:grid-cols-[1fr_340px] gap-5">
        <form onSubmit={handleSubmit} className="stone-frame p-4 sm:p-5 space-y-5">
          {/* Name & Combat Style */}
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <div className="space-y-1.5">
              <label className="font-pixel text-xs text-amber-200 block">
                Nome do Herói (2–32 caracteres)
              </label>
              <input
                type="text"
                required
                minLength={2}
                maxLength={32}
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="Ex: Kaelen de Greenagis"
                className="stone-inset w-full px-3 py-2 text-base text-white placeholder-[#7f735e] focus:outline-none"
              />
            </div>

            <div className="space-y-1.5">
              <span className="font-pixel text-xs text-amber-200 block">
                Estilo Inicial de Combate
              </span>
              <div className="grid grid-cols-3 gap-1.5">
                {options.combat_styles.map((st) => (
                  <button
                    key={st.key}
                    type="button"
                    onClick={() => setCombatStyle(st.key)}
                    title={st.description}
                    className={`stone-btn py-2 px-2 text-[10px] font-pixel text-center ${
                      combatStyle === st.key ? 'stone-btn-gold' : ''
                    }`}
                  >
                    <div>{st.emoji}</div>
                    <div className="truncate mt-0.5">{st.display_name}</div>
                  </button>
                ))}
              </div>
            </div>
          </div>

          {/* 3 Personalities */}
          <div className="space-y-2">
            <div className="flex items-center justify-between">
              <span className="font-pixel text-xs text-amber-200">
                Escolha 3 Traços de Personalidade ({selectedPersonalities.length}/3)
              </span>
              <span className="text-xs text-[#a89b82]">
                Traços opostos são mutuamente exclusivos
              </span>
            </div>
            <div className="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-2">
              {options.personalities.map((p) => {
                const selected = selectedPersonalities.includes(p.key);
                const conflict = selectedPersonalities.some((chosen) => {
                  const chosenDef = options.personalities.find((x) => x.key === chosen);
                  return (
                    p.exclusive_keys.includes(chosen) ||
                    chosenDef?.exclusive_keys.includes(p.key)
                  );
                });
                const disabled = !selected && (conflict || selectedPersonalities.length >= 3);
                return (
                  <button
                    key={p.key}
                    type="button"
                    disabled={disabled}
                    onClick={() => togglePersonality(p.key)}
                    className={`stone-btn p-2.5 text-left ${
                      selected ? 'stone-btn-gold ring-1 ring-amber-300/70' : ''
                    }`}
                  >
                    <div className="font-pixel text-[10px] text-amber-200">{p.display_name}</div>
                    <div className="text-xs text-[#d6c9b0] leading-snug mt-0.5">
                      {p.description}
                    </div>
                    <div className="text-[11px] text-sky-300 mt-1">
                      Skill inicial: {p.initial_skill}
                    </div>
                  </button>
                );
              })}
            </div>
          </div>

          {/* Appearance Customizer */}
          <div className="stone-inset p-3.5 space-y-3">
            <div className="flex items-center justify-between">
              <span className="font-pixel text-xs text-amber-200">
                Aparência em Pixel-Art
              </span>
              <button
                type="button"
                onClick={randomizeAppearance}
                className="stone-btn px-2.5 py-1 text-[10px] font-pixel flex items-center gap-1"
              >
                <Dices className="w-3.5 h-3.5 text-amber-300" />
                Aleatorizar
              </button>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-[150px_1fr] gap-4 items-center">
              <div className="slot-cell w-36 h-36 mx-auto flex items-center justify-center overflow-hidden">
                {!previewFailed ? (
                  <img
                    src={previewUrl}
                    alt="Prévia do personagem"
                    onError={() => setPreviewFailed(true)}
                    className="w-full h-full object-contain pixelated"
                  />
                ) : (
                  <div className="flex flex-col items-center gap-1 text-center p-2">
                    <PixelIcon kind="helmet" size={48} />
                    <span className="text-xs text-[#a89b82]">Prévia ao vivo</span>
                  </div>
                )}
              </div>

              <div className="grid grid-cols-2 sm:grid-cols-3 gap-2.5 text-xs">
                <label className="space-y-1">
                  <span className="text-[#c7baa0]">Cabelo</span>
                  <select
                    value={appearance.hair}
                    onChange={(e) =>
                      setAppearance((a) => ({ ...a, hair: e.target.value }))
                    }
                    className="stone-inset w-full px-2 py-1 text-white"
                  >
                    {options.appearance_options.hairs.map((h) => (
                      <option key={h} value={h}>
                        {h}
                      </option>
                    ))}
                  </select>
                </label>

                <label className="space-y-1">
                  <span className="text-[#c7baa0]">Olhos</span>
                  <select
                    value={appearance.eyes}
                    onChange={(e) =>
                      setAppearance((a) => ({ ...a, eyes: e.target.value }))
                    }
                    className="stone-inset w-full px-2 py-1 text-white"
                  >
                    {options.appearance_options.eyes.map((o) => (
                      <option key={o} value={o}>
                        Olhos {o}
                      </option>
                    ))}
                  </select>
                </label>

                <label className="space-y-1">
                  <span className="text-[#c7baa0]">Sobrancelha</span>
                  <select
                    value={appearance.eyebrow}
                    onChange={(e) =>
                      setAppearance((a) => ({ ...a, eyebrow: e.target.value }))
                    }
                    className="stone-inset w-full px-2 py-1 text-white"
                  >
                    {options.appearance_options.eyebrows.map((eb) => (
                      <option key={eb} value={eb}>
                        {eb}
                      </option>
                    ))}
                  </select>
                </label>

                <label className="space-y-1">
                  <span className="text-[#c7baa0]">Cicatriz</span>
                  <select
                    value={appearance.scar ?? ''}
                    onChange={(e) =>
                      setAppearance((a) => ({
                        ...a,
                        scar: e.target.value ? e.target.value : null,
                      }))
                    }
                    className="stone-inset w-full px-2 py-1 text-white"
                  >
                    <option value="">Nenhuma</option>
                    {options.appearance_options.scars
                      .filter((sc) => sc !== '')
                      .map((sc) => (
                        <option key={sc} value={sc}>
                          {sc}
                        </option>
                      ))}
                  </select>
                </label>

                <label className="space-y-1">
                  <span className="text-[#c7baa0]">Rosto</span>
                  <select
                    value={appearance.face_cosmetic}
                    onChange={(e) =>
                      setAppearance((a) => ({ ...a, face_cosmetic: e.target.value }))
                    }
                    className="stone-inset w-full px-2 py-1 text-white"
                  >
                    {options.appearance_options.face_cosmetics.map((fc) => (
                      <option key={fc} value={fc}>
                        {fc}
                      </option>
                    ))}
                  </select>
                </label>

                <label className="space-y-1">
                  <span className="text-[#c7baa0]">Chapéu</span>
                  <select
                    value={appearance.head_cosmetic}
                    onChange={(e) =>
                      setAppearance((a) => ({ ...a, head_cosmetic: e.target.value }))
                    }
                    className="stone-inset w-full px-2 py-1 text-white"
                  >
                    {options.appearance_options.head_cosmetics.map((hc) => (
                      <option key={hc} value={hc}>
                        {hc}
                      </option>
                    ))}
                  </select>
                </label>

                {/* Color Swatches */}
                <div className="space-y-1">
                  <span className="text-[#c7baa0]">Pele</span>
                  <div className="flex flex-wrap gap-1">
                    {options.appearance_options.skin_colors.map((c) => (
                      <button
                        key={c}
                        type="button"
                        onClick={() => setAppearance((a) => ({ ...a, skin_color: c }))}
                        className={`w-5 h-5 border cursor-pointer ${
                          appearance.skin_color === c
                            ? 'border-amber-300 ring-1 ring-amber-300'
                            : 'border-black'
                        }`}
                        style={{ backgroundColor: c }}
                        aria-label={`Cor de pele ${c}`}
                      />
                    ))}
                  </div>
                </div>

                <div className="space-y-1">
                  <span className="text-[#c7baa0]">Cor dos Olhos</span>
                  <div className="flex flex-wrap gap-1">
                    {options.appearance_options.eye_colors.map((c) => (
                      <button
                        key={c}
                        type="button"
                        onClick={() => setAppearance((a) => ({ ...a, eye_color: c }))}
                        className={`w-5 h-5 border cursor-pointer ${
                          appearance.eye_color === c
                            ? 'border-amber-300 ring-1 ring-amber-300'
                            : 'border-black'
                        }`}
                        style={{ backgroundColor: c }}
                        aria-label={`Cor dos olhos ${c}`}
                      />
                    ))}
                  </div>
                </div>

                <div className="space-y-1">
                  <span className="text-[#c7baa0]">Cor do Cabelo</span>
                  <div className="flex flex-wrap gap-1">
                    {options.appearance_options.hair_colors.map((c) => (
                      <button
                        key={c}
                        type="button"
                        onClick={() => setAppearance((a) => ({ ...a, hair_color: c }))}
                        className={`w-5 h-5 border cursor-pointer ${
                          appearance.hair_color === c
                            ? 'border-amber-300 ring-1 ring-amber-300'
                            : 'border-black'
                        }`}
                        style={{ backgroundColor: c }}
                        aria-label={`Cor do cabelo ${c}`}
                      />
                    ))}
                  </div>
                </div>
              </div>
            </div>
          </div>

          <button
            type="submit"
            disabled={
              submitting || name.trim().length < 2 || selectedPersonalities.length !== 3
            }
            className="stone-btn stone-btn-gold w-full py-3 text-xs font-pixel flex items-center justify-center gap-2"
          >
            <Swords className="w-4 h-4" />
            {submitting ? 'Forjando Aventureiro...' : 'Iniciar Jornada em Greenagis'}
          </button>
        </form>

        {/* Lineage Inheritance Card */}
        <aside className="stone-frame p-4 space-y-4">
          <div className="flex items-center justify-between">
            <h2 className="font-pixel text-xs text-purple-200 flex items-center gap-1.5">
              <Sparkles className="w-4 h-4 text-purple-300" />
              Herança da Linhagem
            </h2>
            <span className="font-pixel text-xs text-amber-300">
              {account.lineage_points} pts
            </span>
          </div>

          <div className="stone-inset p-3 space-y-1.5 text-sm text-[#d6c9b0]">
            <div>
              Geração: <strong className="text-white">#{account.generation}</strong>
            </div>
            <div>
              Orbs Iniciais: <strong className="text-amber-300">+{account.starting_orbs} ◎</strong>
            </div>
            <div>
              Teto Offline: <strong className="text-emerald-300">{account.offline_cap_hours}h</strong>
            </div>
            <div>
              Bônus XP Global:{' '}
              <strong className="text-sky-300">
                +{(account.xp_multiplier_bonus * 100).toFixed(0)}%
              </strong>
            </div>
            <div>
              Relíquias no Cofre:{' '}
              <strong className="text-amber-200">
                {account.relic_vault.length}/{account.max_relic_vault_slots}
              </strong>
            </div>
            {account.unlocked_endings && account.unlocked_endings.length > 0 && (
              <div className="text-purple-300">
                Finais Conquistados: {account.unlocked_endings.length}/5
              </div>
            )}
          </div>

          <div className="space-y-2">
            <div className="font-pixel text-[10px] text-amber-200">
              Upgrades Permanentes Pré-Jornada
            </div>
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
                    <div className="text-xs font-semibold text-white">
                      {up.emoji} {up.display_name} ({up.current_rank}/{up.max_rank})
                    </div>
                    <div className="text-[11px] text-[#a89b82]">{up.description}</div>
                  </div>
                  <button
                    type="button"
                    disabled={upgrading || maxed || !affordable}
                    onClick={() => void handleSpendLineage(up.key)}
                    className="stone-btn stone-btn-ether px-2 py-1 text-[10px] font-pixel shrink-0"
                  >
                    {maxed ? 'Máx' : `${up.next_cost} pts`}
                  </button>
                </div>
              );
            })}
          </div>
        </aside>
      </div>
    </div>
  );
}
