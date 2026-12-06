# Documento de Design — Frente 2: Interface Web & API HTTP (`etheris_api` + `web/`)

**Data:** 2026-12-05  
**Repositório:** `etheris-next`  
**Status:** Aprovado  

---

## 1. Arquitetura

A Frente 2 introduz a interface Web do **Etheris Next** em paralelo ao bot Discord, compartilhando a mesma base MongoDB (`etheris_next_*`), a camada de serviços de `etheris_database` (com `save_checked` CAS otimista) e o núcleo puro `etheris_core`:

```text
[SPA React/Vite/Tailwind (web/)] ──HTTP/Cookie──▶ [etheris_api (axum)] ──▶ [etheris_database + etheris_core + etheris_rpg]
                                                                                     │
[Bot Discord (main)] ──────────────────────────────────────────────────────────▶ [MongoDB]
```

## 2. Componentes Entregues

1. **Helpers compartilhados:** `build_player_combat_snapshot` em `etheris_database::combat_v2_service`, `autofarm_catalog` em `etheris_rpg` e rankings globais (`get_global_pl_ranking` / `get_global_orbs_ranking`, filtrando `alive: true`) em `etheris_database`.
2. **Crate `etheris_api` (`axum` + `tower-http`):**
   - Autenticação **Discord OAuth2** com cookie `HttpOnly; SameSite=Lax` assinado por HMAC-SHA256 (`etheris_session`) e `API_DEV_LOGIN_ENABLED=false` por padrão para testes locais.
   - Endpoints: `/api/health`, `/api/auth/*`, `/api/rankings` (público), `/api/me/overview`, `/api/me/avatar.png`, `/api/lineage/upgrade`, `/api/relics/*`, `/api/idle/*`, `/api/mastery/spend`, `/api/equipment/*`, `/api/autofarm/*` e `/api/bestiary`.
   - Todas as mutações gravam via `save_checked`, devolvendo `409 Conflict` em caso de corrida com o bot Discord.
   - Serve `web/dist` diretamente com fallback para `index.html` em rotas SPA.
3. **Frontend (`web/`):** SPA em Vite + React + TypeScript + Tailwind CSS com login Discord, painel de Visão Geral/Linhagem/Relíquias/Event Log, Idle & 9 Profissões + Maestria, Equipamentos (8 slots) & Forja/Refino/Encantamento, Auto-Farm & Bestiário/Lore e Rankings públicos.
4. **Infraestrutura:** `Dockerfile` multi-target (`bot` e `api`), `docker-compose.yml` com serviço `api` na porta `8080`, `.env.example` atualizado e job `web-ci` + `api_integration` em `.github/workflows/ci.yml`.
