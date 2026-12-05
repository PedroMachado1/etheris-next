# Plano de Implementação — Fase 1: Idle Offline, 9 Profissões Interconectadas, Maestria & Event Log

**Goal:** Implementar o motor determinístico de Idle Offline (12h base até 24h via Linhagem + Astrologia), as 9 profissões interconectadas com 53 nós/receitas vinculados aos biomas do mapa 3×5, Pool de Maestria permanente (10%/25%/50%/95% com sinergias cross-skill) na `AccountModel`, persistência no `CharacterModel` e os comandos Discord `/idle`, `/profissoes`, `/maestria`, `/log`, além dos hooks em `/viajar` e `/perfil`.

**Architecture:** Regras de mundo (`world`), profissões (`professions`), maestria/astrologia (`mastery`) e simulação determinística (`idle`) residem 100% em `etheris_core` sem dependência de Twilight/Discord/Data. O catálogo de novos itens reside em `etheris_data`. `etheris_database::idle_service` integra `etheris_core`, `etheris_data`, `CharacterModel` e `AccountModel`, enquanto `etheris_commands` expõe a UI Discord.

**Spec:** [2026-12-05-etheris-2-design.md](file:///home/ubuntu/etheris-next/docs/superpowers/specs/2026-12-05-etheris-2-design.md)

## Global Constraints

- `etheris_core` 100% puro (sem `twilight-*`, `etheris_discord`, `etheris_framework` ou `etheris_data`).
- Zero uso de `static mut` em todo o workspace.
- Determinismo idêntico entre `preview_idle_session` e `settle_idle_session` via PRNG leve `SplitMix64`.
- Toda liquidação de idle persiste tanto `character` quanto `account`.
- **COMMIT GATE:** Não executar `git commit`, `git push` ou tags sem pedido explícito do usuário.

---

### Tarefa 1: Expandir catálogo de itens em `etheris_data` (TDD)
- [x] Adicionar testes de unicidade (`identifier` e `display_name`) e existência/empilhamento dos 27 novos itens em [mod.rs](file:///home/ubuntu/etheris-next/etheris_data/src/items/mod.rs) (RED).
- [x] Adicionar 17 novos materiais/minérios/ervas/couros em [material.rs](file:///home/ubuntu/etheris-next/etheris_data/src/items/material.rs) e 10 peixes/comidas/poções em [consumable.rs](file:///home/ubuntu/etheris-next/etheris_data/src/items/consumable.rs) (GREEN).
- [x] Verificar via `cargo test -p etheris_data`.

### Tarefa 2: Mundo/Biomas, 9 Profissões, 53 Ações e Curva XP 1..99 em `etheris_core` (TDD)
- [x] Criar [world.rs](file:///home/ubuntu/etheris-next/etheris_core/src/world.rs) com `BiomeKind`, `RegionId` (15 regiões, bônus de cidade em `Metrolis`/`SwordTown` e Astrologia em `Ethergrove`/`Starbreeze`).
- [x] Criar [professions.rs](file:///home/ubuntu/etheris-next/etheris_core/src/professions.rs) com curva XP 1..99, `ProfessionKind` (9 profissões), `ALL_PROFESSION_ACTIONS` (53 ações reais conectando Coleta → Produção + Astrologia), `CharacterProfessions` e testes unitários.
- [x] Exportar `world` e `professions` em [lib.rs](file:///home/ubuntu/etheris-next/etheris_core/src/lib.rs).

### Tarefa 3: Maestria, Pool 10/25/50/95%, Sinergias Cross-Skill & Astrologia em `etheris_core` (TDD)
- [x] Criar [mastery.rs](file:///home/ubuntu/etheris-next/etheris_core/src/mastery.rs) com `MasteryCheckpoint`, `add_mastery_xp`, `spend_mastery_pool`, `compute_astrology_bonuses`, `effective_offline_cap_hours` (12h..24h), `compute_action_modifiers`, todas as 9 sinergias de 95% e 5 testes unitários.
- [x] Exportar `mastery` em [lib.rs](file:///home/ubuntu/etheris-next/etheris_core/src/lib.rs).

### Tarefa 4: Motor Determinístico de Idle Offline em `etheris_core` (TDD)
- [x] Criar [idle.rs](file:///home/ubuntu/etheris-next/etheris_core/src/idle.rs) com `ActiveIdleSession`, `IdleError`, `IdleStopReason`, `IdleSettleMode`, `IdleSettlementReport`, `start_idle_session`, `preview_idle_session`, `settle_idle_session` e 8 testes unitários.
- [x] Exportar `idle` em [lib.rs](file:///home/ubuntu/etheris-next/etheris_core/src/lib.rs) e validar pureza via `cargo tree -p etheris_core`.

### Tarefa 5: Persistência em `CharacterModel` + `idle_service` + Integridade Cross-Crate (TDD)
- [x] Adicionar `professions`, `active_idle`, `inventory_stock_map` e teste de roundtrip BSON em [character_model.rs](file:///home/ubuntu/etheris-next/etheris_database/src/character_model.rs).
- [x] Criar [idle_service.rs](file:///home/ubuntu/etheris-next/etheris_database/src/idle_service.rs) com conversão de regiões/biomas, `preview_character_idle`, `settle_character_idle`, `start_character_idle` atômico e testes cross-crate.
- [x] Exportar `idle_service` em [lib.rs](file:///home/ubuntu/etheris-next/etheris_database/src/lib.rs) e validar via `cargo test -p etheris_database`.

### Tarefa 6: Comandos Discord, Hooks em `/viajar` e `/perfil` & Verificação Final
- [x] Criar subcomandos `/idle status`, `/idle iniciar`, `/idle resgatar`, `/idle parar` em [mod.rs](file:///home/ubuntu/etheris-next/etheris_commands/src/idle/mod.rs).
- [x] Criar `/profissoes` ([professions.rs](file:///home/ubuntu/etheris-next/etheris_commands/src/professions.rs)), `/maestria` ([mastery.rs](file:///home/ubuntu/etheris-next/etheris_commands/src/mastery.rs)) e `/log` ([event_log.rs](file:///home/ubuntu/etheris-next/etheris_commands/src/event_log.rs)).
- [x] Integrar auto-resgate ao viajar em [travel.rs](file:///home/ubuntu/etheris-next/etheris_commands/src/travel.rs), exibir idle ativo em [profile.rs](file:///home/ubuntu/etheris-next/etheris_commands/src/profile.rs) e registrar tudo em [lib.rs](file:///home/ubuntu/etheris-next/etheris_commands/src/lib.rs).
- [x] Rodar verificação completa (`cargo check --workspace`, `cargo test --workspace`, `cargo tree -p etheris_core`, `grep "static mut"` e checagem de call-graph).
