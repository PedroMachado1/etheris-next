# Documento de Design — Etheris 2.0

**Data:** 2026-12-05  
**Repositório:** `etheris-next` (`/home/ubuntu/etheris-next`)  
**Status:** Aprovado  

---

## 1. Intenção & Visão

Revitalizar o **Etheris**, um RPG textual para Discord escrito em Rust, unindo sua identidade tensa de **permadeath roguelite + combate tático em turnos** à profundidade sistêmica de **Melvor Idle 1 e 2** (9 profissões interconectadas, maestria herdável por pool/nó, equipamentos em 8 slots, estilos de combate com triângulo, dungeons em ondas, contratos Slayer, quests formais e bestiário), sobre um núcleo de regras **100% puro em Rust** (`etheris_core`) pronto para futura expansão em API Web.

---

## 2. Objetivos, Não-Objetivos e Anti-Objetivos

### Objetivos
- Criar o crate puro `etheris_core` sem nenhuma dependência de Discord ou Twilight, totalmente testável via `cargo test`.
- Separar **Conta/Linhagem permanente** (`AccountModel` na coleção `accounts`) de **Personagem mortal** (`CharacterModel` na coleção `characters`), adotando **Reset Limpo (Etheris 2.0)** no MongoDB.
- Entregar a revitalização em **5 fases verticais** (`Fase 0 → Fase 4`), corrigindo antes os bugs críticos e dívidas técnicas mapeados no código atual.

### Não-Objetivos (fora de escopo nesta etapa)
- **Familiares / Invocação / Beastcrafting** e **Assentamento / Township** (módulos legados `building.rs` e `jobs.rs` serão removidos na Fase 0).
- Implementação de frontend Web ou servidor HTTP (o core será desacoplado para viabilizá-los posteriormente).
- Migração retrocompatível de dados antigos do beta.

### Anti-Objetivos (o que evitar a todo custo)
- Empobrecer o combate tático manual existente (43 skills, postura, equilíbrio, sobrecarga de éter, 12 status e finishers).
- Permitir que o **Auto-Farm** cause permadeath silencioso por falta de proteção/transparência.
- Poluir o inventário paginado no Discord com milhares de itens comuns não empilháveis.
- Importar ou vazar tipos de `twilight-*`, `etheris_discord` ou `etheris_framework` dentro de `etheris_core`.

---

## 3. Restrições Técnicas

- **Linguagem & Toolchain:** Rust Edition 2021 (`rustc` estável no ambiente).
- **Discord / Runtime:** `twilight-* 0.15.4` (Gateway, HTTP, Model, Standby), `tokio` async runtime.
- **Banco de Dados:** MongoDB (`mongodb 2.8`, `bson 2.8.1`).
- **Compilação Atual:** `cargo check --workspace` passa com exit code 0 e 13 warnings conhecidos (`static_mut_refs` em `etheris_commands/src/explore.rs`, `format!` descartado em `etheris_rpg/src/skills/list/intimidation.rs`, `unused_parens` em `etheris_commands/src/lib.rs`, e `etheris_framework` ausente de `[workspace] members`).
- **Limites de UI no Discord:** máximo de **5 botões por linha** (`ActionRow`) e **5 linhas de componentes por mensagem** (`25` botões/componentes no total).

---

## 4. Abordagens Consideradas & Decisão

| Abordagem | Descrição | Trade-off | Decisão |
|---|---|---|---|
| **A — Novo crate `etheris_core` puro + 5 Fases Verticais** | Cria `etheris_core` 100% desacoplado de Discord/Twilight para Linhagem, Idle, Profissões, Maestria, Equipamentos, Combate 2.0, Quests, Bestiário e Event Log; estabiliza o legado na Fase 0 e entrega cada pilar em fatias verticais | Isolamento imediato pronto para Web/API e testes rápidos sem reescrever de uma só vez as 23 mil linhas de `etheris_rpg` | **Escolhida** |
| **B — Evolução In-Place em `etheris_rpg`** | Adiciona novos sistemas como submódulos em `etheris_rpg` | Menos um crate, mas `etheris_rpg` depende de `etheris_discord`/`etheris_framework`, facilitando acoplamento acidental | Descartada |
| **C — Reescrita Total de `etheris_rpg` antes das features** | Desacopla 100% de `BattleController`/`EventController` antes de construir os novos pilares | Pureza total no legado, porém alto risco de regressão e longo tempo sem entregar valor | Descartada |

---

## 5. Arquitetura Alvo & Camada de Dados

