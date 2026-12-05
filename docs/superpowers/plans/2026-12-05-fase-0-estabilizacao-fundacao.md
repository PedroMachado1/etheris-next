# Plano de Implementação — Fase 0: Estabilização & Fundação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Estabilizar o workspace atual (removendo código morto e corrigindo todos os bugs críticos mapeados), criar o crate puro `etheris_core` com `AccountState`/Linhagem/Herança/Baú de Relíquias/Event Log, integrá-lo ao MongoDB (`accounts`) e conectá-lo ao fluxo do bot Discord.

**Architecture:** Criar `etheris_core` como crate 100% livre de Twilight/Discord para abrigar as regras de conta permanente e linhagem, integrando-o ao `etheris_database` (coleção `accounts` + vínculo em `CharacterModel`) e aos adaptadores em `etheris_commands`, `etheris_rpg` e `main`. Antes de introduzir as camadas novas, limpar os módulos mortos herdados do beta e eliminar todos os bugs críticos identificados no mapeamento.

**Tech Stack:** Rust 2021, `tokio`, `mongodb 2.8`, `bson 2.8.1`, `serde`, `chrono`, `once_cell`, `twilight-* 0.15.4` (apenas nos crates de interface Discord).

**Spec:** [2026-12-05-etheris-2-design.md](file:///home/ubuntu/etheris-next/docs/superpowers/specs/2026-12-05-etheris-2-design.md)

## Global Constraints

- `etheris_core` não pode ter nenhuma dependência de `twilight-*`, `etheris_discord` ou `etheris_framework`.
- Toda regra nova deve ser testada com testes unitários executáveis via `cargo test --workspace`.
- Reset Limpo (Etheris 2.0): bancos MongoDB passam a ser `etheris_v2_debug` e `etheris_v2_release`; não manter retrocompatibilidade com dados antigos nem ressuscitar `building`/`jobs`.
- `AccountModel` usa coleção `accounts` com índice único `{ "user_id": 1 }`; `relic_vault` tem teto de **3 slots**; `EventLog` tem teto rotativo FIFO de **50 entradas**.
- Zero uso de `static mut` no código.
- **COMMIT GATE:** Não executar comandos `git commit`, `git push` ou tags sem pedido explícito do usuário.

## Review Focus

1. **Idempotência de `record_character_death`:** chamar o serviço duas vezes para o mesmo `character_id` (ex.: morte detectada em batalha e depois em middleware) não pode duplicar entrada em `fallen_characters`, incrementar `generation` duas vezes nem duplicar `lineage_points`.
2. **Baú de Relíquias cheio e índices inválidos:** tentar guardar uma 4ª relíquia (`len == 3`) ou retirar índice fora do intervalo (`>= len`) deve retornar `Err(LineageError::...)` sem alterar `relic_vault`.
3. **Cap FIFO do `EventLog`:** inserir a 51ª entrada deve descartar exatamente a entrada mais antiga e manter 50 itens em ordem cronológica.
4. **`internal_remove_item` em itens não empilháveis:** remover `quantity` maior do que a quantidade disponível de itens não empilháveis (ex.: 5 pedidos quando há apenas 2 entradas `quantity: 1`) deve remover todas as entradas existentes sem panic ou underflow.
5. **`Emoji::new` com strings malformadas/curtas:** inputs como `""`, `":"`, `"<a:>"`, `"<a:x>"` não podem causar panic por slice fora dos limites nem índice inválido.

---

### Task 1: Workspace, Limpeza de Código Morto & Stub `etheris_core`

**Files:**
- Modify: `Cargo.toml:1-31`
- Create: `etheris_core/Cargo.toml`
- Create: `etheris_core/src/lib.rs`
- Delete: `etheris_framework/src/framework.rs`, `etheris_database/src/building.rs`, `etheris_data/src/building.rs`, `etheris_data/src/jobs.rs`
- Modify: `etheris_framework/src/lib.rs:1-22`, `etheris_framework/src/command.rs:5-15`, `etheris_framework/Cargo.toml:1-22`
- Modify: `etheris_macros/src/command.rs:75-100`
- Modify: `etheris_database/src/lib.rs:1-6`, `etheris_database/Cargo.toml:1-23`
- Modify: `etheris_data/src/lib.rs:1-15`, `etheris_data/Cargo.toml:1-16`
- Modify: `etheris_commands/src/macros.rs:32-115`, `etheris_commands/src/lib.rs:9`, `etheris_commands/Cargo.toml`
- Modify: `etheris_discord/Cargo.toml`, `etheris_common/Cargo.toml`, `main/Cargo.toml`

**Interfaces:**
- Consumes: Workspace crates existentes.
- Produces: Crate `etheris_core` compilável no workspace, `CommandConfig { pub character_required: bool }`, workspace livre dos módulos legados `building`, `jobs`, `Framework`, `city_required` e dependências não usadas.

- [x] **Step 1: Atualizar `Cargo.toml` raiz e criar o stub de `etheris_core`**

Adicionar `"./etheris_framework"` e `"./etheris_core"` em `[workspace] members` no `Cargo.toml` raiz. Criar `etheris_core/Cargo.toml` dependendo apenas de `etheris_common`, `etheris_data`, `serde`, `chrono`, `anyhow` e `thiserror`/`rand` (sem nenhuma dependência Discord) e `etheris_core/src/lib.rs` com um módulo vazio e teste smoke `fn workspace_stub_compiles()`.

- [x] **Step 2: Remover módulos e símbolos mortos**

Excluir `etheris_framework/src/framework.rs`, `etheris_database/src/building.rs`, `etheris_data/src/building.rs`, `etheris_data/src/jobs.rs` e suas exportações em `lib.rs`. Remover `pub city_required: bool` de `CommandConfig` (`etheris_framework/src/command.rs`) e sua geração em `etheris_macros/src/command.rs`. Remover `parse_city_from_character!` e `parse_city_from_name!` de `etheris_commands/src/macros.rs`, limpar o warning `unused_parens` em `etheris_commands/src/lib.rs:9` e remover dependências não usadas nos `Cargo.toml` listados.

- [x] **Step 3: Verificar compilação e testes**

Run: `cargo check --workspace && cargo test --workspace`
Expected: PASS sem erros e sem referências a `building`, `jobs`, `Framework` ou `city_required`.

---

### Task 2: Bugs Críticos em `etheris_data` e `etheris_discord` (TDD)

**Files:**
- Modify: `etheris_data/src/items/tool.rs:5-7,117-144`
- Modify: `etheris_data/src/items/consumable.rs:1-60` (e constante `POPCORN`)
- Modify: `etheris_data/src/skill_kind.rs:68-115`
- Modify: `etheris_data/src/util.rs:3-65`
- Modify: `etheris_discord/src/util/emoji.rs:53-76`

**Interfaces:**
- Consumes: `etheris_data::items::{get_item, get_item_by_weapon, recipes::get_item_by_recipe, recipes::Ingredient}`, `etheris_data::weapon::WeaponKind`, `etheris_data::skill_kind::SkillKind`, `etheris_data::util::{translate, untranslate}`, `etheris_discord::Emoji`.
- Produces: Lookup consistente para `ethria_katana`/`katana`, `popcorn`, `SkillKind::BloodSpear`, cifra bijetora e parser `Emoji::new` seguro.

- [x] **Step 1: Escrever os testes que falham**

Em `etheris_data/src/items/mod.rs` (`#[cfg(test)] mod tests`), `etheris_data/src/skill_kind.rs`, `etheris_data/src/util.rs` e `etheris_discord/src/util/emoji.rs`:

```rust
// etheris_data/src/items/mod.rs
#[test]
fn test_katana_and_popcorn_integrity() {
    let katana = get_item_by_weapon(WeaponKind::Katana);
    assert_eq!(katana.identifier, "katana");
    let ethria = get_item_by_weapon(WeaponKind::EthriaKatana);
    assert_eq!(ethria.identifier, "ethria_katana");
    assert!(get_item("ethria_katana").is_some());
    assert!(get_item("popcorn").is_some());
    let crafted = recipes::get_item_by_recipe(&[
        recipes::Ingredient::new("corn", 1),
        recipes::Ingredient::new("salt", 1),
    ]);
    assert_eq!(crafted.map(|(i, _, _)| i.identifier), Some("popcorn"));
}

// etheris_data/src/skill_kind.rs
#[test]
fn test_skill_list_contains_blood_spear() {
    assert!(SkillKind::list().contains(&SkillKind::BloodSpear));
}

// etheris_data/src/util.rs
#[test]
fn test_cipher_roundtrip_all_alphabet() {
    let input = "abcdefghijklmnopqrstuvwxyz-";
    assert_eq!(untranslate(&translate(input)), input);
}

// etheris_discord/src/util/emoji.rs
#[test]
fn test_emoji_new_animated_and_malformed() {
    assert_eq!(
        Emoji::new("<a:fire:123456>"),
        Emoji::from_animated_emote(Some("fire"), 123456)
    );
    for raw in ["", ":", "<a:>", "<a:x>"] {
        let _ = Emoji::new(raw);
    }
}
```

- [x] **Step 2: Rodar testes para confirmar falha**

Run: `cargo test -p etheris_data -p etheris_discord`
Expected: FAIL (panic em `get_item_by_weapon(WeaponKind::Katana)`, `BloodSpear` ausente, colisão `d`/`l` em `untranslate`, e `"fi"` truncado para `"re"` + panic em `<a:>`).

- [x] **Step 3: Aplicar correções nos 4 pontos**

- `etheris_data/src/items/tool.rs`: adicionar `ETHRIA_KATANA` em `ALL_ITEMS`; atribuir `weapon: Some(WeaponKind::Katana)` em `KATANA` e `weapon: Some(WeaponKind::EthriaKatana)` em `ETHRIA_KATANA`.
- `etheris_data/src/items/consumable.rs`: criar `pub const POPCORN: Item` (`identifier: "popcorn"`, `display_name: "Pipoca"`, `emoji: Emoji::from_unicode("🍿")`, `CONSUMABLE_TAGS`, `consumption_properties` leves) e incluí-lo em `consumable::ALL_ITEMS`.
- `etheris_data/src/skill_kind.rs`: incluir `Self::BloodSpear` em `SkillKind::list()`.
- `etheris_data/src/util.rs`: substituir o segundo `'j'` em `LANGUAGE_CHARSET` por `'ϑ'` para garantir 28 símbolos únicos.
- `etheris_discord/src/util/emoji.rs`: em `strip_prefix("a:")` não fatiar `s[2..]`; fazer `let parts: Vec<&str> = s.split(':').collect();` e, se `parts.len() < 2`, retornar `Emoji::from_unicode(s)`. Fazer a mesma checagem de `parts.len() >= 2` no branch não animado.

- [x] **Step 4: Rodar testes para confirmar sucesso**

Run: `cargo test -p etheris_data -p etheris_discord`
Expected: PASS em todos os testes de ambos os crates.

---

### Task 3: Bugs Críticos na Engine de Combate (`etheris_rpg`) (TDD)

**Files:**
- Modify: `etheris_rpg/src/controller/controller_helper.rs:86-143,286-308,366-376,479-518`
- Modify: `etheris_rpg/src/controller/battle_controller.rs:825-866`
- Modify: `etheris_rpg/src/skills/list/atomic_hollow.rs:32-40`
- Modify: `etheris_rpg/src/skills/list/pyrotransmutation.rs:55-75`
- Modify: `etheris_rpg/src/skills/list/intimidation.rs:23-42`
- Modify: `etheris_rpg/src/util/api.rs:219-227,307-343,366-412,440-460`

**Interfaces:**
- Consumes: `BattleApi`, `BattleController`, `Fighter`, `Skill`.
- Produces: Helpers puros `pub(crate) fn calculate_bad_accuracy_prob(accuracy: u8) -> Probability`, `pub(crate) fn calculate_falling_probability(balance: u8, potency: u8, culprit_pl: i64, target_pl: i64, target_composure: Composure) -> f64`, e `pub(crate) fn resolve_crystal_battle_effect(identifier: &str)` para testar efeitos e evitar regressões.

- [x] **Step 1: Escrever testes unitários das regras corrigidas**

Em `etheris_rpg/src/util/api.rs` e `etheris_rpg/src/skills/list/pyrotransmutation.rs` (`#[cfg(test)] mod tests`):

```rust
// api.rs tests
#[test]
fn test_falling_probability_clamped_and_accuracy_formula() {
    let p = calculate_falling_probability(0, 90, 500, 100, Composure::OnAir(1));
    assert!((0.0..=1.0).contains(&p));
    assert_eq!(calculate_bad_accuracy_prob(100).value(), 5);
    assert_eq!(calculate_bad_accuracy_prob(90).value(), 15);
}

#[test]
fn test_crystal_identifier_matching() {
    assert!(matches!(resolve_crystal_battle_effect("invigorating_crystal"), Some(_)));
    assert!(matches!(resolve_crystal_battle_effect("intelligence_crystal"), Some(_)));
    assert!(resolve_crystal_battle_effect("Cristal Revigorante").is_none());
}

// pyrotransmutation.rs test
#[test]
fn test_pyrotransmutation_turn_zero_no_underflow() {
    let mut skill = Pyrotransmutation { turn_count: 0, active: true };
    assert!(skill.finish_cycle_step()); // retorna true e mantém turn_count == 0 sem panic
    assert!(!skill.active);
    assert_eq!(skill.turn_count, 0);
}
```

- [x] **Step 2: Rodar testes para confirmar falha**

Run: `cargo test -p etheris_rpg`
Expected: FAIL porque as funções/correções ainda não existem.

- [x] **Step 3: Implementar as correções em `etheris_rpg`**

- `controller_helper.rs:370`: trocar `fighter.flags.intersects(FighterFlags::RISKING_LIFE);` por `fighter.flags.insert(FighterFlags::RISKING_LIFE);`.
- `controller_helper.rs:479-518`: mover o loop `passive_on_cycle` para fora do `for fighter_index in fighters` para executar uma única vez por ciclo (`O(N)` em vez de `O(N²)`).
- `controller_helper.rs:86-143,286-308`: remover multiplicação prévia por `immunity_dmg_multiplier` em `Flaming`, `Burning` e `Poisoned` (já aplicada em `apply_damage`) e preencher `culprit: effect.culprit` nos `DamageSpecifier`.
- `battle_controller.rs:826-866`: trocar `match item.display_name` por `match item.identifier`, chamar `remove_item(item, 1)` após consumir `invigorating_crystal` e `intelligence_crystal`, reutilizando helper `resolve_crystal_battle_effect`.
- `atomic_hollow.rs:36-37`: remover `api.fighter_mut().ether.value -= cost;` (o `BattleController` já desconta `use_cost.ether`).
- `pyrotransmutation.rs:55-74`: extrair lógica pura de transição para `finish_cycle_step(&mut self) -> bool` e retornar `Ok(())` no `turn_count == 0` para não decrementar abaixo de `0`.
- `intimidation.rs:39`: substituir a expressão `format!(...)` descartada por `api.emit_message(format!(...));`.
- `util/api.rs`:
  - Em `overload >= 500.0` (L219-227), marcar `fighter.is_defeated = true` e `fighter.killed_by = Some(target_index)`.
  - Mover bônus de `Composure::OnAir` (`accuracy.saturating_add(15)`) para **antes** da checagem `damage.accuracy < u8::MAX`, e corrigir `bad_accuracy_prob` usando `calculate_bad_accuracy_prob(damage.accuracy)` (`105u8.saturating_sub(accuracy)` sem somar `+15` por `target.balance > 80`).
  - Usar `calculate_falling_probability(...).clamp(0.0, 1.0)` antes de `rng.gen_bool`.
  - Em L446 (levantar aproveitando erro), setar `Composure::Standing` em vez de `Composure::OnGround`.

- [x] **Step 4: Rodar testes**

Run: `cargo test -p etheris_rpg`
Expected: PASS com zero warnings de `unused_must_use` em `intimidation.rs`.

---

### Task 4: Concorrência, Refill, Comandos & Inventário no Banco (TDD)

**Files:**
- Modify: `etheris_commands/src/explore.rs:1-85`
- Modify: `main/src/main.rs:50-77`
- Modify: `etheris_database/src/character_commands.rs:127-169`
- Modify: `etheris_database/src/character_model.rs:574-583,675-691`
- Modify: `etheris_commands/src/hunt.rs:92-111`
- Modify: `etheris_commands/src/meditate.rs:40-44,121,143-150`
- Modify: `etheris_commands/src/send/send_orbs.rs:15-31`
- Modify: `etheris_commands/src/send/send_item.rs:5-36`
- Modify: `etheris_commands/src/allocate.rs:25-100`
- Modify: `etheris_commands/src/equip.rs:77-85`
- Modify: `etheris_commands/src/usecmd.rs:169-215`

**Interfaces:**
- Consumes: `CharacterModel::{add_recipe, remove_item, add_item}`, `CharacterCommands::{get_orbs_ranking, get_pl_ranking}`.
- Produces: Remoção segura de múltiplos itens não empilháveis, deduplicação de receitas, loop de refill resiliente, `/explorar` sem `unsafe`, `/caçar` e `/meditar` cobrando AP, e bloqueio de auto-envio.

- [x] **Step 1: Escrever testes unitários em `etheris_database/src/character_model.rs`**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_internal_remove_non_stackable_items_and_over_remove() {
        let mut inv = vec![
            InventoryItem { identifier: "recipe_book".into(), quantity: 1, values: Default::default() },
            InventoryItem { identifier: "recipe_book".into(), quantity: 1, values: Default::default() },
        ];
        internal_remove_item(&mut inv, items::special::RECIPE_BOOK, 5);
        assert!(inv.is_empty());
    }

    #[test]
    fn test_add_recipe_deduplicates() {
        let mut inv = vec![InventoryItem {
            identifier: "recipe_book".into(),
            quantity: 1,
            values: ItemValues { values: vec![ItemValue::Recipes(vec![])] },
        }];
        // simular add_recipe duas vezes para "bread" -> len == 1
    }
}
```

- [x] **Step 2: Rodar teste para confirmar falha**

Run: `cargo test -p etheris_database`
Expected: FAIL porque `internal_remove_item` remove apenas 1 entrada e `add_recipe` duplica `"bread"`.

- [x] **Step 3: Aplicar correções em `etheris_database`, `main` e `etheris_commands`**

- `etheris_database/src/character_model.rs`:
  - Em `internal_remove_item`, decrementar `remaining = quantity` em loop enquanto houver entradas correspondentes e `remaining > 0` (removendo entradas zeradas).
  - Em `add_recipe`, verificar `!recipes.iter().any(|r| r == recipe.output)` antes de dar `push`.
- `etheris_database/src/character_commands.rs`: incluir `"alive": true` no filtro de `get_orbs_ranking` e `get_pl_ranking`.
- `etheris_commands/src/explore.rs`: trocar `static mut USERS_EXPLORING` por `static USERS_EXPLORING: Lazy<std::sync::Mutex<HashSet<Id<UserMarker>>>> = Lazy::new(|| std::sync::Mutex::new(HashSet::new()));` e remover todo `unsafe` (usando `.lock().unwrap()` com guarda curta antes dos `.await`).
- `main/src/main.rs`: tratar erro de `get_all_refilled_characters().await` com `match` (`eprintln!` + `continue`); mover `character.action_points = character.max_action_points;` para fora do `if character.settings.is_notifications_enabled`, mantendo apenas `send_notification` dentro do `if`.
- `etheris_commands/src/hunt.rs`: após confirmar encontro válido (antes de `prompt_encounter`), descontar `1` de `character.action_points` e salvar.
- `etheris_commands/src/meditate.rs`: antes de iniciar a batalha, descontar `3` de `character.action_points` e salvar; no bloco de derrota (`else`), somar `knowledge_xp` e `intelligence_xp` antes de `save(character)`.
- `etheris_commands/src/send/send_orbs.rs` & `send_item.rs`: bloquear `user.id == author.id` com resposta efêmera de erro; corrigir as descrições copy-paste de `send_item.rs`.
- `etheris_commands/src/allocate.rs`: checar `MAX_ALLOCATIONS` apenas quando o item ainda não existe em `battle_inventory`, e validar `quantity <= MAX_ITEM_AMOUNT` também na primeira alocação.
- `etheris_commands/src/equip.rs`: se o cosmético anterior (`face_cosmetic`/`head_cosmetic`) não for `"empty"`, procurar o item correspondente em `items::ALL_ITEMS` e devolvê-lo ao inventário com `character.add_item(...)`.
- `etheris_commands/src/usecmd.rs`: em `"trap"`, remover `item` e salvar `character` antes de iniciar `battle_controller.run()`, evitando sobrescrever o estado pós-batalha.

- [x] **Step 4: Rodar compilação e testes**

Run: `cargo check --workspace && cargo test -p etheris_database`
Expected: PASS sem nenhum warning de `static_mut_refs`.

---

### Task 5: `etheris_core` Puro (`AccountState`, Linhagem, Herança, Baú de Relíquias & Event Log) + MongoDB

**Files:**
- Modify: `etheris_core/Cargo.toml`
- Create: `etheris_core/src/account.rs`, `etheris_core/src/event_log.rs`, `etheris_core/src/lineage.rs`
- Modify: `etheris_core/src/lib.rs`
- Create: `etheris_database/src/account_model.rs`, `etheris_database/src/account_commands.rs`
- Modify: `etheris_database/src/lib.rs`, `etheris_database/src/character_model.rs`, `etheris_database/src/character_commands.rs`, `etheris_database/Cargo.toml`

**Interfaces:**
- Consumes: `etheris_common::Cache`, `etheris_data::BossKind`.
- Produces (em `etheris_core`):
  - `pub const MAX_RELIC_VAULT_SLOTS: usize = 3;`
  - `pub const MAX_EVENT_LOG_ENTRIES: usize = 50;`
  - `pub struct AccountState`, `pub struct LineageBonuses`, `pub struct FallenCharacterSummary`, `pub struct RelicInstance`, `pub enum RelicRarity`, `pub struct MasteryProgress`, `pub struct BestiaryEntry`
  - `pub struct EventLog`, `pub struct EventLogEntry`, `pub enum EventLogKind`
  - `pub struct DeathInheritanceReport`, `pub enum LineageError`
  - `pub fn calculate_lineage_points(pl: i64, age: i32, defeated_bosses_count: usize) -> u64`
  - `pub fn record_character_death(account: &mut AccountState, summary: FallenCharacterSummary, unlocked_recipes: &[String]) -> DeathInheritanceReport`
  - `pub fn store_relic(account: &mut AccountState, relic: RelicInstance) -> Result<(), LineageError>`
  - `pub fn withdraw_relic(account: &mut AccountState, slot_index: usize) -> Result<RelicInstance, LineageError>`
- Produces (em `etheris_database`):
  - `DatabaseState::db()` usando `"etheris_v2_debug"` / `"etheris_v2_release"`
  - `AccountModel` (`collection "accounts"`, índice único `{ "user_id": 1 }`)
  - `AccountCommands::{get_by_user, get_or_create_by_user, save}`
  - `EtherisDatabase::accounts(&self) -> AccountCommands`
  - `CharacterModel` com `pub account_id: Option<ObjectId>` e `pub generation: u32`

- [x] **Step 1: Escrever os testes unitários em `etheris_core`**

Criar testes cobrindo os 3 itens de Linhagem/Relíquias/EventLog do `Review Focus`:

```rust
#[test]
fn test_record_character_death_is_idempotent_and_inherits_recipes() {
    let mut acc = AccountState::new("user_1".into());
    let summary = FallenCharacterSummary {
        character_id: "char_1".into(),
        name: "Kael".into(),
        generation: 1,
        power_level: 120,
        age: 22,
        cause: "Vitalidade".into(),
        defeated_bosses: vec!["Garhyan".into()],
    };
    let r1 = record_character_death(&mut acc, summary.clone(), &["bread".into()]);
    let r2 = record_character_death(&mut acc, summary, &["bread".into()]);
    assert!(!r1.already_recorded);
    assert!(r2.already_recorded);
    assert_eq!(acc.fallen_characters.len(), 1);
    assert_eq!(acc.generation, 2);
    assert_eq!(acc.lineage_points, r1.points_awarded);
    assert!(acc.unlocked_recipes.contains(&"bread".to_string()));
}

