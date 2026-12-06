# Etheris Next (`etheris-next`)

**RPG tático em português para Discord e Web** escrito em **Rust (Edition 2021)** + **React/TypeScript**, unindo dungeon crawler em primeira pessoa (**Underkeep Web Cockpit**), grupo tático 2×2, combate em turnos com **Permadeath Roguelite** e progressão contínua inspirada em **Melvor Idle 1 e 2**.  
Bot e Cockpit Web compartilham o mesmo núcleo puro (`etheris_core`) e a mesma camada transacional MongoDB (`etheris_database::session_service`) com concorrência otimista (CAS) e streaming SSE em tempo real.

---

## Principais Recursos

- **Exploração em Primeira Pessoa & Mapa de 18 Regiões (5×4):** todas as **18 regiões** (incluindo `Cidadela de Amelia`, `Fenda Primordial` e `Véu da Abnegação`) e **7 Dungeons** possuem plantas em grid conectadas (`ActiveGridSession`) com minimapa ASCII, névoa de guerra, D-Pad interativo, fogueiras com provisões, encontros e NPCs com diálogos ramificados — mover-se em `/explorar` ou `/dungeon` no Discord atualiza o minimapa na Web e vice-versa.
- **Grupo 2×2, Companheiros, Ecos & 5 Combos (`/grupo`):** monte um grupo de até **4 membros** entre o Herói, **8 Companheiros recrutáveis** e **Ecos de Linhagem** (heróis caídos reanimados via `AccountState`), organizando **Vanguarda (`Frontline`)** e **Retaguarda (`Backline`)** para ativar **5 Combos Sincronizados** (`BarrierShatter`, `SynchronizedFlank`, `EtherealResonance`, `LivingBulwark`, `CoordinatedExecution`).
- **Combate Tático 2.0 Sincronizado (`/batalhar`, `/caçar`, `/dungeon`, `/explorar`):** batalhas PvE e PvP persistidas em MongoDB (`ActiveBattleSession` e `pvp_challenges`) podem ser iniciadas na Web e continuadas turno a turno no Discord (ou o inverso). Conta com saúde dual (**Resistência** com decisão `Arriscar Vida` / `Recuar` vs **Vitalidade** para Permadeath do Herói), incapacitação reversível de companheiros, Triângulo de Estilos (`Melee > Ranged > Ether > Melee`), Barreira, Anomalias, Bênçãos de Éter (`/bencaos`), 43 habilidades e finishers.
- **4 Facções, 8 Bosses, 7 Dungeons & 5 Finais Sandbox (`/faccoes`, `/finais`):** acompanhe reputação nas **4 facções** (`Ordem de Metrolis` vs `Os Retalhadores`; `Guardiões do Éter` vs `Culto da Abnegação`), jure lealdade, enfrente os **8 bosses** (incluindo `Eco de Amelia` na *Cidadela Quebrada de Amelia* e `Yiuricat, Rainha da Abnegação` no *Altar da Abnegação*), complete **14 Quests formais** (`/quests`), colete **14 códices de Lore** (`/bestiario`) e reivindique os **5 Finais Sandbox** com bônus permanentes de Linhagem.
- **Cockpit Web Underkeep (`web/` + `etheris_api`):** interface 3 colunas com inventário categorizado (`Weapons`, `Armor`, `Apparel`, `Potions`), viewport em primeira pessoa com 36 artes pixel-art (`12` cenas, `16` inimigos/NPCs e `8` retratos em `web/public/assets/`), barra 2×2 de grupo, log tático colorido, minimapa com névoa de guerra, criador de personagem com preview ao vivo e sincronização automática via **SSE (`state_update`)** + retry `409 Conflict`.
- **Idle Offline, 9 Profissões, Equipamentos & Slayer:** 9 profissões (`59` ações) ligadas aos 11 biomas, Maestria com Pool (`10/25/50/95%`), **8 slots** de equipamento (`50` definições, forja/refino `+1..+5`/encantamentos), Baú de Relíquias (`3` slots, `8` relíquias), **24 alvos Slayer** (`/slayer`) e **Auto-Farm** seguro (`/autofarm`).
- **Comandos Disponíveis no Discord:** `/registrar`, `/perfil`, `/estatísticas`, `/grupo`, `/faccoes`, `/finais`, `/explorar`, `/dungeon`, `/caçar`, `/batalhar`, `/viajar`, `/descansar`, `/linhagem`, `/reliquias`, `/log`, `/idle`, `/profissoes`, `/maestria`, `/equipamentos`, `/forjar`, `/refinar`, `/equipar`, `/desequipar`, `/bencaos`, `/slayer`, `/autofarm`, `/quests`, `/bestiario`, `/treinar`, `/estudar`, `/meditar`, `/aprender`, `/habilidade`, `/habilidades`, `/inventário`, `/alocar`, `/desalocar`, `/consumir`, `/ler`, `/usar`, `/criar`, `/trabalhar`, `/loja`, `/vender`, `/enviar`, `/rank`, `/daily` e `/tutorial`.

