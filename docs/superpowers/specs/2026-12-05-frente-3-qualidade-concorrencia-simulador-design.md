# Documento de Design — Frente 3: Concorrência, Testes de Integração & Simulador de Balanceamento

**Data:** 2026-12-05  
**Repositório:** `etheris-next`  
**Status:** Aprovado  

---

## 1. Problemas Endereçados

1. **Caches estáticos por processo (`etheris_database`):** `CACHE_ID` / `CACHE_USER_ID` em `character_commands.rs` e `account_commands.rs` impediam consistência entre múltiplos processos (bot + futura `etheris_api`) e vazavam estado entre execuções.
2. **Risco de *lost update* no loop de refill (`main.rs`):** gravação de documento completo com `replace_one` a cada 15s podia sobrescrever alterações concorrentes (orbs, inventário, equipamentos).
3. **Ausência de lock por usuário e controle de versão:** comandos simultâneos do mesmo usuário não eram serializados; gravações não possuíam CAS (`version`).
4. **Cooldowns com limpeza global:** `get_user_cooldown` executava `delete_many` em toda leitura e `create_cooldown` não era atômico por `(user_id, identifier)`.
5. **Lacunas de testes e visibilidade numérica:** `etheris_framework` e `etheris_commands` tinham 0 testes, não havia testes contra MongoDB real nem simulador determinístico para avaliar curvas XP, economia de refino e segurança do Auto-Farm.

## 2. Solução Implementada

1. **Persistência Multi-Processo Segura (`etheris_database`):**
   - Remoção dos caches estáticos em memória (`character_commands.rs` e `account_commands.rs`).
   - Adição de `#[serde(default)] pub version: u64` em `AccountModel` e `CharacterModel`, `ConcurrencyConflictError` e `save_checked` (CAS otimista com compatibilidade a documentos sem `version`), além de retry em `record_death_for_character`.
   - `CharacterCommands::apply_refill` usando `update_one` parcial condicionado ao `last_refill` anterior e `$inc: { version: 1 }`.
   - Índices únicos `{ user_id: 1, identifier: 1 }` e TTL `{ ends_at: 1 }` na coleção `cooldowns`, com `update_one(..., upsert: true)` e filtro `ends_at > now`.
2. **Lock por Usuário (`etheris_framework` & `main`):**
   - `EtherisClient::lock_user` / `try_lock_user` com `Weak<tokio::sync::Mutex<()>>` por `Id<UserMarker>` e timeout de `1500ms` em `command_handler.rs`.
3. **Testes Integrados & Unitários:**
   - `etheris_database/tests/mongo_integration.rs` (executado via `MONGO_TEST_URI`, rodando também no job `mongo-integration` do CI).
   - Testes unitários em `etheris_framework` (`CommandBuilder`, `Response`, `OptionHandler`, `EtherisClient`) e `etheris_commands` (validação completa de `COMMANDS`).
4. **Simulador Headless (`etheris_core::balance_sim` + `examples/balance_report.rs`):**
   - Simulação 100% pura das curvas `1..99` das 9 profissões, economia de refino `+1..+5`, matriz 12h de Auto-Farm seguro vs arriscado e escalonamento dos 6 bosses e 5 dungeons, sem recalibrar números automaticamente antes de revisão humana.