#[test]
fn test_relic_vault_capacity_and_invalid_withdraw() {
    let mut acc = AccountState::new("user_1".into());
    for i in 0..3 {
        assert!(store_relic(&mut acc, RelicInstance::mock(&format!("r{i}"))).is_ok());
    }
    assert!(matches!(
        store_relic(&mut acc, RelicInstance::mock("r3")),
        Err(LineageError::VaultFull)
    ));
    assert!(matches!(withdraw_relic(&mut acc, 5), Err(LineageError::InvalidSlot)));
    assert_eq!(acc.relic_vault.len(), 3);
}

#[test]
fn test_event_log_fifo_cap_50() {
    let mut log = EventLog::default();
    for i in 0..55 {
        log.push(EventLogKind::System, format!("evento {i}"));
    }
    assert_eq!(log.entries().len(), 50);
    assert_eq!(log.entries().front().unwrap().message, "evento 5");
    assert_eq!(log.entries().back().unwrap().message, "evento 54");
}
```

- [x] **Step 2: Rodar testes para confirmar falha**

Run: `cargo test -p etheris_core`
Expected: FAIL (módulos ainda não existem).

- [x] **Step 3: Implementar `etheris_core` e a camada MongoDB em `etheris_database`**

- Implementar `account.rs`, `event_log.rs`, `lineage.rs` e exportar tudo em `etheris_core/src/lib.rs` (garantindo idempotência por `character_id`, deduplicação de `unlocked_recipes`, incremento `generation += 1`, cálculo de pontos e validação de `VaultFull`/`InvalidSlot`).
- Criar `etheris_database/src/account_model.rs` (`#[serde(rename = "_id")] pub id: ObjectId`, `pub state: AccountState` ou flatten compatível com BSON) e `account_commands.rs` com `CACHE_USER_ID: Lazy<Cache<String, AccountModel>>` (capacidade `1000`), `get_by_user`, `get_or_create_by_user` e `save`.
- Atualizar `etheris_database/src/lib.rs`:
  - `db()` → `"etheris_v2_debug"` / `"etheris_v2_release"`.
  - `setup()` → criar índice único `{ "user_id": 1 }` em `accounts` (`IndexOptions::builder().unique(true).build()`), além de índice `{ "user_id": 1, "alive": 1 }` em `characters`.
  - Expor `pub fn accounts(&self) -> AccountCommands`.
