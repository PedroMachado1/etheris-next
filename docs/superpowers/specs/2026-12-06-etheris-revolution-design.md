# Documento de Design — Etheris Revolution

**Data:** 2026-12-06  
**Repositório:** `etheris-next` (`/home/ubuntu/etheris-next`)  
**Status:** Especificação Consolidada

---

## 1. Visão & Pilares da Expansão

A fase **Etheris Revolution** expande o RPG **Etheris Next** mantendo a separação estrita do núcleo puro `etheris_core` (zero dependências de `twilight-*`, `etheris_discord`, `etheris_framework` ou `etheris_data`) e transformando a exploração, o combate e a interface Web em uma experiência tática de dungeon crawler em grupo inspirada em **Underkeep**, totalmente sincronizada em tempo real com o bot do Discord via MongoDB CAS.

---

## 2. Sistema de Grupo (Party de até 4), Formação & Combos (`etheris_core::party`)

### Composição do Grupo (`MAX_PARTY_SIZE = 4`)
- **Slot 0 — Herói (`PartyMemberOrigin::Hero`):** personagem mortal ativo (`CharacterModel`). Não pode ser removido do grupo.
- **Companheiros Recrutáveis (`PartyMemberOrigin::Companion`, 8 no total em `ALL_COMPANIONS`):**
  1. `lyra_vanguard` — Lyra, a Vanguarda de Bronze (`Melee`, `Frontline`, `Greenagis`)
  2. `kaelen_stalker` — Kaelen, o Espreitador das Sombras (`Ranged`, `Backline`, `Gloomwood`)
  3. `yvesa_arcanist` — Yvesa, a Arcanista do Éter (`Ether`, `Backline`, `Ethergrove`)
  4. `drson_breaker` — Dr. Son, o Quebra-Escudos (`Melee`, `Frontline`, `Wornpeaks`)
  5. `mirela_herbalist` — Mirela, a Herborista Errante (`Ether`, `Backline`, `Emerelis`)
  6. `tharek_nomad` — Tharek, o Nômade das Dunas (`Ranged`, `Backline`, `Sunreach`)
  7. `seraphina_knight` — Seraphina, Cavaleira da Ordem (`Melee`, `Frontline`, `SwordTown`)
  8. `nyx_apostate` — Nyx, a Apóstata do Véu (`Ether`, `Backline`, `Icefields`)
- **Ecos de Linhagem (`PartyMemberOrigin::LineageEcho`):** invocações construídas por `build_echo_member_from_fallen` a partir de `FallenCharacterSummary` preservados na `AccountState` (incluindo `style`, `skills` e `appearance_summary` com `#[serde(default)]`).

### Formação Frontline vs. Backline (`PartyRow`, `FormationModifiers`)
- **Linha de Frente (`Frontline`):**
  - `+15%` dano `Melee`;
  - `+15%` mitigação física recebida;
  - Peso de agro `3` (atrai a maior parte dos golpes inimigos).
- **Retaguarda (`Backline`):**
  - `+15%` dano `Ranged` e `Ether`;
  - `-25%` dano `Melee` (penalidade de alcance);
  - `+25%` proteção contra golpes corpo-a-corpo enquanto houver pelo menos 1 aliado ativo na Linha de Frente;
  - Peso de agro `1`.

### Combos Sincronizados de Grupo (`PartyComboKind` + `detect_party_combo`)
- `BarrierShatter` (**Quebra-Barreira Sincronizada**): Frontline + Retaguarda (`Ranged`/`Ether`) atacando inimigo com Barreira (`+40%` dano em Barreira, `+15%` dano direto).
- `SynchronizedFlank` (**Flanqueio Sincronizado**): pressão cruzada `Melee` + `Ranged` ou Frontline + Backline (`+22%` dano).
- `EtherealResonance` (**Ressonância Etérea**): 2+ conjuradores `Ether` ativos (`+20%` dano, `+10` Éter restaurado ao grupo).
- `LivingBulwark` (**Baluarte Vivo**): 2+ defensores na Frontline em postura de guarda (`+8%` cura de Resistência no grupo).
- `CoordinatedExecution` (**Execução Coordenada**): 3+ membros prontos contra alvo com `<= 40%` de vida total (`+30%` dano de execução).

---

## 3. Permadeath Roguelite do Herói vs. Incapacitação de Companheiros (`etheris_core::battle_session`)

