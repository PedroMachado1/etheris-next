# Etheris Next (`etheris-next`)

![Rust](https://img.shields.io/badge/Rust-Edition_2021-orange?logo=rust)
![React](https://img.shields.io/badge/Web-React_19_+_TypeScript-61dafb?logo=react)
![Tailwind](https://img.shields.io/badge/UI-Tailwind_CSS_v4-38bdf8?logo=tailwindcss)
![MongoDB](https://img.shields.io/badge/Database-MongoDB_7_(CAS)-47a248?logo=mongodb)
![Docker](https://img.shields.io/badge/Deploy-Docker_Compose-2496ed?logo=docker)

**RPG tático em português jogável 100% pela Web e pelo Discord em sincronia em tempo real.**

Construído em **Rust** (`axum`, `twilight`, `mongodb`) + **React/TypeScript**, o **Etheris Next** combina um **dungeon crawler em primeira pessoa** com interface pixel-art inspirada em *Underkeep*, **grupo tático 2×2**, combate por turnos com **Permadeath Roguelite**, narrativa sandbox de **facções e múltiplos finais**, e sistemas de progressão contínua inspirados em **Melvor Idle**.

> Bot e Cockpit Web compartilham o mesmo núcleo puro ([`etheris_core`](etheris_core)) e a mesma camada transacional MongoDB ([`session_service`](etheris_database/src/session_service.rs)) com concorrência otimista (**CAS**) e **SSE (`state_update`)**. Você pode dar passos em uma dungeon ou jogar um turno de combate no navegador e continuar **exatamente do mesmo tile e turno** no Discord (e vice-versa).

---

## Vitrine Visual (Pixel-Art 1ª Pessoa)

| Floresta Sombria | Corredor de Dungeon | Cidadela de Amelia |
| :---: | :---: | :---: |
| ![Floresta](web/public/assets/scenes/forest.png) | ![Dungeon](web/public/assets/scenes/dungeon_crypt.png) | ![Cidadela](web/public/assets/scenes/citadel.png) |

### Layout do Cockpit Web (`web/`)

```text
┌────────────────┬─────────────────────────────────────────┬──────────────────────┐
│ INVENTÁRIO     │    VIEWPORT 1ª PESSOA (PIXEL-ART)       │   PARTY 2×2 (4)      │
│ • Armas        │    Cena do bioma/dungeon + Inimigo/NPC  │  [Herói]  [Comp 1]   │
│ • Armaduras    │    Barra de HP/Barreira/Status/Intent   │   RES/VIT/ETR + ATK  │
│ • Acessórios   │    Combos de Party & Diálogos           │  [Comp 2] [Comp 3]   │
│ • Poções       │    Ações Táticas de Turno               │   Vanguarda / Retag. │
│ (1-clique)     ├─────────────────────────────────────────┼──────────────────────┤
├────────────────┤    LOG NARRATIVO & COMBATE (PEDRA)      │    D-PAD 6 BOTÕES    │
│ MINIMAPA       │    Dano, XP, Craft, Loot, Quests, Lore  │    [↶]  [↑]  [↷]     │
│ (Pergaminho,   │    Orbs ◎ • Provisões 🍗 • PA ⚡ • SSE   │    [←]  [↓]  [→]     │
│  névoa de      │    Gavetas: Mapa 18 Regiões, Quests,    ├──────────────────────┤
│  guerra e N↑)  │    Facções, Idle, Forja, Cidade, PvP    │  ⏳   🔥   📜   ⚙️   │
└────────────────┴─────────────────────────────────────────┴──────────────────────┘
```

- **100% jogável pelo site:** login via **Discord OAuth2** (`+ dev-login` em desenvolvimento), **criação e customização visual de personagem** direto no navegador (`/api/character/appearance/preview`), atalhos de teclado (`W/A/S/D`, `Q/E`, setas) e acesso completo a todos os sistemas do jogo.
- **Pack Híbrido de Arte:** **36 PNGs pixel-art** (`12` cenas em 1ª pessoa, `16` sprites de chefes/inimigos/NPCs e `8` retratos de companheiros em [`web/public/assets/`](web/public/assets/manifest.json)), retrato real 512×512 do Herói/Ecos e **51 ícones pixel-art SVG** em [`PixelIcon.tsx`](web/src/components/PixelIcon.tsx).

---

## Principais Sistemas

### 1. Grupo 2×2, Formação, Ecos da Linhagem & Combos
- Monte um grupo de até **4 personagens**: seu **Herói**, até **8 Companheiros recrutáveis** espalhados pelo mundo e **Ecos da Linhagem** (heróis ancestrais caídos da própria conta, reanimados preservando estilo e habilidades).
- **Formação Tática:** **Vanguarda (`Frontline`)** absorve foco físico e amplifica dano corpo-a-corpo; **Retaguarda (`Backline`)** recebe proteção enquanto a vanguarda resiste e amplifica ataques à distância e de Éter.
- **5 Combos de Party:** *Quebra de Barreira*, *Flanco Sincronizado*, *Ressonância Etérea*, *Muralha Viva* e *Execução Coordenada*.
- **Permadeath Roguelite Refinada:** ao zerar a Vitalidade, o **Herói** morre permanentemente, avança a geração da Linhagem e entra como **Eco recrutável**; Companheiros ficam **Incapacitados** até descansar na fogueira ou na cidade.

### 2. Exploração Híbrida em 1ª Pessoa — 18 Regiões & 7 Dungeons
- **Mapa Continental (18 regiões / 11 biomas):** as 15 regiões clássicas somadas a **3 regiões de endgame**: `Cidadela de Amelia`, `Véu da Abnegação` e `Fenda Primordial`.
- **Grid Explorável em 1ª Pessoa:** cada região e cada uma das **7 Dungeons** (incluindo *Cidadela Quebrada de Amelia* e *Altar da Abnegação*) possui mapa em tiles com névoa de guerra, direção (`N/L/S/O`), baús, armadilhas, fogueiras com provisões, NPCs com diálogos ramificados e covis de chefes.

### 3. Narrativa Sandbox — 4 Facções, 8 Bosses & 5 Finais
- **4 Facções com Reputação** (`Hostil` → `Exaltado`): `Ordem de Metrolis`, `Os Retalhadores`, `Guardiões do Éter` e `Culto da Abnegação` — influenciando descontos em cidades, recrutamento de companheiros e escolhas narrativas.
- **8 Bosses de Lore:** `Garhyan`, `Agorath`, `Orsinium`, `Ethria`, `Microlorde Diabolius`, `Macrolorde Vastorránt`, **`Eco de Amelia`** e **`Yiuricat, Rainha da Abnegação`** — acompanhados de **14 Quests formais** e **14 entradas no Códice de Lore**.
- **5 Finais Sandbox Livres:** desbloqueáveis conforme chefes derrotados, geração e reputação de facção, concedendo bônus permanentes para a Linhagem.

### 4. Combate Tático 2.0, Profissões Idle & Equipamentos
- **Combate 2.0:** saúde dual (**Resistência** vs **Vitalidade**), decisão `Arriscar Vida`, Triângulo de Estilos (`Melee > Ranged > Ether > Melee`), Barreira, Anomalias de turno, Bênçãos de Éter, 43 habilidades, 6 finishers e **PvP cross-platform** (`pvp_challenges`).
- **Idle Offline & Maestria:** **9 profissões** (`59` ações ligadas aos biomas), motor determinístico offline (12h–24h) e Pool de Maestria (`10% / 25% / 50% / 95%`).
- **Equipamentos, Slayer & Auto-Farm:** **8 slots** de equipamento (`50` definições), forja, refino `+1..+5`, encantamentos, **Baú de Relíquias** (`3` slots, `8` relíquias de chefes), **24 alvos Slayer** e **Auto-Farm** seguro pós-1ª vitória no Bestiário.

---

## Comandos do Bot Discord (52 comandos)

| Categoria | Comandos |
| :--- | :--- |
| **Exploração, Grupo & História** | `/explorar`, `/dungeon`, `/viajar`, `/grupo`, `/faccoes`, `/finais`, `/quests`, `/bestiario` |
| **Combate & Caça** | `/batalhar`, `/caçar`, `/bencaos`, `/slayer`, `/autofarm` |
| **Personagem & Progressão** | `/registrar`, `/perfil`, `/estatísticas`, `/treinar`, `/estudar`, `/meditar`, `/descansar`, `/aprender`, `/habilidade`, `/habilidades`, `/daily`, `/tutorial` |
| **Equipamentos, Itens & Economia** | `/inventário`, `/equipamentos`, `/equipar`, `/desequipar`, `/forjar`, `/refinar`, `/criar`, `/consumir`, `/usar`, `/ler`, `/alocar`, `/desalocar`, `/loja`, `/vender`, `/trabalhar`, `/enviar` |
| **Idle, Linhagem & Social** | `/idle`, `/profissoes`, `/maestria`, `/linhagem`, `/reliquias`, `/log`, `/rank` |

---

## API HTTP & SSE (`etheris_api`)

| Grupo | Endpoints Principais |
| :--- | :--- |
| **Auth & Sync Live** | `GET /api/health`, `/api/auth/{me,login,callback,logout,dev-login}`, `GET /api/cockpit`, `GET /api/state/version`, `GET /api/state/stream` (SSE `state_update`) |
| **Personagem & Build** | `GET /api/character/creation-options`, `GET /api/character/appearance/preview`, `POST /api/character/create`, `/rest`, `/meditate`, `/daily`, `/study`, `/train`, `/allocate`, `/deallocate`, `/skills/*`, `/blessings/toggle` |
| **Grid, Mundo & Dungeons** | `POST /api/grid/{move,interact,dialogue,camp,wait}`, `GET /api/world/map`, `POST /api/world/travel`, `GET /api/dungeons`, `POST /api/dungeons/{enter,abandon}` |
| **Combate & Grupo** | `POST /api/battle/{start,action}`, `GET /api/party`, `POST /api/party/{recruit,summon-echo,swap,dismiss,heal}` |
| **Facções, Quests & Slayer** | `GET /api/quests`, `POST /api/quests/{start,deliver,abandon}`, `GET /api/factions`, `POST /api/factions/{pledge,claim-ending}`, `GET /api/slayer`, `POST /api/slayer/{contract,reroll,cancel,buy}` |
| **Economia, Idle, Gear & PvP** | `/api/inventory/{use,read}`, `/api/craft`, `/api/city/*`, `/api/equipment/*`, `/api/idle/*`, `/api/mastery/spend`, `/api/autofarm/*`, `/api/relics/*`, `/api/lineage/upgrade`, `/api/bestiary`, `/api/pvp/*`, `/api/social/send`, `/api/rankings` |

---

## Arquitetura do Workspace (12 Crates + `web/`)

| Crate / Módulo | Responsabilidade |
| :--- | :--- |
| [`etheris_core`](etheris_core) | Núcleo **100% puro** em Rust (sem Discord/Twilight/HTTP): `account`, `lineage`, `event_log`, `world`, `professions`, `mastery`, `idle`, `equipment`, `combat_v2`, `party`, `factions`, `grid_map`, `battle_session`, `dungeons`, `slayer`, `autofarm`, `quests`, `bestiary` e `balance_sim` |
| [`etheris_common`](etheris_common) | Primitivas compartilhadas (`RuntimeConfig`, `Color`, `Attribute`, `Probability`, `Pagination`, `Cache`, cálculo de Power Level) |
| [`etheris_data`](etheris_data) | Catálogo estático: 18 regiões, 8 bosses, itens/equipamentos com `UiInventoryCategory`, receitas, 43 habilidades, 7 personalidades e 33 PNGs de aparência embutidos |
| [`etheris_database`](etheris_database) | Persistência MongoDB multi-processo (`accounts`, `characters`, `cooldowns`, `pvp_challenges`) com CAS otimista (`version` / `save_checked`) e serviços transacionais (`session_service`, `idle_service`, `equipment_service`, `combat_v2_service`, `quest_service`) |
| [`etheris_util`](etheris_util) | Composição/tintura de retratos pixel-art 512×512 e fórmulas auxiliares |
| [`etheris_rpg`](etheris_rpg) | Engine de combate tático 2.0, `combat::session_bridge`, IAs, 43 skills, eventos de exploração, 8 bosses e inimigos de endgame |
| [`etheris_discord`](etheris_discord) | Builders de embeds/botões e helpers sobre `twilight-* 0.15.4` |
| [`etheris_framework`](etheris_framework) | Trait `Command`, `CommandContext`, `Watcher` (`twilight-standby`), confirmações e paginação |
| [`etheris_macros`](etheris_macros) | Proc-macros `#[command]` e `#[derive(List)]` |
| [`etheris_commands`](etheris_commands) | 52 slash commands sincronizados via `session_service`, incluindo `/grupo`, `/faccoes`, `/finais` e `battle_session_ui` |
| [`etheris_api`](etheris_api) | API HTTP/SSE (`axum`) com Discord OAuth2 stateless e servidor estático do Cockpit Web |
| [`web`](web) | SPA React 19 + TypeScript + Vite + Tailwind CSS v4 (Cockpit estilo Underkeep + 36 PNGs + 51 ícones pixel-art SVG) |
| [`main`](main) | Binário do bot Discord: config, `tracing`, shard gateway, loop de recarga (15s) e shutdown gracioso |

---

## Pré-requisitos & Configuração

- **Rust** (Edition 2021) ou **Docker + Docker Compose**
- **MongoDB 7+**
- **Node.js 22+ e pnpm** (para compilar `web/`)
- **Aplicação Discord** (Bot Token com intents `GUILD_MESSAGES` e `MESSAGE_CONTENT` + credenciais OAuth2 para login Web)

Copie [`.env.example`](.env.example) para `.env` na raiz do repositório e configure:

```env
# Bot Discord & Banco
ETHERIS_DEBUG=false
DISCORD_TOKEN=seu_token_de_producao
DEBUG_DISCORD_TOKEN=
DATABASE_URI=mongodb://localhost:27017
DATABASE_NAME=
BOT_ID=1195306808860999680
DEBUG_GUILD_ID=
RUST_LOG=info

# API HTTP & Cockpit Web (etheris_api)
API_BIND_ADDR=0.0.0.0:8080
API_PORT=8080
DISCORD_CLIENT_ID=seu_client_id
DISCORD_CLIENT_SECRET=seu_client_secret
DISCORD_REDIRECT_URI=http://localhost:8080/api/auth/callback
API_SESSION_SECRET=segredo_hmac_com_pelo_menos_16_caracteres
API_DEV_LOGIN_ENABLED=false
WEB_DIST_DIR=web/dist
```

> Em modo debug (`ETHERIS_DEBUG=true`), `DEBUG_DISCORD_TOKEN` tem prioridade com fallback para `DISCORD_TOKEN`. Para testar o Cockpit Web localmente sem configurar Discord OAuth2, defina `ETHERIS_DEBUG=true` e `API_DEV_LOGIN_ENABLED=true`.

---

## Como Rodar & Testar

```bash
# Subir MongoDB + Bot + API/Cockpit Web com Docker Compose
docker compose up --build

# Ou rodar localmente (Frontend + API + Bot)
pnpm --dir web install && pnpm --dir web run typecheck && pnpm --dir web run build
cargo run -p etheris_api
cargo run -p main

# Qualidade e testes do workspace Rust
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets

# Testes de integração contra MongoDB real
MONGO_TEST_URI=mongodb://127.0.0.1:27017 cargo test -p etheris_database --test mongo_integration -- --nocapture
MONGO_TEST_URI=mongodb://127.0.0.1:27017 cargo test -p etheris_api --test api_integration -- --nocapture

# Relatório headless de balanceamento
cargo run -p etheris_core --example balance_report
```

---

## Roadmap

- [x] **Fase 0 — Estabilização & Fundação:** `etheris_core` puro, `AccountModel`, Linhagem e Baú de Relíquias.
- [x] **Fase 1 — Idle Offline, 9 Profissões & Maestria:** coleta/produção por bioma, Pool de Maestria e `/log`.
- [x] **Fase 2 — Equipamentos Multi-Slot & Refino:** 8 slots, forja, refino `+1..+5`, encantamentos e Relíquias.
- [x] **Fase 3 — Combate 2.0, Dungeons, Slayer & Auto-Farm:** Triângulo de Estilos, Barreira, Anomalias, Bênçãos, Dungeons, Slayer e Auto-Farm.
- [x] **Fase 4 — Quests Formais, Bestiário & Conteúdo Final:** quests formais, códice de lore e balanceamento.
- [x] **Frentes 1–3 — Ops, Web API & Concorrência:** `RuntimeConfig`, `tracing`, Docker, MongoDB CAS (`save_checked`) e simulador `balance_sim`.
- [x] **Etheris Revolution — Underkeep Cockpit, Party 2×2, Grid 1ª Pessoa & Sync Total Web/Bot:** 18 regiões, 7 dungeons em grid, 8 bosses, 4 facções, 5 finais sandbox, 8 companheiros + Ecos da Linhagem, Cockpit Web 3 colunas com 36 PNGs + 51 ícones SVG, SSE live e paridade total com o Bot Discord.

---

## Documentação Interna

- [CONTEXT.md](CONTEXT.md) — Mapa de crates, vocabulário de domínio e invariantes arquiteturais.
- [Especificação da Expansão (Etheris Revolution)](docs/superpowers/specs/2026-12-06-etheris-revolution-design.md) — Grupo 2×2, Grid 1ª pessoa, 18 regiões, 7 dungeons, 8 bosses, 4 facções, 5 finais, Cockpit Underkeep e sync MongoDB CAS.
- [Especificação da Revitalização (Etheris 2.0)](docs/superpowers/specs/2026-12-05-etheris-2-design.md) — Design base da revitalização.
- [Especificação da Frente 1 (Ops & Rebrand)](docs/superpowers/specs/2026-12-05-frente-1-ops-rebrand-design.md) — Config, `tracing`, shutdown gracioso, Docker e CI.
- [Especificação da Frente 2 (Interface Web & API HTTP)](docs/superpowers/specs/2026-12-05-frente-2-api-web-design.md) — Backend `etheris_api` (`axum`), Discord OAuth2 e SPA `web/`.
- [Especificação da Frente 3 (Qualidade, Concorrência & Simulador)](docs/superpowers/specs/2026-12-05-frente-3-qualidade-concorrencia-simulador-design.md) — Persistência multi-processo, testes MongoDB e simulador headless.
