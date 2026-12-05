# Plano de Implementação — Fase 3: Combate 2.0, Dungeons, Slayer & Auto-Farm

**Data:** 2026-12-05  
**Especificação:** [2026-12-05-etheris-2-design.md](file:///home/ubuntu/etheris-next/docs/superpowers/specs/2026-12-05-etheris-2-design.md)  
**Status:** Concluído

---

## Tarefa 1 — `etheris_data`: 4 Equipamentos de Proteção Ambiental Slayer
- [x] Adicionar 4 equipamentos empilháveis (`ItemTag::Equipment`) em `etheris_data/src/items/equipment.rs`: `SLAYER_MIASMA_MASK`, `SLAYER_DESERT_VEIL`, `SLAYER_FROST_CLOAK`, `SLAYER_ETHER_LANTERN` (total `144` itens em `etheris_data`, `42` em `equipment::ALL_ITEMS`).
- [x] Adicionar `test_phase_3_slayer_protection_equipment_exist_and_are_stackable` em `etheris_data/src/items/mod.rs`.
- [x] Verificar `cargo test -p etheris_data`.

## Tarefa 2 — `etheris_core` (100% Puro): Combate 2.0, Dungeons, Slayer & Auto-Farm
- [x] Criar `etheris_core/src/combat_v2.rs`: Triângulo de Estilos (`Melee > Ranged > Ether > Melee`, `+20%`/`-15%`), `CharacterCombatStyles`, Barreira (`apply_barrier_absorption`), 6 Anomalias (`BattleAnomaly`), 6 Bênçãos de Éter (`EtherBlessingKind`, `ActiveBlessings`, teto `2`), helper de Bestiário (`record_bestiary_victory`), e testes unitários.
- [x] Atualizar `etheris_core/src/equipment.rs`: adicionar os 4 equipamentos Slayer em `ALL_EQUIPMENT` (`50` definições), `anomaly_protections()` e `protects_against()` em `EquipmentLoadout`, e testes.
- [x] Criar `etheris_core/src/dungeons.rs`: 5 Dungeons (3–5 ondas + Boss final), `ActiveDungeonRun`, `DungeonError`, e testes unitários.
- [x] Criar `etheris_core/src/slayer.rs`: 4 tiers, 20 alvos (`ALL_SLAYER_TARGETS`), loja de 7 itens (`ALL_SLAYER_SHOP_ITEMS`), contratos, streak e testes unitários.
- [x] Criar `etheris_core/src/autofarm.rs`: simulador determinístico (`SplitMix64`), Auto-Eat, trava anti-permadeath por padrão (`!risky_mode`) e modo arriscado opt-in (`+25%` orbs, `+20%` chance drops), teto offline `12h–24h`, e testes unitários.
- [x] Exportar novos módulos em `etheris_core/src/lib.rs`, rodar `cargo test -p etheris_core` e verificar pureza via `cargo tree -p etheris_core`.

## Tarefa 3 — `etheris_database`: Persistência & Serviços Transacionais da Fase 3
- [x] Adicionar `#[serde(default)]` em `CharacterModel`: `combat_styles`, `active_blessings`, `slayer`, `active_dungeon`, `active_autofarm` + teste de roundtrip BSON.
- [x] Atualizar `assert_eq!(ALL_EQUIPMENT.len(), 50)` em `etheris_database/src/equipment_service.rs`.
- [x] Criar `etheris_database/src/combat_v2_service.rs` e exportar em `etheris_database/src/lib.rs` (Bênçãos, Slayer, Dungeons, Auto-Farm + testes unitários e integridade cross-crate).
- [x] Verificar `cargo test -p etheris_database`.

## Tarefa 4 — `etheris_rpg`: Integração Combate 2.0 no Engine Tático
- [x] Atualizar `FighterData`, `Fighter`, os 3 summons e `Battle` (estilo, Barreira, Bênçãos, Anomalias, dreno de éter/turno).
- [x] Atualizar `BattleApi` (`util/api.rs`): triângulo, nível de estilo, Bênçãos, Anomalias, bônus Slayer, absorção de Barreira, redução de sobrecarga com `ArcaneSurge`, testes + teste cross-crate de `ALL_DUNGEONS`/`ALL_SLAYER_TARGETS` vs `ALL_ENEMIES`.
- [x] Atualizar `controller_helper.rs` (renderização de estilo/barreira/bênçãos + `tick_cycle` de anomalias) e `battle_controller.rs` (`Attack`, anomalias na arena, XP de estilo, Bestiário e progresso Slayer em `finish_battle`).
- [x] Verificar `cargo test -p etheris_rpg`.

## Tarefa 5 — `etheris_commands`: `/bencaos`, `/dungeon`, `/slayer`, `/autofarm` + `/perfil` & `/estatísticas`
- [x] Criar `etheris_commands/src/bencaos.rs` (`/bencaos`).
- [x] Criar `etheris_commands/src/dungeon.rs` (`/dungeon` com loop de ondas e Checkpoint interativo).
- [x] Criar `etheris_commands/src/slayer.rs` (`/slayer` + loja).
- [x] Criar `etheris_commands/src/autofarm/` (`status`, `iniciar`, `resgatar`, `parar`, com bloqueio mútuo com `/idle`, confirmação de modo arriscado e morte idempotente se morrer no modo arriscado).
- [x] Atualizar `etheris_commands/src/idle/idle_start.rs` para bloquear se `active_autofarm` estiver ativo.
- [x] Atualizar `/perfil` e `/estatísticas` e registrar todos os comandos em `etheris_commands/src/lib.rs`.

## Tarefa 6 — Documentação & Portão de Qualidade Final
- [x] Atualizar checklist deste plano e atualizar `CONTEXT.md`.
- [x] Executar `cargo check --workspace`, `cargo test --workspace`, verificação de pureza de `etheris_core`, `grep -rn "static mut"` e verificação de alcançabilidade (call-graph).
