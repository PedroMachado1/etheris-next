# Documento de Design — Frente 1: Prontidão para Produção & Rebrand (`Etheris Next`)

**Data:** 2026-12-05  
**Repositório:** `etheris-next`  
**Status:** Aprovado  

---

## 1. Objetivo

Preparar o workspace do **Etheris Next** para execução reproduzível em desenvolvimento, containers Docker e CI, eliminando configurações hardcoded, panics evitáveis no startup e referências antigas a `Etheris 2.0` / `etheris_v2_*`.

## 2. Escopo Aprovado

1. **Rebrand (`Etheris Next`):**
   - Atualizar nome padrão dos bancos MongoDB para `etheris_next_debug` e `etheris_next_release` em `etheris_database` (sobrescrevível por `DATABASE_NAME`).
   - Atualizar referências em `README.md`, `CONTEXT.md` e `etheris_commands/src/tutorial.rs`.
2. **Configuração por Ambiente (`etheris_common::config::RuntimeConfig`):**
   - Remover constantes hardcoded `DEBUG`, `BOT_ID` e `DEBUG_GUILD_ID`.
   - Ler e validar `ETHERIS_DEBUG`, `DISCORD_TOKEN`, `DEBUG_DISCORD_TOKEN`, `DATABASE_URI`, `DATABASE_NAME`, `BOT_ID`, `DEBUG_GUILD_ID` e `RUST_LOG` com mensagens de erro explícitas.
   - Disponibilizar `.env.example`.
3. **Observabilidade (`tracing`) & Shutdown Gracioso:**
   - Adotar `tracing` + `tracing-subscriber` (`env-filter`) no lugar de `println!`/`eprintln!`.
   - Substituir `dotenv().unwrap()`, `.unwrap()` em índices do MongoDB e registro HTTP de comandos por tratamento com `anyhow::Result` e logs estruturados.
   - Implementar captura de `SIGINT`/`SIGTERM` com `tokio::sync::watch`, encerrando o loop de recarga (15s) e fechando o shard do Discord com `CloseFrame::NORMAL`.
4. **Containerização, CI & Higiene de Lint:**
   - Corrigir erro pré-existente do `clippy` em `etheris_rpg/src/skills/list/ether_flow.rs` e formatar o workspace com `cargo fmt`.
   - Criar `Dockerfile` multi-stage (usuário não-root, embutindo `assets/` no build), `.dockerignore`, `docker-compose.yml` (`mongo:7` com healthcheck + `bot`) e `.github/workflows/ci.yml`.

## 3. Fora de Escopo

- Refatoração dos 36 warnings pré-existentes em `etheris_rpg` (macros `async_recursion` / `PartialEq` de `EventBuilder`).
- Migração automática de dados de `etheris_v2_*` (basta definir `DATABASE_NAME` no `.env` caso queira apontar para um banco pré-existente).
