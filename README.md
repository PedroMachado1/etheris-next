# Etheris 2.0 (`etheris-next`)

Bot de **RPG textual para Discord em português** escrito em **Rust (Edition 2021)**, combinando combate tático em turnos e **Permadeath Roguelite** com sistemas de progressão contínua inspirados em **Melvor Idle 1 e 2**.

---

## Principais Recursos

- **Combate Tático em Turnos:** PvE, PvP, chefes e entrada dinâmica de intrusos, com saúde dual (**Resistência** para nocaute e **Vitalidade** para morte permanente), postura (`Standing` / `OnGround` / `OnAir`), equilíbrio, sobrecarga de éter, 12 efeitos de status com interações elementais, 43 habilidades e 6 finishers.
- **Linhagem & Baú de Relíquias:** separação entre conta permanente (`accounts`) e personagem mortal (`characters`). Na morte, o personagem registra sua história na linhagem, concede pontos de linhagem, preserva receitas desbloqueadas e garante continuidade através de gerações e do Baú de Relíquias (3 slots permanentes).
- **Mundo & Exploração:** mapa em grid 3×5 com 15 regiões, 9 biomas, 2 cidades comerciais (`Metrolis` e `SwordTown`), 98+ eventos ramificados de exploração, criação de receitas e geração procedural de retratos pixel-art em 512×512.
- **Comandos Disponíveis:** inclui `/registrar`, `/perfil`, `/linhagem`, `/reliquias`, `/explorar`, `/caçar`, `/batalhar`, `/viajar`, `/descansar`, `/treinar`, `/estudar`, `/meditar`, `/aprender`, `/habilidade`, `/inventário`, `/alocar`, `/desalocar`, `/equipar`, `/desequipar`, `/consumir`, `/ler`, `/usar`, `/criar`, `/trabalhar`, `/loja`, `/vender`, `/enviar`, `/rank`, `/daily` e `/tutorial`.

---

## Arquitetura do Workspace (11 Crates)

| Crate | Responsabilidade |
|---|---|
| `etheris_core` | Núcleo 100% puro em Rust (sem dependências de Discord/Twilight): Linhagem, `AccountState`, Baú de Relíquias e `EventLog` |
| `etheris_common` | Primitivas compartilhadas (`Color`, `Attribute`, `Probability`, `Pagination`, `Cache`, cálculo de Power Level) |
| `etheris_data` | Catálogo estático: itens, receitas, armas, regiões, lojas, habilidades, personalidades, bosses e assets embutidos |
| `etheris_database` | Persistência MongoDB (`accounts`, `characters`, `cooldowns`), índices e caches LRU |
| `etheris_util` | Composição/tintura de retratos pixel-art e fórmulas matemáticas auxiliares |
| `etheris_rpg` | Engine de combate tático, IAs (`Simple`, `Insane`, `Boss`), 43 skills, eventos, inimigos e loja |
| `etheris_discord` | Builders e helpers sobre `twilight-* 0.15.4` |
| `etheris_framework` | Trait `Command`, `CommandContext`, `Watcher` (`twilight-standby`), confirmações e paginação |
| `etheris_macros` | Proc-macros `#[command]` e `#[derive(List)]` |
| `etheris_commands` | Implementação e registro de todos os slash commands do Discord |
| `main` | Binário de entrada: `.env`, shard gateway, MongoDB, loop de recarga e despacho de interações |

---

## Roadmap — Revitalização Etheris 2.0

- [x] **Fase 0 — Estabilização & Fundação:** limpeza do workspace, correções críticas de combate/itens/comandos, criação do `etheris_core` puro, `AccountModel` e comandos `/linhagem` e `/reliquias`.
- [ ] **Fase 1 — Idle Offline, 9 Profissões & Maestria:** coleta/produção offline determinística vinculada aos biomas, Maestria por nó e Pool (10/25/50/95%), Astrologia Etérea e `/log`.
- [ ] **Fase 2 — Equipamentos Multi-Slot & Refino:** 8 slots de equipamento separados de cosméticos, refino, encantamentos e Relíquias equipáveis.
- [ ] **Fase 3 — Combate 2.0, Dungeons, Slayer & Auto-Farm:** 3 estilos (`Melee`/`Ranged`/`Ether`) com triângulo, Barreira/Anomalias, Bênçãos de Éter, Dungeons em ondas, Contratos Slayer e Auto-Farm seguro pós-vitória manual.
- [ ] **Fase 4 — Quests Formais, Bestiário & Conteúdo Final:** sistema formal de missões, integração de todos os bosses (`Ethria`, `Microlord Diabolius`, `Macrolord Vastorrant`) e Bestiário completo.

---

## Pré-requisitos & Configuração

- **Rust** (Edition 2021)
- **MongoDB** (bancos utilizados: `etheris_v2_debug` ou `etheris_v2_release`)
- **Aplicação/Bot Discord** com intents `GUILD_MESSAGES` e `MESSAGE_CONTENT`

Crie um arquivo `.env` na raiz do repositório:

```env
DISCORD_TOKEN=seu_token_de_producao
DEBUG_DISCORD_TOKEN=seu_token_de_debug
DATABASE_URI=mongodb://localhost:27017
```

> O modo debug ou release do bot/banco é controlado por `etheris_common::config::DEBUG`.

---

## Comandos Úteis

```bash
# Verificar compilação de todo o workspace
cargo check --workspace

# Executar a suíte de testes
cargo test --workspace

# Iniciar o bot
cargo run -p main
```

---

## Documentação Interna

- [CONTEXT.md](file:///home/ubuntu/etheris-next/CONTEXT.md) — Mapa de crates, vocabulário de domínio e invariantes arquiteturais.
- [Especificação Etheris 2.0](file:///home/ubuntu/etheris-next/docs/superpowers/specs/2026-12-05-etheris-2-design.md) — Documento de design completo.
- [Plano da Fase 0](file:///home/ubuntu/etheris-next/docs/superpowers/plans/2026-12-05-fase-0-estabilizacao-fundacao.md) — Plano de execução da Fase 0.