- Atualizar `CharacterModel` e `CharacterCommands::register_character` com `account_id: Option<ObjectId>` e `generation: u32`.

- [x] **Step 4: Rodar testes e validar pureza de `etheris_core`**

Run: `cargo test -p etheris_core -p etheris_database`
Expected: PASS.

---

### Task 6: Adaptador Discord da Linhagem & Baú de Relíquias

**Files:**
- Modify: `etheris_commands/src/register.rs:55-73`
- Modify: `etheris_commands/src/profile.rs`
- Modify: `etheris_commands/src/lib.rs:1-106`
- Create: `etheris_commands/src/lineage.rs` (`/linhagem`)
- Create: `etheris_commands/src/relics.rs` (`/reliquias`)
- Modify: `main/src/command_handler.rs:71-96`
- Modify: `etheris_rpg/src/controller/battle_controller.rs:457-466`

**Interfaces:**
- Consumes: `etheris_core::{AccountState, record_character_death, store_relic, withdraw_relic}`, `etheris_database::AccountCommands`.
- Produces: Comandos `/linhagem` e `/reliquias` (visualização dos 3 slots do Baú e histórico de caídos), geração visível em `/perfil`, herança de receitas no `/registrar`, e registro idempotente de morte em batalha e no middleware.

- [x] **Step 1: Integrar herança em `/registrar`, `command_handler.rs` e `battle_controller.rs`**