```text
[Discord Adapter: main + etheris_commands + etheris_framework + etheris_discord]
                               │  (futuro: API HTTP/WebSocket entra em paralelo aqui)
                               ▼
                 [etheris_core — 100% puro, sem Twilight]
       account │ lineage │ idle │ professions │ equipment │ combat_v2 │ quests │ bestiary │ event_log
                               │
          ┌────────────────────┼────────────────────┐
          ▼                    ▼                    ▼
  [etheris_database]    [etheris_data]      [etheris_rpg (combate tático & eventos)]
```

### Schemas MongoDB (Reset Limpo: `etheris_v2_debug` / `etheris_v2_release`)

1. **`AccountModel`** — coleção `accounts` (índice único `{ "user_id": 1 }`) — **sobrevive à morte:**
   - `id: ObjectId`, `user_id: String`
   - `generation: u32` (inicia em `1`, incrementa ao iniciar novo personagem após morte)
   - `lineage_points: u64`, `lineage_bonuses: LineageBonuses`
   - `mastery`: progresso por profissão (`pool_xp` + `node_xp` por recurso/receita)
   - `unlocked_recipes: Vec<String>`
   - `discovered_lore: Vec<String>`
   - `world_quests_completed: Vec<String>`
   - `bestiary`: por `enemy_id` (`kills`, `first_defeated_at`, `auto_farm_unlocked`, `discovered_drops`)
   - `relic_vault: Vec<RelicInstance>` (máximo fixo de **3 slots**)
   - `fallen_characters: Vec<FallenCharacterSummary>` (histórico de personagens mortos da linhagem: `character_id`, nome, geração, PL, idade, causa da morte, bosses vencidos, pontos concedidos)
   - `event_log: EventLog` (histórico rotativo FIFO com teto de **50 entradas**)
   - `created_at` / `updated_at`

2. **`CharacterModel`** — coleção `characters` (índice `{ "user_id": 1, "alive": 1 }`) — **perdido na morte:**
   - Mantém identidade, `appearance`, `personalities`, atributos (`strength`, `health`, `intelligence`, `knowledge`), vida dual (`resistance`, `vitality`, `ether`), `action_points`, `region`, `skills`, `orbs`, `inventory`, `battle_inventory`.
   - Novos vínculos:
     - `account_id: Option<ObjectId>`, `generation: u32`
     - Campos das fases seguintes: `professions` (nível/XP da vida atual nas 9 profissões), `active_idle`, `equipment: EquipmentLoadout` (8 slots), `combat_styles`, `active_blessings`, `active_slayer`, `active_dungeon`, `active_quests`.

---

## 6. Design dos 4 Pilares

### Pilar 1 — Idle Offline + 9 Profissões Interconectadas + Maestria
- **Motor Determinístico por Timestamp:** ao consultar/resgatar (`/idle`) ou ao viajar para um bioma incompatível com a coleta ativa, calcula os ciclos concluídos com base em `min(now - started_at, max_offline_cap)`.
- **Teto Offline:** padrão de **12 horas**, expansível até **24 horas** via bônus de Linhagem e Astrologia.
- **Vínculo Regional & Cadeias Reais:**
  - **Coleta** (vinculada aos biomas do mapa 3×5): **Mineração**, **Corte de Madeira**, **Pesca**, **Herborismo**, **Rastreio/Caça**.
  - **Produção** (bônus nas cidades `Metrolis` e `SwordTown`): **Ferraria** (barras, ferramentas, armas, armaduras, refino), **Culinária** (comidas e buffs de Auto-Eat), **Alquimia & Artesanato** (poções, munições, acessórios, encantamentos). Consome insumos reais do inventário e pausa se acabar o estoque, registrando no Event Log.
  - **Suporte Global:** **Astrologia Etérea** (constelações com modificadores cross-skill).
- **Maestria (Melvor 1 & 2):** XP por nó/receita individual + **Pool de Maestria** por profissão com marcos em **10% / 25% / 50% / 95%** (velocidade, preservação de insumos, bônus de XP e sinergias entre profissões), persistidos na `AccountModel`.

### Pilar 2 — Equipamentos Multi-Slot, Refino & Relíquias
- **8 Slots:** `MainHand`, `OffHand`, `Head`, `Chest`, `Legs`, `Boots`, `Ring`, `Amulet`. Cosméticos permanecem 100% isolados em `character.appearance`.
- **Base Empilhável + Refino vs. Relíquias:** itens forjados/comprados têm atributos determinísticos, empilham no inventário e aceitam refino `+1..+5` e encantamentos; drops raros de **Bosses e Dungeons** geram **Relíquias** com raridade (`Raro` → `Mítico`) e passivos únicos, ideais para preservação no **Baú de Relíquias (3 slots)**.
- **Comparação de Gear:** exibir deltas diretos (`+DEF`, `+Dano`, `+Éter`, `+Redução`) ao inspecionar ou trocar peças.

