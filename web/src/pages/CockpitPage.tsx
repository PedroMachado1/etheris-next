import { useState } from 'react';
import { BookOpen, LogOut, Pickaxe, Swords, X } from 'lucide-react';
import { gameApi } from '../api/client';
import type {
  BattleTurnActionPayload,
  CockpitResponse,
  GridMoveCommand,
  PartyRow,
  SessionUser,
} from '../api/types';
import { FirstPersonViewport } from '../components/FirstPersonViewport';
import { InventorySidebar } from '../components/InventorySidebar';
import { ModalFrame } from '../components/ModalFrame';
import { NarrativeLogPanel } from '../components/NarrativeLogPanel';
import { NavigationControls } from '../components/NavigationControls';
import { ParchmentMinimap } from '../components/ParchmentMinimap';
import { PartyGridPanel } from '../components/PartyGridPanel';
import type { SyncTransportStatus } from '../hooks/useCockpitSync';
import { CityAndTrainingModal } from '../modals/CityAndTrainingModal';
import { IdleEquipmentModal } from '../modals/IdleEquipmentModal';
import { JournalModal } from '../modals/JournalModal';
import { PartyModal } from '../modals/PartyModal';
import { SocialPvpModal } from '../modals/SocialPvpModal';
import { WorldMapModal } from '../modals/WorldMapModal';

interface CockpitPageProps {
  user: SessionUser | null;
  cockpit: CockpitResponse;
  syncStatus: SyncTransportStatus;
  notice: { kind: 'ok' | 'err' | 'conflict'; text: string } | null;
  onDismissNotice: () => void;
  onNotify: (msg: string) => void;
  onError: (err: unknown) => void;
  onCockpitUpdate: (cockpit: CockpitResponse, message?: string) => void;
  onSyncNow: () => Promise<unknown>;
  onLogout: () => Promise<void>;
}

type ActiveModal =
  | null
  | { kind: 'world'; tab: 'map' | 'dungeons' }
  | { kind: 'party' }
  | { kind: 'journal' }
  | { kind: 'city' }
  | { kind: 'idleEquipment'; tab: 'idle' | 'equipment' | 'slayer' | 'autofarm' }
  | { kind: 'socialPvp' }
  | { kind: 'lore'; title: string; pages: { title: string; content: string }[] };