- Em `register.rs`: obter `AccountModel` via `ctx.db().accounts().get_or_create_by_user(&author.id.to_string()).await?`, passar `account.id` e `account.state.generation` ao novo personagem e pré-carregar `account.state.unlocked_recipes` no `RECIPE_BOOK`.
- Extrair função helper compartilhada ou chamar `record_character_death` + `accounts().save(...)` em `battle_controller.rs` (quando `character.alive` passar para `false` por `killed_by`) e em `main/src/command_handler.rs` (quando `check_for_death()` retornar `Some(death_info)`), informando na mensagem quantos pontos de linhagem foram herdados.

- [x] **Step 2: Criar `/linhagem` e `/reliquias` e atualizar `/perfil`**

- `etheris_commands/src/lineage.rs` (`#[name("linhagem")]`): exibe geração atual, pontos de linhagem, receitas herdadas, contagem do bestiário e lista dos últimos personagens caídos (`fallen_characters`).
- `etheris_commands/src/relics.rs` (`#[name("reliquias")]`): exibe os 3 slots do `relic_vault` (e suporta guardar/retirar relíquias quando o sistema de itens de Relíquia existir na Fase 2, mostrando estado atual vazio/ocupado na Fase 0).
- Registrar ambos em `etheris_commands/src/lib.rs` e mostrar `Geração #N` no embed de `profile.rs`.

- [x] **Step 3: Verificação final completa da Fase 0**

Run:
```bash
cargo check --workspace
cargo test --workspace
cargo fmt --check || true
grep -rnE "twilight|etheris_discord|etheris_framework" etheris_core/ || echo "PURE_OK"
```
Expected: `cargo check --workspace` e `cargo test --workspace` com exit code 0, zero ocorrências de `static_mut_refs`, e `PURE_OK` para `etheris_core/`.
