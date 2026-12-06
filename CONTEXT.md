# CONTEXT.md — Etheris Next (`etheris-next`)

Guia de referência rápida para arquitetura, vocabulário de domínio, comandos e invariantes do projeto.  
**Documento de Design Base:** [2026-12-05-etheris-2-design.md](file:///home/ubuntu/etheris-next/docs/superpowers/specs/2026-12-05-etheris-2-design.md)  
**Design Ops & Rebrand (Frente 1):** [2026-12-05-frente-1-ops-rebrand-design.md](file:///home/ubuntu/etheris-next/docs/superpowers/specs/2026-12-05-frente-1-ops-rebrand-design.md)  
**Design Etheris Revolution:** [2026-12-06-etheris-revolution-design.md](file:///home/ubuntu/etheris-next/docs/superpowers/specs/2026-12-06-etheris-revolution-design.md)

---

## 1. Visão Geral

**Etheris Next** é um RPG tático em português para **Discord** e **Web** escrito em **Rust (Edition 2021)** sobre `twilight-* 0.15.4`, `axum`, `tokio` e `mongodb 2.8`.  
A arquitetura combina combate tático em turnos, exploração dungeon crawler em primeira pessoa inspirada em **Underkeep**, grupo 2×2 (Vanguarda/Retaguarda), permadeath roguelite e sistemas de progressão estilo **Melvor Idle 1 e 2**. O núcleo puro (`etheris_core`) sustenta dois adaptadores paralelos — bot Discord (`main` + `etheris_commands`) e Cockpit Web (`etheris_api` + `web/`) — sincronizados via **MongoDB CAS (`version` / `save_checked`)** e **SSE (`state_update`)**.

---

## 2. Mapa de Crates

| Crate / Diretório | Papel | Fronteira / Regra |
|---|---|---|
| `etheris_core` | Regras puras do Etheris Next (`19` módulos): `account`, `lineage`, `event_log`, `world` (18 regiões em mapa 5×4, 11 biomas), `professions` (9 profissões, 59 ações, curva 1..99), `mastery` (Pool 10/25/50/95%), `idle` (offline determinístico), `equipment` (8 slots, 50 definições, 8 relíquias, refino/encantamento), `combat_v2`, `party` (grupo até 4: Herói + 8 companheiros + Ecos de Linhagem, Vanguarda/Retaguarda, 5 combos), `factions` (4 facções rivais, ranques `Hostile..Exalted`, 5 finais sandbox), `grid_map` (plantas `9×9` para 18 regiões e `9×9`/`11×11` para 7 dungeons, névoa de guerra, corredor em 1ª pessoa, POIs e diálogos ramificados), `battle_session` (sessão compartilhada Web/Bot de Combate 2.0, `AwaitingRiskLifeChoice`, incapacitação vs permadeath), `dungeons` (7 dungeons multi-ondas), `slayer` (24 alvos, 7 itens na loja Slayer), `autofarm`, `quests` (14 quests formais), `bestiary` (14 códices de lore) e `balance_sim` | **100% puro**: nunca depende de `twilight-*`, `etheris_discord`, `etheris_framework` ou `etheris_data` |
| `etheris_common` | Primitivas compartilhadas (`config::RuntimeConfig`, `Color`, `Attribute`, `Probability`, `Pagination`, `Cache`, `calculate_power_level`, `clear_string`) | Sem regras de interface |
| `etheris_data` | Catálogo estático do mundo: 18 `WorldRegion` (grid 5×4 incluindo `AmeliaCitadel`, `PrimordialRift` e `AbnegationVeil`), 11 `RegionKind`, 8 `BossKind`, 43 `SkillKind`, 7 personalidades, receitas, 8 armas legadas, 42 equipamentos empilháveis, `UiInventoryCategory` (`Weapons`, `Armor`, `Apparel`, `Potions`), consumíveis de expedição (`camp_ration`, `cure_tonic`, `party_elixir`), materiais endgame e 33 PNGs de aparência embutidos | Sem I/O |
| `etheris_database` | Persistência MongoDB multi-processo sem cache em memória (`accounts`, `characters`, `cooldowns`, `pvp_challenges` via `pvp_model`), CAS otimista por `version` (`save_checked`), `apply_refill` atômico e serviços transacionais (`idle_service`, `equipment_service`, `combat_v2_service`, `quest_service` e `session_service` compartilhado por Web e Discord) | Depende do core/data, sem `twilight_gateway` |
| `etheris_util` | Composição de retrato pixel-art 512×512 (`rayon` + `cached`), aparência aleatória e fórmulas matemáticas auxiliares | Sem estado global |
| `etheris_rpg` | Engine tática em turnos: `Battle`, `BattleController`, `Fighter`, 3 `Brain`s de IA, 43 skills, Triângulo de Estilos, Barreira, Anomalias, Bênçãos de Éter, ponte `combat::session_bridge` para `ActiveBattleSession`, encontros formais para todos os 8 bosses (incluindo `amelia_echo` e `yiuricat`) e inimigos `endgame` | Engine de batalha/eventos em turnos |
| `etheris_discord` | Builders de embed/botões, parser de `Emoji` e traits sobre Twilight | Adaptador Discord |
| `etheris_framework` | Trait `Command`, `CommandContext`, `OptionHandler`, `Response`, `EtherisClient`, `Watcher` (`twilight-standby`), confirmações e paginação | Deve constar em `[workspace] members` |
| `etheris_macros` | Proc-macros `#[command]` e `#[derive(List)]` | Geração de boilerplate de slash commands |
| `etheris_commands` | Definição e registro de todos os slash commands do Discord (`COMMANDS`), painel compartilhado `battle_session_ui` (PvE/PvP), comandos sincronizados com `session_service` (`/registrar`, `/viajar`, `/explorar`, `/dungeon`, `/caçar`, `/batalhar`, `/descansar`, `/daily`, `/trabalhar`, `/consumir`) e comandos `/grupo`, `/faccoes` e `/finais` | Adaptador Discord; nomes de comandos/opções respeitam limites do Discord (novos estritamente ASCII `a-z0-9_-`) |
| `etheris_api` | API HTTP em `axum` + serviço estático do Cockpit Web (`web/dist`): Discord OAuth2 (cookie HMAC-SHA256), módulos de rota para `cockpit` (incluindo SSE `state_update`), `character`, `grid`, `battle`, `party`, `factions`, `overview`, `idle`, `equipment`, `autofarm`, `bestiary` e `rankings`; usa `save_checked` (CAS -> `409 Conflict` em disputas) | Adaptador HTTP paralelo ao bot; sem `twilight_gateway` |
| `web/` | SPA React + TypeScript + Vite + Tailwind CSS v4 com **Cockpit Web Underkeep** em 3 colunas (equipamentos/inventário/party à esquerda; viewport em 1ª pessoa + combate + log tático ao centro; minimapa com névoa de guerra + D-Pad + facções/diálogos à direita), modais e 36 PNGs pixel-art (`web/public/assets/` + `manifest.json`) | Consome `etheris_api` com sync SSE + polling fallback |
| `main` | Binário do bot: `.env`, `RuntimeConfig`, `tracing`, conexão MongoDB, shard gateway, loop de recarga (15s), shutdown gracioso e despacho de interações | Ponto de entrada do bot Discord |

---

## 3. Vocabulário de Domínio

- **Conta / Linhagem (`AccountModel`):** entidade permanente por `user_id` no MongoDB (coleção `accounts`). Guarda `generation`, `lineage_points`, `lineage_bonuses`, maestria, receitas desbloqueadas, bestiário, quests de mundo, `fallen_characters` (incluindo `style`, `skills` e `appearance_summary` para invocar Ecos), `event_log`, `relic_vault` (até 3 slots), `factions` (reputação/lealdade) e `unlocked_endings`.
- **Personagem (`CharacterModel`):** entidade mortal ativa (coleção `characters`). Armazena atributos, skills, inventário, `provisions`, `party` (`PartyState`), `active_grid` (`ActiveGridSession`) e `active_battle` (`ActiveBattleSession`), todos compatíveis com documentos legados via `#[serde(default)]`.
- **Grupo 2×2 (`PartyState`) & Combos:** até **4 membros** (`MAX_PARTY_SIZE = 4`) entre Herói, **8 Companheiros** recrutáveis e **Ecos de Linhagem**, distribuídos em **Vanguarda (`Frontline`)** e **Retaguarda (`Backline`)**. Ataques combinados disparam os **5 Combos de Grupo** (`BarrierShatter`, `SynchronizedFlank`, `EtherealResonance`, `LivingBulwark`, `CoordinatedExecution`).
- **Permadeath do Herói vs. Incapacitação:** dano atinge `Barreira` -> `Resistência` -> `Vitalidade`. Ao zerar Resistência do Herói pela primeira vez em batalha com Vitalidade positiva, o motor pausa em `AwaitingRiskLifeChoice` (**Arriscar Vida** ou **Recuar**). Zerar Vitalidade em combate com consequências causa Permadeath do Herói; companheiros e Ecos apenas ficam `Incapacitated` e podem ser recuperados em fogueiras, cidades ou consumíveis.
- **Grid Exploratório (`ActiveGridSession`):** mapa tile-based em primeira pessoa (`CardinalDirection`, `forward`/`backward`/`strafe`/`turn`), névoa de guerra (`discovered_tiles`), minimapa ASCII compartilhado entre `/explorar`/`/dungeon` no Discord e Cockpit Web, fogueiras (`camp_grid`), espera (`wait_grid`), encontros e NPCs com diálogo ramificado.
- **Mundo Expandido (18 Regiões, 7 Dungeons, 8 Bosses):** grid **5×4** com 18 regiões (incluindo `AmeliaCitadel`, `PrimordialRift` e `AbnegationVeil`), 11 biomas, 7 dungeons (incluindo `Cidadela Quebrada de Amelia` e `Altar da Abnegação`) e 8 bosses (`Garhyan`, `Agorath`, `Orsinium`, `Ethria`, `Microlorde Diabolius`, `Macrolorde Vastorránt`, `Eco de Amelia` e `Yiuricat, Rainha da Abnegação`).
- **4 Facções & 5 Finais Sandbox:** duas rivalidades (`MetrolisOrder` vs `Shredders` e `EtherGuardians` vs `AbnegationCult`) com ranques `Hostile..Exalted`, descontos comerciais e juramento de lealdade; 5 finais desbloqueáveis (`BalanceKeeper`, `ShadowEmpire`, `EtherealAscension`, `AgeOfAbnegation`, `LineageSovereignty`) com bônus acumulativos na conta.
- **PvP Cruzado (`pvp_challenges`):** desafios e turnos persistidos no MongoDB (`PvpChallengeModel` / `PvpCommands`), permitindo desafiar, aceitar e duelar pelo Discord ou pelo Web com aposta opcional de Orbs.
- **Sincronização Web ↔ Bot (`session_service` + CAS + SSE):** mutações críticas passam por `session_service` usando controle otimista `version` (`save_checked`). Conflitos simultâneos Web/Bot retornam `409 Conflict` na API Web (com refresh automático) ou recarregam o turno/estado mais recente no Discord.
- **9 Profissões, Maestria, Slayer & Auto-Farm:** 59 ações entre 9 profissões, Pool de Maestria (10/25/50/95%), 24 alvos Slayer com 7 itens na loja Slayer, 14 quests formais, 14 códices de lore e Auto-Farm pós-1ª vitória no Bestiário.

---

## 4. Comandos de Build, Teste & Lint

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace
CARGO_TARGET_DIR=target/w-bot cargo test -p etheris_commands
cargo clippy --workspace --all-targets

# Testes de integração contra MongoDB real
MONGO_TEST_URI=mongodb://127.0.0.1:27017 cargo test -p etheris_database --test mongo_integration -- --nocapture
MONGO_TEST_URI=mongodb://127.0.0.1:27017 cargo test -p etheris_api --test api_integration -- --nocapture

# Frontend Web (web/)
pnpm --dir web install && pnpm --dir web run typecheck && pnpm --dir web run build

# Relatório headless de balanceamento
cargo run -p etheris_core --example balance_report
```

---

## 5. Variáveis de Ambiente (`etheris_common::config::RuntimeConfig`)

Veja [`.env.example`](file:///home/ubuntu/etheris-next/.env.example):
- `ETHERIS_DEBUG`: booleano (`false` padrão). Ativa modo debug.
- `DISCORD_TOKEN`: token do bot Discord (obrigatório em release; fallback de `DEBUG_DISCORD_TOKEN` em debug).
- `DEBUG_DISCORD_TOKEN`: token prioritário quando `ETHERIS_DEBUG=true`.
- `DATABASE_URI`: string de conexão MongoDB (obrigatória).
- `DATABASE_NAME`: sobrescreve o nome padrão do banco (`etheris_next_debug` ou `etheris_next_release`).
- `BOT_ID`: ID do bot usado para ignorar composição de avatar do próprio bot (padrão `1195306808860999680`).
- `ADMIN_IDS`: lista opcional de Discord User IDs de administradores separados por vírgula (padrão `283733395165413376`).
- `DEBUG_GUILD_ID`: ID numérico da guilda de debug para registro rápido de comandos quando `ETHERIS_DEBUG=true`.
- `RUST_LOG`: filtro do `tracing-subscriber` (padrão `info` em release, `info,etheris=debug,main=debug` em debug).

---

## 6. Invariantes de Arquitetura

1. **`etheris_core` é 100% puro:** proibido adicionar dependências de Discord/Twilight/HTTP neste crate.
2. **CAS obrigatório em estado compartilhado:** qualquer escrita que possa ocorrer simultaneamente no bot Discord e na API Web deve usar `save_checked` (versionamento otimista por `version`).
3. **Retrocompatibilidade de documentos (`#[serde(default)]`):** novos campos em `AccountState`, `FallenCharacterSummary` e `CharacterModel` devem usar `#[serde(default)]` para deserializar documentos antigos sem perda de dados.
4. **Rankings apenas de vivos:** consultas de ranking filtram sempre `alive: true`.
5. **Morte idempotente:** toda transição para `alive = false` deve registrar a morte na `AccountModel` de forma idempotente (nunca duplicar entrada de `character_id` em `fallen_characters`).
6. **Commit Gate:** não realizar commits ou pushes git sem pedido explícito do usuário.