---

## Arquitetura do Workspace (12 Crates + `web/`)

| Crate / Módulo | Responsabilidade |
|---|---|
| `etheris_core` | Núcleo **100% puro** em Rust (sem Discord/Twilight/HTTP): `account`, `lineage`, `event_log`, `world` (18 regiões / 11 biomas), `professions` (59 ações), `mastery`, `idle`, `equipment`, `combat_v2`, `party`, `factions`, `grid_map`, `battle_session`, `dungeons` (7 dungeons), `slayer` (24 alvos), `autofarm`, `quests` (14 quests), `bestiary` (14 códices) e `balance_sim` |
| `etheris_common` | Primitivas compartilhadas (`Color`, `Attribute`, `Probability`, `Pagination`, `Cache`, cálculo de Power Level, `RuntimeConfig`) |
| `etheris_data` | Catálogo estático: 18 regiões (grid 5×4), 8 armas legadas, 42 equipamentos empilháveis com `UiInventoryCategory`, receitas, consumíveis de expedição, 43 habilidades, 7 personalidades, 8 bosses e 33 PNGs de aparência embutidos |
| `etheris_database` | Persistência MongoDB multi-processo (`accounts`, `characters`, `cooldowns`, `pvp_challenges` via `pvp_model`) com CAS otimista (`version` / `save_checked`), `apply_refill` atômico e serviços transacionais (`idle_service`, `equipment_service`, `combat_v2_service`, `quest_service`, `session_service`) |
| `etheris_util` | Composição/tintura de retratos pixel-art 512×512 e fórmulas matemáticas auxiliares |
| `etheris_rpg` | Engine de combate tático 2.0, `combat::session_bridge`, IAs (`Simple`, `Insane`, `Boss`), 43 skills, encontros de exploração (todos os 8 bosses e inimigos `endgame`) e loja |
| `etheris_discord` | Builders e helpers sobre `twilight-* 0.15.4` |
| `etheris_framework` | Trait `Command`, `CommandContext`, `Watcher` (`twilight-standby`), confirmações e paginação |
| `etheris_macros` | Proc-macros `#[command]` e `#[derive(List)]` |
| `etheris_commands` | Todos os slash commands (`COMMANDS`), incluindo `/grupo`, `/faccoes`, `/finais`, painel compartilhado `battle_session_ui` e fluxos sincronizados com `session_service` |
| `etheris_api` | API HTTP (`axum`) com Discord OAuth2 stateless, streaming SSE (`state_update`), endpoints de cockpit/personagem/grid/batalha/grupo/facções/idle/equipamentos/bestiário/rankings e servidor estático do Cockpit Web |
| `web/` | SPA React + TypeScript + Vite + Tailwind CSS v4 (Cockpit 3 colunas Underkeep, modais e 36 assets PNG em `web/public/assets/`) |
| `main` | Binário de entrada do bot Discord: ambiente, `tracing`, shard gateway, loop de recarga (15s), shutdown gracioso e despacho de interações |

---

## Roadmap — Etheris Next & Etheris Revolution