- **Saúde Dual do Herói (Resistência -> Vitalidade):**
  - Dano atinge `Barreira`, depois `Resistência` e o excedente atinge `Vitalidade`.
  - Quando a `Resistência` do Herói chega a `0` com `Vitalidade > 0` (pela primeira vez no combate), o motor pausa em `BattleSessionStatus::AwaitingRiskLifeChoice`, permitindo escolher entre **Arriscar Vida** (`AcceptRiskLife`, `+15%` ATK e `+20` Éter) ou **Recuar** (`RefuseRiskLifeFlee`).
  - Se a `Vitalidade` do Herói zerar em batalha com `has_consequences = true`, ocorre **Permadeath** (`BattleSessionStatus::DefeatHeroPermadeath`), registrando `FallenCharacterSummary` de forma idempotente em `AccountState` e incrementando `generation`.
- **Incapacitação de Companheiros e Ecos:**
  - Companheiros e Ecos de Linhagem nunca sofrem permadeath: ao zerarem vida em combate passam para `PartyMemberStatus::Incapacitated` (`revive_incapacitated_members` os restaura em Fogueiras, Cidades ou via consumíveis como `cure_tonic` e `party_elixir`).
- **Resolvedor Puro por Turno (`resolve_battle_turn`):**
  - Gerencia `ActiveBattleSession`, `BattleSessionKind` (`WildEncounter`, `DungeonWave`, `BossFight`, `PvpDuel`), triângulo de estilos (`Melee > Ranged > Ether > Melee`), Anomalias, Bênçãos de Éter, Sobrecarga (`0..500%`), Postura/Equilíbrio (`ComposureState`), 6 status (`Burn`, `Poison`, `Bleed`, `Freeze`, `Stun`, `Paralyze`), dicas de intenção da IA inimiga (`EnemyIntentKind`) e `CombatLogLine` tipado (`Damage`, `Heal`, `Status`, `Combo`, `Xp`, `Loot`, `Quest`, `Dialogue`, `System`).

---

## 4. Mapa de 18 Regiões & Grid Exploratório em Primeira Pessoa (`etheris_core::world`, `etheris_core::grid_map`)

### Expansão do Mundo (15 -> 18 Regiões em Grid `5x4`)
- Novos biomas em `BiomeKind`: `Citadel` (`Cidadela`, `🏛️`) e `Rift` (`Fenda Etérea`, `🌀`).
- Novas regiões em `RegionId`:
  - `AmeliaCitadel` ("Cidadela de Amelia", `Citadel`, coords `(0, 3)`, PL recomendado `650`, cena `"citadel"`), ligada ao sul de `Wornpeaks`.
  - `PrimordialRift` ("Fenda Primordial", `Rift`, coords `(2, 3)`, PL recomendado `900`, cena `"dungeon_rift"`), ponte entre `AmeliaCitadel` e `AbnegationVeil`.
  - `AbnegationVeil` ("Véu da Abnegação", `Rift`, coords `(4, 3)`, PL recomendado `780`, cena `"dungeon_rift"`), ligada ao sul de `Icefields`.
- Atualização exaustiva de nós endgame de coleta em `professions.rs` (`mine_citadel_relics`, `mine_rift_essence`, `chop_citadel_timber`, `fish_rift_leviathan`, `herb_veil_bloom`, `hunt_veil_prowler`), alvos Elite em `slayer.rs` e escalonamento em `balance_sim.rs`.

### Grid em Primeira Pessoa (`ActiveGridSession`, `build_region_grid`, `build_dungeon_grid`)
- Todas as **18 regiões** possuem plantas `9x9` totalmente conectadas; as **7 dungeons** possuem plantas `9x9` (Tiers 1–3) ou `11x11` (Tiers 4–7), com conectividade garantida por busca em largura (BFS).
- Suporte a `CardinalDirection` (`North`, `East`, `South`, `West`), `GridMoveCommand` (`Forward`, `Backward`, `StrafeLeft`, `StrafeRight`, `TurnLeft`, `TurnRight`), névoa de guerra (`discovered_tiles`), fatias de corredor em primeira pessoa (`first_person_corridor_slices`), minimapa ASCII (`render_ascii_minimap`) e POIs interativos (`Chest`, `Campfire`, `Trap`, `Npc` com diálogos ramificados de facção via `resolve_dialogue_choice`, `Encounter`, `DungeonEntrance`, `BossLair`, `Exit`).