export function CockpitPage({
  user,
  cockpit,
  syncStatus,
  notice,
  onDismissNotice,
  onNotify,
  onError,
  onCockpitUpdate,
  onSyncNow,
  onLogout,
}: CockpitPageProps) {
  const [activeModal, setActiveModal] = useState<ActiveModal>(null);
  const [selectedActorId, setSelectedActorId] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const character = cockpit.character!;
  const battle = cockpit.battle;
  const inBattle = Boolean(
    battle &&
      (battle.status === 'Ongoing' || battle.status === 'AwaitingRiskLifeChoice'),
  );

  async function runCockpitAction(
    fn: () => Promise<{ message?: string; cockpit: CockpitResponse }>,
  ) {
    setBusy(true);
    try {
      const res = await fn();
      onCockpitUpdate(res.cockpit, res.message);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleEquipItem(queryKey: string) {
    setBusy(true);
    try {
      const res = await gameApi.equipItem(queryKey);
      onNotify(`Equipado em ${res.slot}: ${res.equipped_label}.`);
      await onSyncNow();
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleUseItem(itemId: string) {
    if (inBattle && battle) {
      const actor =
        battle.allies.find((a) => a.id === selectedActorId && a.status === 'Ready') ??
        battle.allies.find((a) => a.status === 'Ready');
      if (actor) {
        await handleBattleAction({
          type: 'UseItem',
          actor_id: actor.id,
          item_id: itemId,
          target_id: actor.id,
        });
        return;
      }
    }
    await runCockpitAction(() => gameApi.useInventoryItem(itemId, 1));
  }

  async function handleReadLore(itemId: string) {
    setBusy(true);
    try {
      const res = await gameApi.readLoreItem(itemId);
      onCockpitUpdate(res.cockpit, res.message);
      setActiveModal({ kind: 'lore', title: res.title, pages: res.pages });
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleAllocateBattleItem(itemId: string) {
    await runCockpitAction(() => gameApi.allocateItem(itemId, 1));
  }

  async function handleMove(command: GridMoveCommand) {
    await runCockpitAction(() => gameApi.moveGrid(command));
  }

  async function handleBattleAction(action: BattleTurnActionPayload) {
    await runCockpitAction(() => gameApi.battleAction(action));
  }

  async function handleQuickAttack(actorId: string) {
    if (!battle || battle.status !== 'Ongoing') return;
    const target = battle.enemies.find((e) => e.vitality.value > 0 && e.status !== 'Dead');
    if (!target) return;
    await handleBattleAction({
      type: 'BasicAttack',
      actor_id: actorId,
      target_id: target.id,
    });
  }

  async function handleQuickSkill(actorId: string, skillId: string) {
    if (!battle || battle.status !== 'Ongoing') return;
    const target = battle.enemies.find((e) => e.vitality.value > 0 && e.status !== 'Dead');
    if (!target) return;
    await handleBattleAction({
      type: 'UseSkill',
      actor_id: actorId,
      skill_id: skillId,
      target_id: target.id,
    });
  }

  async function handleSwapRow(memberId: string, nextRow: PartyRow) {
    if (inBattle) {
      await handleBattleAction({ type: 'SwapRow', actor_id: memberId });
      return;
    }
    setBusy(true);
    try {
      const res = await gameApi.swapPartySlot({ member_id: memberId, row: nextRow });
      onCockpitUpdate(res.cockpit, res.message);
    } catch (err) {
      onError(err);
    } finally {
      setBusy(false);
    }
  }

  const combinedLog = cockpit.narrative_log;

  return (
    <div className="min-h-screen flex flex-col max-w-[1520px] mx-auto px-2 sm:px-3 py-2 gap-2">
      {/* Slim Stone HUD Header */}
      <header className="stone-frame px-3 py-2 flex flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap items-center gap-2 sm:gap-3 min-w-0">
          <span className="font-pixel text-xs sm:text-sm text-amber-300 tracking-wide">
            ETHERIS REVOLUTION
          </span>
          <span className="stone-inset px-2 py-0.5 text-sm font-semibold text-white">
            {character.name}{' '}
            <span className="text-amber-300 text-xs">Gen #{character.generation}</span>
          </span>
          <span className="text-sm text-[#d4c7ae]">
            {character.region_name} ({character.biome_name}) · PL{' '}
            <strong className="text-sky-300">{character.pl.toLocaleString('pt-BR')}</strong>
          </span>

          {character.has_active_idle && (
            <button
              type="button"
              onClick={() => setActiveModal({ kind: 'idleEquipment', tab: 'idle' })}
              className="stone-btn stone-btn-emerald px-2 py-0.5 text-[10px] font-pixel inline-flex items-center gap-1"
            >
              <Pickaxe className="w-3 h-3" />
              Idle
            </button>
          )}
          {character.has_active_autofarm && (
            <button
              type="button"
              onClick={() => setActiveModal({ kind: 'idleEquipment', tab: 'autofarm' })}
              className="stone-btn stone-btn-gold px-2 py-0.5 text-[10px] font-pixel inline-flex items-center gap-1"
            >
              <Swords className="w-3 h-3" />
              Auto-Farm
            </button>
          )}
          {cockpit.slayer_summary?.active_contract && (
            <button
              type="button"
              onClick={() => setActiveModal({ kind: 'idleEquipment', tab: 'slayer' })}
              className="stone-btn stone-btn-crimson px-2 py-0.5 text-[10px] font-pixel"
            >
              Slayer: {cockpit.slayer_summary.active_contract.progress}/
              {cockpit.slayer_summary.active_contract.required_kills}
            </button>
          )}
        </div>

        <div className="flex items-center gap-2">
          {user?.avatar_url && (
            <img
              src={user.avatar_url}
              alt={user.username}
              className="w-6 h-6 border border-amber-700/60"
            />
          )}
          <span className="text-sm text-[#d4c7ae] hidden sm:inline">{user?.username}</span>
          <button
            type="button"
            onClick={() => void onLogout()}
            className="stone-btn px-2.5 py-1 text-[10px] font-pixel inline-flex items-center gap-1"
          >
            <LogOut className="w-3 h-3" />
            Sair
          </button>
        </div>
      </header>

      {/* Notice / CAS Conflict Banner */}
      {notice && (
        <div
          className={`stone-frame px-3 py-2 flex items-center justify-between gap-3 text-sm ${
            notice.kind === 'ok'
              ? 'border-emerald-700 text-emerald-200'
              : notice.kind === 'conflict'
                ? 'border-amber-600 text-amber-200'
                : 'border-rose-700 text-rose-200'
          }`}
        >
          <span>{notice.text}</span>
          <button
            type="button"
            onClick={onDismissNotice}
            className="stone-btn px-2 py-0.5 text-xs"
            aria-label="Dispensar aviso"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
      )}

      {/* 3-Column Underkeep Cockpit */}
      <main className="grid grid-cols-1 lg:grid-cols-12 gap-2.5 flex-1 items-stretch">
        {/* Left Column: Inventory + Parchment Minimap */}
        <div className="lg:col-span-3 flex flex-col gap-2.5">
          <div className="flex-1">
            <InventorySidebar
              items={cockpit.inventory}
              inBattle={inBattle}
              busy={busy}
              onEquipItem={handleEquipItem}
              onUseItem={handleUseItem}
              onReadLore={handleReadLore}
              onAllocateBattleItem={handleAllocateBattleItem}
              onOpenEquipmentModal={() =>
                setActiveModal({ kind: 'idleEquipment', tab: 'equipment' })
              }
            />
          </div>
          <ParchmentMinimap
            grid={cockpit.grid}
            regionName={character.region_name}
            onOpenWorldMap={() => setActiveModal({ kind: 'world', tab: 'map' })}
            onOpenDungeons={() => setActiveModal({ kind: 'world', tab: 'dungeons' })}
          />
        </div>

        {/* Center Column: 16:10 First-Person Viewport + Narrative Log */}
        <div className="lg:col-span-6 flex flex-col gap-2.5">
          <FirstPersonViewport
            sceneKey={character.scene_asset_key}
            regionName={character.region_name}
            grid={cockpit.grid}
            battle={battle}
            battleInventory={cockpit.battle_inventory}
            selectedActorId={selectedActorId}
            busy={busy}
            onSelectActor={setSelectedActorId}
            onBattleAction={handleBattleAction}
            onStartWildBattle={() => runCockpitAction(() => gameApi.startBattle())}
            onGridInteract={() => runCockpitAction(() => gameApi.interactGrid())}
            onDialogueChoice={(choiceId) =>
              runCockpitAction(() => gameApi.chooseDialogue(choiceId))
            }
            onSyncAfterBattleEnd={onSyncNow}
          />
          <NarrativeLogPanel
            entries={combinedLog}
            orbs={character.orbs}
            provisions={character.provisions}
            actionPoints={character.action_points}
            maxActionPoints={character.max_action_points}
            syncStatus={syncStatus}
            onSyncNow={() => void onSyncNow()}
            onOpenWorldMap={() => setActiveModal({ kind: 'world', tab: 'map' })}
            onOpenParty={() => setActiveModal({ kind: 'party' })}
            onOpenCityTraining={() => setActiveModal({ kind: 'city' })}
            onOpenIdleEquipment={() =>
              setActiveModal({ kind: 'idleEquipment', tab: 'equipment' })
            }
            onOpenSocialPvp={() => setActiveModal({ kind: 'socialPvp' })}
          />
        </div>

        {/* Right Column: 2x2 Party Grid + D-Pad & 4 Utility Buttons */}
        <div className="lg:col-span-3 flex flex-col justify-between gap-2.5">
          <PartyGridPanel
            party={cockpit.party}
            battleAllies={battle?.allies ?? null}
            characterVersion={character.version}
            inBattle={inBattle}
            selectedActorId={selectedActorId}
            busy={busy}
            onSelectActor={setSelectedActorId}
            onQuickAttack={handleQuickAttack}
            onQuickSkill={handleQuickSkill}
            onSwapRow={handleSwapRow}
            onOpenPartyModal={() => setActiveModal({ kind: 'party' })}
          />
          <NavigationControls
            disabled={busy}
            inBattle={inBattle}
            hasActiveModal={activeModal !== null}
            canClaimDaily={cockpit.can_claim_daily}
            onMove={handleMove}
            onWait={() => runCockpitAction(() => gameApi.waitGrid())}
            onRest={() => runCockpitAction(() => gameApi.rest())}
            onMeditate={() => runCockpitAction(() => gameApi.meditate())}
            onCamp={() => runCockpitAction(() => gameApi.campGrid())}
            onOpenJournal={() => setActiveModal({ kind: 'journal' })}
            onOpenWorldMap={() => setActiveModal({ kind: 'world', tab: 'map' })}
            onOpenCityTraining={() => setActiveModal({ kind: 'city' })}
            onOpenIdleEquipment={() =>
              setActiveModal({ kind: 'idleEquipment', tab: 'equipment' })
            }
            onOpenSocialPvp={() => setActiveModal({ kind: 'socialPvp' })}
          />
        </div>
      </main>

      {/* Modals */}
      {activeModal?.kind === 'world' && (
        <WorldMapModal
          initialTab={activeModal.tab}
          inBattle={inBattle}
          onClose={() => setActiveModal(null)}
          onCockpitRefresh={onCockpitUpdate}
          onError={onError}
        />
      )}

      {activeModal?.kind === 'party' && (
        <PartyModal
          characterVersion={character.version}
          inBattle={inBattle}
          onClose={() => setActiveModal(null)}
          onCockpitRefresh={onCockpitUpdate}
          onError={onError}
        />
      )}

      {activeModal?.kind === 'journal' && (
        <JournalModal
          onClose={() => setActiveModal(null)}
          onCockpitRefresh={onCockpitUpdate}
          onError={onError}
        />
      )}

      {activeModal?.kind === 'city' && (
        <CityAndTrainingModal
          cockpit={cockpit}
          inBattle={inBattle}
          onClose={() => setActiveModal(null)}
          onCockpitRefresh={onCockpitUpdate}
          onError={onError}
        />
      )}

      {activeModal?.kind === 'idleEquipment' && (
        <IdleEquipmentModal
          account={cockpit.account}
          character={character}
          initialTab={activeModal.tab}
          onClose={() => setActiveModal(null)}
          onRefreshCockpit={onSyncNow}
          onNotify={onNotify}
          onError={onError}
        />
      )}

      {activeModal?.kind === 'socialPvp' && (
        <SocialPvpModal
          account={cockpit.account}
          inventory={cockpit.inventory}
          orbs={character.orbs}
          onClose={() => setActiveModal(null)}
          onCockpitRefresh={onCockpitUpdate}
          onRefreshCockpitOnly={onSyncNow}
          onNotify={onNotify}
          onError={onError}
        />
      )}

      {activeModal?.kind === 'lore' && (
        <ModalFrame
          title={activeModal.title}
          subtitle="Leitura de Códice"
          icon={<BookOpen className="w-5 h-5" />}
          onClose={() => setActiveModal(null)}
          maxWidthClass="max-w-2xl"
        >
          <div className="space-y-3">
            {activeModal.pages.map((p, idx) => (
              <div key={idx} className="stone-inset p-3 space-y-1">
                <div className="font-pixel text-xs text-amber-200">{p.title}</div>
                <p className="text-base text-[#efe4cc] whitespace-pre-line">{p.content}</p>
              </div>
            ))}
          </div>
        </ModalFrame>
      )}
    </div>
  );
}
