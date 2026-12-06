# CONTEXT.md — Etheris Next (`etheris-next`)

Guia de referência rápida para arquitetura, vocabulário de domínio, comandos e invariantes do projeto.  
**Documento de Design da Revitalização:** [2026-12-05-etheris-2-design.md](file:///home/ubuntu/etheris-next/docs/superpowers/specs/2026-12-05-etheris-2-design.md)  
**Design Ops & Rebrand (Frente 1):** [2026-12-05-frente-1-ops-rebrand-design.md](file:///home/ubuntu/etheris-next/docs/superpowers/specs/2026-12-05-frente-1-ops-rebrand-design.md)

---

## 1. Visão Geral

**Etheris Next** é um bot de RPG textual para Discord em português escrito em **Rust (Edition 2021)** sobre `twilight-* 0.15.4`, `tokio` e `mongodb 2.8`.  
A revitalização **Etheris Next** combina combate tático em turnos e permadeath roguelite com mecânicas de **Melvor Idle 1 e 2**, separando a lógica pura de jogo (`etheris_core`) dos adaptadores de interface (Discord hoje, futura API Web depois).

---

## 2. Mapa de Crates

| Crate | Papel | Fronteira / Regra |
|---|---|---|
| `etheris_core` | Regras puras do Etheris Next: Conta/Linhagem & Upgrades (`lineage`), Herança, Baú de Relíquias, Event Log, Mundo/Biomas (`world`), 9 Profissões & Curva XP 1..99 (`professions`), Maestria/Pool 10/25/50/95%/Astrologia (`mastery`), Motor Determinístico Idle Offline (`idle`), Equipamentos 8 Slots/Forja/Refino/Encantamentos/Relíquias de Boss (`equipment`), Combate 2.0 (`combat_v2`), Dungeons multi-ondas (`dungeons`), Contratos Slayer (`slayer`), Auto-Farm determinístico (`autofarm`), Quests Formais (`quests`), Bestiário/Códice de Lore (`bestiary`) e Simulador de Balanceamento (`balance_sim`) | **100% puro**: nunca depende de `twilight-*`, `etheris_discord`, `etheris_framework` ou `etheris_data` |
| `etheris_common` | Primitivas compartilhadas (`config::RuntimeConfig`, `Color`, `Attribute`, `Probability`, `Pagination`, `Cache`, `calculate_power_level`, `clear_string`) | Sem regras de interface |
| `etheris_data` | Dados estáticos do mundo: 144 itens (incluindo 42 equipamentos empilháveis com proteção Slayer, materiais, minérios, ervas, couros, comidas e poções), receitas, 8 armas legadas, 15 regiões (grid 3×5), 2 lojas (`Metrolis`, `SwordTown`), 43 `SkillKind`, 7 personalidades, 6 bosses, 33 PNGs de aparência embutidos | Sem I/O |
| `etheris_database` | Persistência MongoDB multi-processo sem cache em memória (`AccountModel`, `CharacterModel`, `CooldownModel` com `version` CAS, `apply_refill` parcial atômico e TTL de cooldowns), serviços transacionais (`idle_service`, `equipment_service`, `combat_v2_service`, `quest_service`), índices e repositórios | Depende do core/data, sem `twilight_gateway` |
| `etheris_util` | Composição de retrato pixel-art 512×512 (`rayon` + `cached`), aparência aleatória e fórmulas de cura/éter | Sem estado global |
| `etheris_rpg` | Engine tática atual: `Battle`, `BattleController`, `Fighter`, 3 `Brain`s de IA, 43 skills, Triângulo de Estilos, Barreira, Anomalias de ciclo, Bênçãos de Éter, Bestiário/Slayer/Quests pós-batalha, bônus/mitigação de equipamentos e passivos de Relíquias, eventos formais de exploração (todos os 6 bosses alcançáveis), 54+ inimigos, finishers e loja | Engine de batalha/eventos em turnos |
| `etheris_discord` | Builders de embed/botões, parser de `Emoji` e traits sobre Twilight | Adaptador Discord |
| `etheris_framework` | Trait `Command`, `CommandContext`, `OptionHandler`, `Response`, `EtherisClient`, `Watcher` (`twilight-standby`), confirmações e paginação | Deve constar em `[workspace] members` |
| `etheris_macros` | Proc-macros `#[command]` e `#[derive(List)]` | Geração de boilerplate de slash commands |
| `etheris_commands` | Definição e registro de todos os slash commands do Discord (`COMMANDS`, incluindo `/idle`, `/profissoes`, `/maestria`, `/log`, `/equipamentos`, `/forjar`, `/refinar`, `/equipar`, `/desequipar`, `/reliquias`, `/bencaos`, `/dungeon`, `/slayer`, `/autofarm`, `/quests`, `/bestiario` e upgrades em `/linhagem`) | Adaptador Discord; chama serviços de `etheris_core`/`etheris_database`/`etheris_rpg` |
| `etheris_api` | API HTTP em `axum` + serviço estático do painel Web (`web/dist`): Discord OAuth2 (cookie HMAC-SHA256), `/api/me/*`, `/api/lineage/*`, `/api/relics/*`, `/api/idle/*`, `/api/mastery/spend`, `/api/equipment/*`, `/api/autofarm/*`, `/api/bestiary`, `/api/rankings` (público); usa `save_checked` (CAS) | Adaptador HTTP paralelo ao bot; sem `twilight_gateway` |
| `main` | Binário: leitura opcional de `.env`, `RuntimeConfig`, `tracing`, conexão MongoDB, shard gateway, loop de recarga (15s), shutdown gracioso e despacho de comandos | Ponto de entrada |

---

## 3. Vocabulário de Domínio

- **Conta / Linhagem (`AccountModel`):** entidade permanente por `user_id` no MongoDB (coleção `accounts`). Sobrevive à morte do personagem. Guarda `generation`, `lineage_points`, `lineage_bonuses`, maestria, receitas desbloqueadas, bestiário, quests de mundo, `fallen_characters`, `event_log` e o `relic_vault`.
- **Personagem (`CharacterModel`):** entidade mortal (coleção `characters`). Perde níveis, atributos, skills, orbs e inventário comum ao morrer (`alive: false`), gerando herança para a Linhagem.
- **Permadeath Roguelite:** morte permanente em batalhas com `has_consequences: true` (ou vitalidade zerada) registra o personagem caído na conta e incrementa `generation` para o sucessor.
- **Baú de Relíquias (`relic_vault`):** cofre permanente de até **3 slots** na conta para preservar Relíquias entre gerações.
- **Resistência vs. Vitalidade:** saúde dual do personagem. Dano atinge **Resistência** primeiro (ao zerar, oferece risco de vida ou nocaute); dano excedente atinge **Vitalidade** (ao zerar, mata o personagem).
- **Éter & Sobrecarga (`overload`):** recurso gasto por habilidades; uso excessivo acumula sobrecarga (penalidades a partir de 100%, implosão em 500%).
- **Postura (`Composure`) & Equilíbrio (`balance`):** `Standing`, `OnGround` (derrubado) ou `OnAir(metros)`; equilíbrio baixo aumenta chance de cair e reduz precisão.
- **AP (Pontos de Ação):** energia gasta em ações ativas (`/explorar`, `/caçar`, `/treinar`, `/estudar`, `/meditar`, `/viajar`, `/trabalhar`).
- **PL (Power Level):** índice de poder calculado a partir de atributos, potencial e skills.
- **Orbs (`◎`):** moeda do jogo.
- **9 Profissões Interconectadas:** Mineração, Corte de Madeira, Pesca, Herborismo, Rastreio/Caça (coleta); Ferraria, Culinária, Alquimia/Craft (produção); Astrologia Etérea (suporte global).
- **Maestria & Pool de Maestria:** XP individual por nó/receita + barra compartilhada por profissão com marcos em **10% / 25% / 50% / 95%**.
- **Triângulo de Estilos:** `Melee > Ranged > Ether > Melee` (`+20%` vantagem / `-15%` desvantagem).
- **Barreira & Anomalias / Bênçãos de Éter:** mecânicas avançadas de combate (camada extra de proteção + modificadores de turno para bosses; buffs que consomem éter/turno).
- **Auto-Farm & Auto-Eat:** farm automático pós-1ª vitória manual (Bestiário), protegido por consumo automático de comida e fuga automática antes de zerar resistência.
- **Slayer / Quests / Bestiário / Event Log (`EventLog`):** contratos regionais de caça, sistema formal de Quests (9 missões de facção/lore/bosses/mundo), Bestiário permanente com Códice de Lore e histórico rotativo (máx. 50 entradas) de progresso offline e eventos da conta.

---

## 4. Comandos de Build, Teste & Lint

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace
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
2. **Sem `static mut`:** concorrência deve usar primitivas seguras (`Mutex`, `RwLock`, canais ou banco).
3. **Rankings apenas de vivos:** consultas de ranking filtram sempre `alive: true`.
4. **Morte idempotente:** toda transição para `alive = false` deve registrar a morte na `AccountModel` de forma idempotente (nunca duplicar entrada de `character_id` em `fallen_characters`).
5. **Commit Gate:** não realizar commits ou pushes git sem pedido explícito do usuário.
