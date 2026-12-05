# Plano de Implementação — Fase 2: Equipamentos 8 Slots, Forja, Refino, Encantamentos & Relíquias

**Goal:** Implementar o sistema de Equipamentos em 8 slots (`MainHand`, `OffHand`, `Head`, `Chest`, `Legs`, `Boots`, `Ring`, `Amulet`) 100% isolado dos cosméticos em `character.appearance`, com 38 novos itens empilháveis no inventário + as 8 armas legadas, forja pelas profissões (Ferraria / Alquimia & Artesanato), refino `+1..+5`, 6 encantamentos, 6 Relíquias de Boss integradas ao Baú de Relíquias (3 slots), comparação de gear (`EquipmentDelta`), integração segura em `FighterData`/`BattleApi`/`BattleController` e comandos Discord `/equipamentos`, `/forjar`, `/refinar`, `/equipar`, `/desequipar`, `/reliquias` e `/perfil`.

**Architecture:** Toda a definição de slots, catálogo de gear (`ALL_EQUIPMENT`), estatísticas (`GearStats`), deltas (`EquipmentDelta`), custos de forja/refino/encantamento, templates de Relíquias (`ALL_RELIC_TEMPLATES`) e mutações puras sobre `EquipmentLoadout` residem em `etheris_core::equipment` sem nenhuma dependência de Discord/Twilight/`etheris_data`. `etheris_data` cadastra os 38 itens empilháveis e atualiza as lojas das cidades. `etheris_database` persiste `equipment`, `upgraded_gear`, `relic_bag` e fornece `equipment_service` transacional com testes cross-crate. `etheris_rpg` integra atributos e passivos sem inflacionar `.max` no banco e concede Relíquias de Boss ao vencer. `etheris_commands` expõe a interface Discord.