- [x] **Fase 0 — Estabilização & Fundação:** limpeza do workspace, criação do `etheris_core` puro, `AccountModel`, `/linhagem` e `/reliquias`.
- [x] **Fase 1 — Idle Offline, 9 Profissões & Maestria:** coleta/produção offline determinística por bioma, Pool de Maestria (10/25/50/95%), Astrologia Etérea e `/log`.
- [x] **Fase 2 — Equipamentos Multi-Slot & Refino:** 8 slots de equipamento separados de cosméticos, `/forjar`, refino `+1..+5`, encantamentos e Relíquias equipáveis.
- [x] **Fase 3 — Combate 2.0, Dungeons, Slayer & Auto-Farm:** 3 estilos com triângulo, Barreira/Anomalias, Bênçãos (`/bencaos`), Dungeons (`/dungeon`), Slayer (`/slayer`) e Auto-Farm (`/autofarm`).
- [x] **Fase 4 — Quests Formais, Bestiário & Conteúdo Final:** sistema formal de missões (`/quests`), Bestiário/Lore (`/bestiario`), upgrades de Linhagem e balanceamento final.
- [x] **Frentes 1, 2 e 3 — Ops, Web API & Concorrência:** `RuntimeConfig`, `tracing`, Docker, MongoDB CAS (`save_checked`), simulador `balance_sim`, API `axum` e SPA React inicial.
- [x] **Etheris Revolution — Underkeep Cockpit, Party 2×2, Grid 1ª Pessoa & Sync Total Web/Bot:** `party`, `factions` (4 facções e 5 finais), `grid_map` (18 regiões e 7 dungeons), `battle_session`, `pvp_model`, `session_service`, 8 bosses (`Eco de Amelia` e `Yiuricat`), Cockpit Web 3 colunas com 36 PNGs + SSE e comandos Discord sincronizados (`/grupo`, `/faccoes`, `/finais`, `/explorar`, `/dungeon`, `/batalhar`, `/caçar`, `/viajar`, `/registrar`).

---

## Pré-requisitos & Configuração

- **Rust** (Edition 2021) ou **Docker + Docker Compose**
- **MongoDB** (bancos padrão: `etheris_next_debug` ou `etheris_next_release`, sobrescrevível via `DATABASE_NAME`)
- **Node.js + pnpm** (para build do Cockpit Web em `web/`)
- **Aplicação/Bot Discord** com intents `GUILD_MESSAGES` e `MESSAGE_CONTENT`

Copie [`.env.example`](.env.example) para `.env` na raiz do repositório e ajuste conforme necessário:

```env
ETHERIS_DEBUG=false
DISCORD_TOKEN=seu_token_de_producao
DEBUG_DISCORD_TOKEN=
DATABASE_URI=mongodb://localhost:27017
DATABASE_NAME=
BOT_ID=1195306808860999680
DEBUG_GUILD_ID=
RUST_LOG=info
```

> Em modo debug (`ETHERIS_DEBUG=true`), `DEBUG_DISCORD_TOKEN` tem prioridade com fallback para `DISCORD_TOKEN`. Se `DEBUG_GUILD_ID` não for definido em debug, os comandos são registrados globalmente com aviso em log.

---

## Comandos Úteis

```bash
# Verificar formatação, compilação, testes e clippy
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace
CARGO_TARGET_DIR=target/w-bot cargo test -p etheris_commands
cargo clippy --workspace --all-targets

# Executar testes de integração contra MongoDB real
MONGO_TEST_URI=mongodb://127.0.0.1:27017 cargo test -p etheris_database --test mongo_integration -- --nocapture
MONGO_TEST_URI=mongodb://127.0.0.1:27017 cargo test -p etheris_api --test api_integration -- --nocapture

# Gerar relatório headless de progressão, economia e bosses
cargo run -p etheris_core --example balance_report

# Buildar Cockpit Web e iniciar bot + API localmente
pnpm --dir web install && pnpm --dir web run typecheck && pnpm --dir web run build
cargo run -p etheris_api
cargo run -p main

# Subir MongoDB + Bot + API/Cockpit Web com Docker Compose
docker compose up --build
```

---

## Documentação Interna

- [CONTEXT.md](CONTEXT.md) — Mapa de crates, vocabulário de domínio e invariantes arquiteturais.
- [Especificação da Expansão (Etheris Revolution)](docs/superpowers/specs/2026-12-06-etheris-revolution-design.md) — Grupo 2×2, Grid em 1ª pessoa, 18 regiões, 7 dungeons, 8 bosses, 4 facções, 5 finais, Cockpit Underkeep e sync MongoDB CAS.
- [Especificação da Revitalização (Etheris 2.0)](docs/superpowers/specs/2026-12-05-etheris-2-design.md) — Documento de design base da revitalização.
- [Especificação da Frente 1 (Ops & Rebrand Etheris Next)](docs/superpowers/specs/2026-12-05-frente-1-ops-rebrand-design.md) — Config por ambiente, `tracing`, shutdown gracioso, Docker e CI.
- [Especificação da Frente 3 (Qualidade, Concorrência & Simulador)](docs/superpowers/specs/2026-12-05-frente-3-qualidade-concorrencia-simulador-design.md) — Persistência multi-processo, testes MongoDB e simulador headless.
- [Especificação da Frente 2 (Interface Web & API HTTP)](docs/superpowers/specs/2026-12-05-frente-2-api-web-design.md) — Backend `etheris_api` (`axum`), Discord OAuth2 e SPA `web/`.
