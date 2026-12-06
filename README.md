# Etheris Next (`etheris-next`)

Bot de **RPG textual para Discord em português** escrito em **Rust (Edition 2021)**, combinando combate tático em turnos e **Permadeath Roguelite** com sistemas de progressão contínua inspirados em **Melvor Idle 1 e 2**.

---

## Principais Recursos

- **Combate Tático 2.0:** PvE, PvP, chefes e entrada dinâmica de intrusos com saúde dual (**Resistência** para nocaute e **Vitalidade** para morte permanente), postura (`Standing` / `OnGround` / `OnAir`), equilíbrio, sobrecarga de éter, 12 efeitos de status, 43 habilidades e 6 finishers, integrado ao **Triângulo de Estilos** (`Melee > Ranged > Ether > Melee`), **Barreira**, **Anomalias** de turno e **Bênçãos de Éter** (`/bencaos`).
- **Idle Offline, 9 Profissões & Maestria:** motor determinístico por timestamp (teto padrão de 12h, expansível até **24h** via Linhagem e Astrologia Etérea), 5 profissões de coleta ligadas aos 9 biomas, 3 de produção com bônus nas cidades (`Metrolis` e `SwordTown`), **Maestria por nó** + **Pool compartilhado (10% / 25% / 50% / 95%)**, auto-resgate inteligente ao `/viajar` e histórico no `/log` (teto rotativo de 50 entradas).
- **Equipamentos Multi-Slot, Refino & Relíquias:** **8 slots** de combate (`MainHand`, `OffHand`, `Head`, `Chest`, `Legs`, `Boots`, `Ring`, `Amulet`) separados dos cosméticos de aparência, **50 definições de equipamentos** (incluindo armas legadas e proteção Slayer), forja (`/forjar`), refino `+1..+5` e encantamentos (`/refinar`), comparação com deltas diretos e **Relíquias** de Bosses/Dungeons preserváveis no **Baú de Relíquias (3 slots)**.
- **Dungeons, Contratos Slayer & Auto-Farm Seguro:** **5 Dungeons** multi-ondas (3–5 ondas + Boss final com checkpoints e baús exclusivos em `/dungeon`), **20 alvos Slayer** em 4 tiers com loja de proteção ambiental (`/slayer`) e **Auto-Farm** determinístico em `/autofarm` (desbloqueado após 1ª vitória manual no Bestiário, com **Auto-Eat** e trava anti-Permadeath por padrão ou modo arriscado opt-in).
- **Quests Formais, Bestiário & Linhagem:** **9 Quests formais** em `/quests` substituindo tags soltas e tornando todos os **6 bosses** alcançáveis (`Garhyan`, `Agorath`, `Orsinium`, `Ethria`, `Microlorde Diabolius` e `Macrolorde Vastorránt`), **Bestiário completo** com imunidades, drops e Códice de Lore em `/bestiario`, além de **Linhagem** com geração crescente, herança de receitas/orbs iniciais e upgrades permanentes em `/linhagem`.
- **Comandos Disponíveis:** `/registrar`, `/perfil`, `/estatísticas`, `/linhagem`, `/reliquias`, `/log`, `/idle`, `/profissoes`, `/maestria`, `/equipamentos`, `/forjar`, `/refinar`, `/equipar`, `/desequipar`, `/bencaos`, `/dungeon`, `/slayer`, `/autofarm`, `/quests`, `/bestiario`, `/explorar`, `/caçar`, `/batalhar`, `/viajar`, `/descansar`, `/treinar`, `/estudar`, `/meditar`, `/aprender`, `/habilidade`, `/habilidades`, `/inventário`, `/alocar`, `/desalocar`, `/consumir`, `/ler`, `/usar`, `/criar`, `/trabalhar`, `/loja`, `/vender`, `/enviar`, `/rank`, `/daily` e `/tutorial`.

---

## Arquitetura do Workspace (12 Crates + `web/`)

| Crate | Responsabilidade |
|---|---|
| `etheris_core` | Núcleo **100% puro** em Rust (sem dependências de Discord/Twilight): `account`, `lineage` (+ upgrades), `event_log`, `world`, `professions`, `mastery`, `idle`, `equipment`, `combat_v2`, `dungeons`, `slayer`, `autofarm`, `quests`, `bestiary` e `balance_sim` |
| `etheris_common` | Primitivas compartilhadas (`Color`, `Attribute`, `Probability`, `Pagination`, `Cache`, cálculo de Power Level, `RuntimeConfig`) |
| `etheris_data` | Catálogo estático: 144 itens, receitas, 8 armas legadas, 15 regiões (grid 3×5), 2 lojas, 43 habilidades, personalidades, 6 bosses e 33 PNGs de aparência embutidos |
| `etheris_database` | Persistência MongoDB multi-processo (`accounts`, `characters`, `cooldowns` com CAS `version`, `apply_refill` atômico e índices único/TTL), serviços transacionais (`idle_service`, `equipment_service`, `combat_v2_service`, `quest_service`) e repositórios |
| `etheris_util` | Composição/tintura de retratos pixel-art 512×512 e fórmulas matemáticas auxiliares |
| `etheris_rpg` | Engine de combate tático 2.0, IAs (`Simple`, `Insane`, `Boss`), 43 skills, eventos formais de exploração (todos os 6 bosses alcançáveis), 54+ inimigos e loja |
| `etheris_discord` | Builders e helpers sobre `twilight-* 0.15.4` |
| `etheris_framework` | Trait `Command`, `CommandContext`, `Watcher` (`twilight-standby`), confirmações e paginação |
| `etheris_macros` | Proc-macros `#[command]` e `#[derive(List)]` |
| `etheris_commands` | Implementação e registro de todos os slash commands do Discord (`COMMANDS`) |
| `etheris_api` | API HTTP (`axum`) com Discord OAuth2 stateless + Painel Web (`web/dist`) rodando em paralelo ao bot |
| `main` | Binário de entrada: carregamento de ambiente, `tracing`, shard gateway, loop de recarga (15s), shutdown gracioso e despacho de interações |