**Spec:** [2026-12-05-etheris-2-design.md](file:///home/ubuntu/etheris-next/docs/superpowers/specs/2026-12-05-etheris-2-design.md)

## Global Constraints

- `etheris_core` 100% puro (sem `twilight-*`, `etheris_discord`, `etheris_framework` ou `etheris_data`).
- Zero uso de `static mut` em todo o workspace.
- Cosméticos 100% isolados em `character.appearance`.
- Peças base empilháveis (`stackable: true`); peças refinadas (`+1..+5`) ou encantadas preservadas em `character.upgraded_gear`; Relíquias em `character.relic_bag` ou no cofre permanente `AccountState.relic_vault`.
- Nunca inflacionar `character.stats.*.max` ao salvar batalha (`scale_attribute_with_bonus` / `unscale_attribute_to_base`).
- **COMMIT GATE:** Não executar `git commit`, `git push` ou tags sem pedido explícito do usuário.

---

### Tarefa 1: Catálogo de 38 Equipamentos Empilháveis em `etheris_data` (TDD)
- [x] Adicionar `ItemTag::Equipment` em [item.rs](file:///home/ubuntu/etheris-next/etheris_data/src/items/item.rs).
- [x] Criar [equipment.rs](file:///home/ubuntu/etheris-next/etheris_data/src/items/equipment.rs) com os 38 itens empilháveis (MainHand, OffHand, Head, Chest, Legs, Boots, Ring, Amulet).
- [x] Registrar em [mod.rs](file:///home/ubuntu/etheris-next/etheris_data/src/items/mod.rs), adicionar `test_phase_2_equipment_items_exist_and_are_stackable` e incluir peças iniciais nas lojas em [city_shops.rs](file:///home/ubuntu/etheris-next/etheris_data/src/world/city_shops.rs).
- [x] Verificar via `cargo test -p etheris_data`.

### Tarefa 2: Motor Puro de Equipamentos, Refino, Encantamentos & Relíquias em `etheris_core` (TDD)
- [x] Criar [equipment.rs](file:///home/ubuntu/etheris-next/etheris_core/src/equipment.rs) com `CombatStyle`, `EquipmentSlot`, `GearStats`, `EquipmentDelta`, `EnchantmentKind`, `RelicPassive`, `RelicTemplate`/`ALL_RELIC_TEMPLATES`, `EquipmentRecipe`, `EquipmentDefinition`/`ALL_EQUIPMENT`, `RefineCost`/`refine_cost`, `EquippedGear`, `EquippedItem`, `EquipmentLoadout`, `EquipmentError` e >= 10 testes unitários.
- [x] Estender `RelicInstance` retrocompatível em [account.rs](file:///home/ubuntu/etheris-next/etheris_core/src/account.rs) (`slot`, `stats`, `passive` com `#[serde(default)]`).
- [x] Exportar `equipment` em [lib.rs](file:///home/ubuntu/etheris-next/etheris_core/src/lib.rs) e verificar pureza via `cargo tree -p etheris_core` e `cargo test -p etheris_core`.

### Tarefa 3: Persistência e Serviço Transacional em `etheris_database` (TDD)
- [x] Adicionar `equipment`, `upgraded_gear`, `relic_bag` com `#[serde(default)]` e teste de roundtrip BSON em [character_model.rs](file:///home/ubuntu/etheris-next/etheris_database/src/character_model.rs) + atualizar teste em [account_model.rs](file:///home/ubuntu/etheris-next/etheris_database/src/account_model.rs).
- [x] Criar [equipment_service.rs](file:///home/ubuntu/etheris-next/etheris_database/src/equipment_service.rs) com `boss_kind_to_key`, `equip_character_item`, `unequip_character_slot`, `unequip_all_character_equipment`, `forge_character_equipment`, `refine_character_slot`, `enchant_character_slot`, `deposit_relic_to_vault`, `withdraw_relic_from_vault`, `compare_item_with_loadout` e os 7 testes unitários + integridade cross-crate.
- [x] Exportar `equipment_service` em [lib.rs](file:///home/ubuntu/etheris-next/etheris_database/src/lib.rs) e validar via `cargo test -p etheris_database`.

### Tarefa 4: Integração de Equipamentos, Refino e Relíquias no Combate (`etheris_rpg`) (TDD)
- [x] Atualizar [fighter_data.rs](file:///home/ubuntu/etheris-next/etheris_rpg/src/combat/fighter_data.rs) com `gear_stats`, `relic_passives`, `scale_attribute_with_bonus`, `unscale_attribute_to_base` e `power_level`.
- [x] Atualizar [ether_shadow.rs](file:///home/ubuntu/etheris-next/etheris_rpg/src/skills/list/ether_shadow.rs), [garhyan_rat_summon.rs](file:///home/ubuntu/etheris-next/etheris_rpg/src/skills/list/specific/garhyan_rat_summon.rs) e [tenku_kikan.rs](file:///home/ubuntu/etheris-next/etheris_rpg/src/skills/list/tenku_kikan.rs).
- [x] Atualizar [fighter.rs](file:///home/ubuntu/etheris-next/etheris_rpg/src/combat/fighter.rs), [battle.rs](file:///home/ubuntu/etheris-next/etheris_rpg/src/combat/battle.rs), [api.rs](file:///home/ubuntu/etheris-next/etheris_rpg/src/util/api.rs) (bônus de ataque, crítico, mitigação defensiva, Lifesteal/BleedOnHit/ElementalWard/OverloadDampening) e [battle_controller.rs](file:///home/ubuntu/etheris-next/etheris_rpg/src/controller/battle_controller.rs) (unscale ao salvar, drop de Relíquia de Boss).
- [x] Validar via `cargo test -p etheris_rpg`.

### Tarefa 5: Comandos Discord (`/equipamentos`, `/forjar`, `/refinar`, `/equipar`, `/desequipar`, `/reliquias`, `/perfil`)
- [x] Criar [equipment.rs](file:///home/ubuntu/etheris-next/etheris_commands/src/equipment.rs) (`/equipamentos`).
- [x] Criar [forge.rs](file:///home/ubuntu/etheris-next/etheris_commands/src/forge.rs) (`/forjar`).
- [x] Criar [refine.rs](file:///home/ubuntu/etheris-next/etheris_commands/src/refine.rs) (`/refinar`).
- [x] Atualizar [equip.rs](file:///home/ubuntu/etheris-next/etheris_commands/src/equip.rs) (`/equipar`), [unequip.rs](file:///home/ubuntu/etheris-next/etheris_commands/src/unequip.rs) (`/desequipar`), [relics.rs](file:///home/ubuntu/etheris-next/etheris_commands/src/relics.rs) (`/reliquias`) e [profile.rs](file:///home/ubuntu/etheris-next/etheris_commands/src/profile.rs) (`/perfil`).
- [x] Registrar novos comandos em [lib.rs](file:///home/ubuntu/etheris-next/etheris_commands/src/lib.rs).

### Tarefa 6: Documentação & Auditoria Final
- [x] Atualizar [CONTEXT.md](file:///home/ubuntu/etheris-next/CONTEXT.md).
- [x] Marcar checkboxes deste plano e rodar verificação completa (`cargo check --workspace`, `cargo test --workspace`, `cargo tree -p etheris_core`, `grep -rn "static mut"`, alcançabilidade de call-graph).