---

## 5. Narrativa Sandbox: 4 Facções, 8 Bosses & 5 Finais Livres (`etheris_core::factions`, `dungeons`, `quests`, `bestiary`, `equipment`)

- **4 Facções (`FactionId`):**
  1. `MetrolisOrder` (Ordem de Metrolis — rival de `Shredders`)
  2. `Shredders` (Os Retalhadores — rival de `MetrolisOrder`)
  3. `EtherGuardians` (Guardiões do Éter — rival de `AbnegationCult`)
  4. `AbnegationCult` (Culto da Abnegação — rival de `EtherGuardians`)
  - Ranques `Hostile -> Unfriendly -> Neutral -> Friendly -> Allied -> Exalted` em `AccountFactions` (`#[serde(default)]` em `AccountState`), controlando descontos comerciais (`0.75x..1.35x`), desbloqueio de companheiros e elegibilidade de finais.
- **8 Bosses & 7 Dungeons:**
  - Adição de `"amelia_echo"` (`Coroa Partida de Amelia`, `Head`, `Mythic`, Dungeon Tier 6 `amelia_shattered_citadel`, PL `680`, barreira `1400`) e `"yiuricat"` (`Manto da Abnegação`, `Chest`, `Mythic`, Dungeon Tier 7 `abnegation_altar`, PL `820`, barreira `1850`).
  - 5 novas entradas de Lore (`amelia_chronicle`, `yiuricat_awakening`, `metrolis_order_charter`, `ether_guardians_codex`, `primordial_rift_log`) e 5 novas Quests formais (`metrolis_order_vigil`, `ether_guardians_attunement`, `boss_amelia_citadel`, `boss_yiuricat_abnegation`, `primordial_rift_convergence`), totalizando 14 quests e 14 códices únicos.
- **5 Finais Livres (`EndingId`):** `BalanceKeeper`, `ShadowEmpire`, `EtherealAscension`, `AgeOfAbnegation`, `LineageSovereignty` — registrados permanentemente em `AccountState.unlocked_endings` com bônus acumulativos de Linhagem (`compute_ending_lineage_bonuses`).

---

## 6. Cockpit Web Underkeep & Pacote de Assets Pixel-Art

- **Pacote de Assets (`web/public/assets/` + `manifest.json`):** 12 cenas de perspectiva em primeira pessoa (`plains`, `forest`, `swamp`, `savannah`, `desert`, `mountains`, `tundra`, `ethereal_forest`, `city`, `dungeon_crypt`, `dungeon_rift`, `citadel`), 16 sprites de inimigos/bosses/NPCs e 8 retratos quadrados dos companheiros.
- **Layout Cockpit 3 Colunas (Inspirado em Underkeep):**
  - **Esquerda:** Equipamentos em 8 slots + inventário categorizado (`Weapons`, `Armor`, `Apparel`, `Potions` via `UiInventoryCategory`) e gerenciamento do grupo (`PartyState`).
  - **Centro:** Viewport em primeira pessoa (camada de cena do bioma/corredor + sprite centralizado do inimigo/NPC + indicador de intenção inimiga), barra de grupo com até 4 retratos/status (`Frontline`/`Backline`, Resistência, Vitalidade, Éter) e log tático tipado (`CombatLogLine`).
  - **Direita:** Minimapa com névoa de guerra (`visible_tiles_around`), rosa-dos-ventos/controles direcionais (`W/A/S/D/Q/E`), painel de ações rápidas de combate/exploração, facções e diálogo ramificado.

---

## 7. Sincronização Cruzada MongoDB CAS (Web & Bot Discord)

- Tanto a API HTTP (`etheris_api`) quanto o bot Discord (`main` / `etheris_commands`) operam sobre as mesmas coleções MongoDB (`accounts` e `characters`) em `etheris_database` usando controle de concorrência otimista por campo `version` (`save_checked`).
- Todos os novos campos em structs persistidas (`AccountState.factions`, `AccountState.unlocked_endings`, `FallenCharacterSummary.style`, `skills`, `appearance_summary`, `CharacterModel.party`, `active_grid`, `active_battle`) utilizam `#[serde(default)]` garantindo deserialização limpa de documentos existentes sem necessidade de migração destrutiva.
- Conflitos simultâneos entre Web e Discord retornam `409 Conflict` na API Web ou realizam retry seguro no bot Discord sem perda de estado.
