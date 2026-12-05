# Plano de Execução — Fase 4: Quests Formais, Bestiário, Bosses Finais & Balanceamento Final

**Data:** 2026-12-05  
**Especificação:** [2026-12-05-etheris-2-design.md](file:///home/ubuntu/etheris-next/docs/superpowers/specs/2026-12-05-etheris-2-design.md)  
**Status:** Concluído

---

## Tarefa 1 — `etheris_core` (100% Puro): Quests, Bestiário/Lore & Upgrades de Linhagem
- [x] Criar `etheris_core/src/bestiary.rs`: `BestiaryCategory`, `BestiaryOverview`, `compute_bestiary_overview`, catálogo `LORE_ENTRIES` (9 códices), `get_lore_entry`, `record_lore_discovery` e testes unitários.
- [x] Atualizar `etheris_core/src/lineage.rs`: adicionar `LineageUpgradeKind` (`OfflineCap` 12h→24h, `XpBonus` até +25%, `StartingOrbs` até +750 ◎), `purchase_lineage_upgrade` e testes unitários.
- [x] Criar `etheris_core/src/quests.rs`: engine pura de quests formais (`ALL_QUESTS` com 9 quests cobrindo facções, lore, mundo e todos os 6 bosses), `CharacterQuests`, pré-requisitos, entregas, desafios de Boss, idempotência de Pontos de Linhagem, `migrate_legacy_tags_to_quests` e testes unitários.
- [x] Exportar `bestiary` e `quests` em `etheris_core/src/lib.rs` e validar `cargo test -p etheris_core` + pureza via `cargo tree -p etheris_core`.

## Tarefa 2 — `etheris_database`: Persistência de Quests, `quest_service.rs` & Hooks
- [x] Adicionar `#[serde(default)] pub quests: CharacterQuests` em `CharacterModel` + teste BSON roundtrip com quests/lore/world_quests.
- [x] Atualizar `register_character` em `character_commands.rs` para conceder `starting_orbs` herdados da Linhagem.
- [x] Criar `etheris_database/src/quest_service.rs` e exportar em `lib.rs` (+ testes cross-crate de integridade de itens/dungeons/bosses/lore).
- [x] Conectar hook pós-Auto-Farm em `combat_v2_service.rs` (`settle_character_autofarm`) e validar `cargo test -p etheris_database`.

## Tarefa 3 — `etheris_rpg`: Balanceamento de Bosses, Engine de Eventos & Bosses Finais
- [x] Balancear `orsinium`, `ethria` (`resistance: 1210`, `ETHRIA_KATANA` drop 100%), `microlord_diabolius` e `macrolord_vastorrant` em `etheris_rpg/src/data/enemies/bosses.rs`.
- [x] Estender `Condition` e `ConsequenceKind` em `events/event.rs` e implementar em `events/event_controller.rs` (com migração automática de tags legadas e remoção de `println!` debug).
- [x] Migrar os 7 arquivos legados em `events/list/` (`shredder_basic.rs`, `vinizi.rs`, `corlyn.rs`, `bosses/garhyan.rs`, `bosses/agorath.rs`, `bosses/orsinium.rs`, `bosses/ethria.rs`), zerando `HasTag`/`AddTag`/`RemoveTag` em eventos.
- [x] Criar `events/list/bosses/diabolius.rs` e `events/list/bosses/vastorrant.rs`, exportar em `bosses/mod.rs` e registrar `ethria`, `diabolius` e `vastorrant` em `ALL_EVENTS` (`events/list/mod.rs`).
- [x] Integrar hooks de `on_character_enemy_defeated` e `on_character_boss_defeated` em `battle_controller.rs` e adicionar testes cross-crate em `events/list/mod.rs`.

## Tarefa 4 — `etheris_commands`: `/quests`, `/bestiario` & Integrações Finais
- [x] Criar `etheris_commands/src/quests.rs` (`/quests`: listar, detalhes, aceitar, entregar, desafiar, abandonar, concluidas).
- [x] Criar `etheris_commands/src/bestiario.rs` (`/bestiario`: inspeção de inimigos/dungeons com imunidades/drops e catálogo paginado + filtro `lore`).
- [x] Registrar `/quests` e `/bestiario` em `lib.rs` e integrar `travel.rs`, `dungeon.rs`, `read.rs`, `lineage.rs`, `register.rs`, `profile.rs`, `stats.rs` e `tutorial.rs`.

## Tarefa 5 — Documentação & Portão de Qualidade Final
- [x] Documentar plano em `docs/superpowers/plans/2026-12-05-fase-4-quests-bestiario-conteudo-final.md` e atualizar `CONTEXT.md`.
- [x] Executar `cargo check --workspace`, `cargo test --workspace`, verificação de pureza de `etheris_core`, verificação de ausência de `static mut` e tags legadas de eventos, e verificação de alcançabilidade (call-graph).