---

## Roadmap — Revitalização Etheris Next

- [x] **Fase 0 — Estabilização & Fundação:** limpeza do workspace, correções críticas de combate/itens/comandos, criação do `etheris_core` puro, `AccountModel` e comandos `/linhagem` e `/reliquias`.
- [x] **Fase 1 — Idle Offline, 9 Profissões & Maestria:** coleta/produção offline determinística vinculada aos biomas, Maestria por nó e Pool (10/25/50/95%), Astrologia Etérea e `/log`.
- [x] **Fase 2 — Equipamentos Multi-Slot & Refino:** 8 slots de equipamento separados de cosméticos, `/forjar`, refino `+1..+5`, encantamentos e Relíquias equipáveis.
- [x] **Fase 3 — Combate 2.0, Dungeons, Slayer & Auto-Farm:** 3 estilos (`Melee`/`Ranged`/`Ether`) com triângulo, Barreira/Anomalias, Bênçãos de Éter (`/bencaos`), Dungeons em ondas (`/dungeon`), Contratos Slayer (`/slayer`) e Auto-Farm seguro pós-1ª vitória manual (`/autofarm`).
- [x] **Fase 4 — Quests Formais, Bestiário & Conteúdo Final:** sistema formal de missões (`/quests`), migração de tags legadas, integração de todos os bosses (`Ethria`, `Microlord Diabolius`, `Macrolord Vastorrant`), Bestiário completo com Códice de Lore (`/bestiario`), upgrades de Linhagem e balanceamento final.
- [x] **Frente 1 — Prontidão para Produção & Rebrand (`Etheris Next`):** configuração via ambiente (`RuntimeConfig`), `tracing`, shutdown gracioso, Docker/Compose e CI.
- [x] **Frente 3 — Concorrência, Testes de Integração & Simulador de Balanceamento:** remoção de caches estáticos por processo, CAS otimista (`version`), `apply_refill` atômico, lock por usuário, testes contra MongoDB real, cobertura de `etheris_framework`/`etheris_commands` e simulador headless `balance_sim`.
- [x] **Frente 2 — Interface Web & API HTTP:** crate `etheris_api` (`axum`) com Discord OAuth2 stateless, endpoints REST para Linhagem/Idle/Equipamentos/Auto-Farm/Bestiário/Rankings e SPA React + TypeScript + Tailwind em `web/`.

---

## Pré-requisitos & Configuração

- **Rust** (Edition 2021) ou **Docker + Docker Compose**
- **MongoDB** (bancos padrão: `etheris_next_debug` ou `etheris_next_release`, sobrescrevível via `DATABASE_NAME`)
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
cargo clippy --workspace --all-targets

# Executar testes de integração contra MongoDB real
MONGO_TEST_URI=mongodb://127.0.0.1:27017 cargo test -p etheris_database --test mongo_integration -- --nocapture
MONGO_TEST_URI=mongodb://127.0.0.1:27017 cargo test -p etheris_api --test api_integration -- --nocapture

# Gerar relatório headless de progressão, economia e bosses
cargo run -p etheris_core --example balance_report

# Buildar painel Web e iniciar bot + API localmente
pnpm --dir web install && pnpm --dir web run typecheck && pnpm --dir web run build
cargo run -p etheris_api
cargo run -p main

# Subir MongoDB + Bot + API/Painel Web com Docker Compose
docker compose up --build
```

---

## Documentação Interna

- [CONTEXT.md](CONTEXT.md) — Mapa de crates, vocabulário de domínio e invariantes arquiteturais.
- [Especificação da Revitalização (Etheris 2.0)](docs/superpowers/specs/2026-12-05-etheris-2-design.md) — Documento de design base da revitalização.
- [Especificação da Frente 1 (Ops & Rebrand Etheris Next)](docs/superpowers/specs/2026-12-05-frente-1-ops-rebrand-design.md) — Config por ambiente, `tracing`, shutdown gracioso, Docker e CI.
- [Especificação da Frente 3 (Qualidade, Concorrência & Simulador)](docs/superpowers/specs/2026-12-05-frente-3-qualidade-concorrencia-simulador-design.md) — Persistência multi-processo, testes MongoDB e simulador headless.
- [Especificação da Frente 2 (Interface Web & API HTTP)](docs/superpowers/specs/2026-12-05-frente-2-api-web-design.md) — Backend `etheris_api` (`axum`), Discord OAuth2 e SPA `web/`.
- [Plano da Fase 0](docs/superpowers/plans/2026-12-05-fase-0-estabilizacao-fundacao.md) — Estabilização & Fundação.
- [Plano da Fase 1](docs/superpowers/plans/2026-12-05-fase-1-idle-profissoes-maestria.md) — Idle Offline, 9 Profissões & Maestria.
- [Plano da Fase 2](docs/superpowers/plans/2026-12-05-fase-2-equipamentos-refino-reliquias.md) — Equipamentos 8 Slots, Forja, Refino & Relíquias.
- [Plano da Fase 3](docs/superpowers/plans/2026-12-05-fase-3-combate-dungeons-slayer-autofarm.md) — Combate 2.0, Dungeons, Slayer & Auto-Farm.
- [Plano da Fase 4](docs/superpowers/plans/2026-12-05-fase-4-quests-bestiario-conteudo-final.md) — Quests Formais, Bestiário, Bosses Finais & Balanceamento.