### Pilar 3 — Combate 2.0, Dungeons, Slayer & Auto-Farm
- **3 Estilos + Triângulo:** `Melee` (Corpo-a-Corpo), `Ranged` (Distância) e `Ether` (Éter/Magia), com progressão independente integrada às 43 skills/armas e triângulo `Melee > Ranged > Ether > Melee` (`+20%` dano/precisão em vantagem, `-15%` em desvantagem).
- **Barreira, Anomalias & Bênçãos:** camada de **Barreira** e **Anomalias** de turno para bosses e encontros avançados; **Bênçãos de Éter** drenam éter/turno em troca de buffs táticos.
- **Dungeons & Slayer:** Dungeons em 3–5 ondas + Boss final com descanso entre ondas e baú exclusivo; Contratos Slayer rotativos por região/tier concedendo Moedas Slayer e equipamentos de proteção ambiental.
- **Auto-Farm Desbloqueável:** exige **1 vitória tática manual** contra o inimigo ou na Dungeon (registrada no Bestiário). Executa por timestamp com **Auto-Eat** (comidas alocadas) e **limiar de fuga de segurança** (pausa ao acabar comida ou quando a simulação detectar risco de zerar `resistance`, respeitando o Permadeath; modo arriscado opcional com bônus de loot).

### Pilar 4 — Quests Formais, Bestiário & Event Log
- **Quests Formais:** substituir tags soltas (`shredders`, `vinizi`, `corlyn`) por `QuestDefinition` formal com etapas, pré-requisitos e recompensas, integrando também os **3 bosses hoje inalcançáveis** (`Ethria`, `Microlord Diabolius`, `Macrolord Vastorrant`).
- **Bestiário & Event Log:** catálogo permanente na `AccountModel` (abates, imunidades/drops descobertos, flag `auto_farm_unlocked`) e comando `/log` exibindo sessões offline, marcos de maestria e alertas.

---

## 7. Roadmap em 5 Fases Verticais

| Fase | Foco & Entregáveis | Comandos Novos / Atualizados |
|---|---|---|
| **Fase 0 — Estabilização & Fundação** | Incluir `etheris_framework` no workspace; remover código morto (`building`, `jobs`, `Framework`, `city_required`); corrigir os bugs críticos mapeados; criar `etheris_core` + `AccountModel` + fluxo idempotente de morte/herança + Baú de Relíquias (3 slots) + testes unitários | `/linhagem`, `/reliquias`, ajustes em `/registrar`, `/perfil` |
| **Fase 1 — Idle, 9 Profissões & Maestria** | Motor determinístico offline, nós por bioma nas 15 regiões, 9 profissões + receitas + Astrologia, Maestria/Pool (10/25/50/95%), auto-resgate ao `/viajar`, Event Log | `/idle`, `/profissoes`, `/maestria`, `/log` |
| **Fase 2 — Equipamentos 8 Slots & Refino** | `EquipmentLoadout` (8 slots), cosméticos separados, catálogo de armas/armaduras/acessórios, refino/encantamento, Relíquias, comparação de gear e integração no `FighterData` | `/equipamentos`, `/refinar`, `/equipar`, `/desequipar` |
| **Fase 3 — Combate 2.0, Dungeons, Slayer & Auto-Farm** | 3 estilos + triângulo, Barreira/Anomalias, Bênçãos de Éter, Dungeons em ondas, Contratos Slayer, simulador de Auto-Farm + Auto-Eat + trava de segurança Permadeath | `/dungeon`, `/slayer`, `/bencaos`, `/autofarm` |
| **Fase 4 — Quests, Bestiário & Conteúdo Final** | Engine de Quests, migração de Shredders/Vinizi/Corlyn, quests/eventos de `Ethria`, `Microlord Diabolius` e `Macrolord Vastorrant`, Bestiário completo e balanceamento final | `/quests`, `/bestiario` |

---

## 8. Decisões Propostas & Pontos Abertos ao Executor

### Decisões Definidas para Fechar Lacunas
1. **Teto offline padrão de 12h**, expansível até **24h** por bônus de Linhagem/Astrologia.
2. **Auto-resgate ao `/viajar`:** ao trocar para bioma sem suporte ao nó de coleta ativo, o progresso até o instante da viagem é resgatado e gravado no Event Log.
3. **Auto-Farm seguro por padrão:** pausa ao acabar comida de Auto-Eat ou quando houver risco simulado de zerar `resistance`.

### Pontos Livres para Detalhamento por Fase
- Curva exata de XP `1..99` e tempos base de cada nó/receita.
- Organização interna de submódulos dentro de cada pilar em `etheris_core`.
- Formatação final, textos e emojis dos novos embeds no Discord.
