use etheris_core::{
    compute_bestiary_overview, default_anomalies_for_boss, default_barrier_for_boss,
    dungeon_bestiary_key, find_dungeon_flexible, get_boss_relic_template, get_lore_entry,
    BestiaryCategory, ALL_DUNGEONS, LORE_ENTRIES,
};
use etheris_data::items;
use etheris_database::equipment_service::boss_kind_to_key;
use etheris_rpg::{
    data::enemies::{get_enemy_by_id, Enemy, ALL_ENEMIES},
    infer_enemy_combat_style, ImmunityKind,
};

use crate::prelude::*;

fn immunity_name_pt(kind: ImmunityKind) -> &'static str {
    match kind {
        ImmunityKind::Fire => "🔥 Fogo",
        ImmunityKind::Ice => "❄️ Gelo",
        ImmunityKind::Water => "💧 Água",
        ImmunityKind::Poison => "☠️ Veneno",
        ImmunityKind::Bleeding => "🩸 Sangramento",
        ImmunityKind::Physical => "👊 Físico",
        ImmunityKind::Cut => "🗡️ Corte",
        ImmunityKind::Electric => "⚡ Elétrico",
        ImmunityKind::Special => "✨ Especial",
    }
}

fn find_enemy_flexible(query: &str) -> Option<Enemy> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(exact) = get_enemy_by_id(trimmed) {
        return Some(exact);
    }
    let norm = clear_string(trimmed);
    ALL_ENEMIES
        .iter()
        .find(|e| clear_string(e.identifier) == norm || clear_string(e.name) == norm)
        .or_else(|| {
            ALL_ENEMIES.iter().find(|e| {
                clear_string(e.name).contains(&norm) || clear_string(e.identifier).contains(&norm)
            })
        })
        .cloned()
}

fn format_enemy_immunities(enemy: &Enemy) -> String {
    let mut lines = Vec::new();
    let mut res_list: Vec<_> = enemy.immunities.resistance_map.iter().collect();
    res_list.sort_by_key(|(k, _)| **k);
    for (kind, val) in res_list {
        if *val > 0.0 {
            lines.push(format!(
                "🛡️ {} — **{}%** resistência",
                immunity_name_pt(*kind),
                (*val * 100.0).round() as i32
            ));
        }
    }

    let mut weak_list: Vec<_> = enemy.immunities.weakness_map.iter().collect();
    weak_list.sort_by_key(|(k, _)| **k);
    for (kind, val) in weak_list {
        if *val > 0.0 {
            lines.push(format!(
                "💥 {} — **+{}%** fraqueza",
                immunity_name_pt(*kind),
                (*val * 100.0).round() as i32
            ));
        }
    }

    if lines.is_empty() {
        "Nenhuma resistência ou fraqueza especial.".to_string()
    } else {
        lines.join("\n")
    }
}

#[command("Consulte o Bestiário permanente da sua conta: abates, fraquezas, drops e Auto-Farm!")]
#[name("bestiario")]
pub async fn bestiario(
    mut ctx: CommandContext,
    #[rename("alvo")]
    #[description("Nome ou ID do inimigo ou dungeon para inspecionar")]
    target: Option<String>,
    #[rename("filtro")]
    #[description("Filtro: todos, descobertos, bosses, dungeons, autofarm, pendentes, lore")]
    filter_input: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    if let Some(ref query) = target {
        if let Some(enemy) = find_enemy_flexible(query) {
            let entry = account.state.bestiary.get(enemy.identifier);
            let kills = entry.map(|e| e.kills).unwrap_or(0);
            let style = infer_enemy_combat_style(&enemy);
            let regions_str = if enemy.regions.is_empty() {
                "Evento especial / Dungeon / Quest".to_string()
            } else {
                enemy
                    .regions
                    .iter()
                    .map(|(r, _)| r.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            };

            let mut desc = format!(
                "**ID:** `{}` · **Estilo:** {} **{}** · **PL:** `{}`\n**Localização:** {}\n**Atributos:** {} Res `{}` · {} Vit `{}` · {} Éter `{}` · For `{}` · Int `{}`",
                enemy.identifier,
                style.emoji(),
                style.display_name(),
                enemy.power_level(),
                regions_str,
                emojis::RESISTANCE,
                enemy.resistance,
                emojis::VITALITY,
                enemy.vitality,
                emojis::ETHER,
                enemy.ether,
                enemy.strength,
                enemy.intelligence
            );

            if let Some(boss) = enemy.boss {
                let boss_key = boss_kind_to_key(boss);
                let barrier = default_barrier_for_boss(boss_key);
                let anomalies = default_anomalies_for_boss(boss_key)
                    .iter()
                    .map(|a| a.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                desc.push_str(&format!(
                    "\n👑 **Boss:** *{}*\n🛡️ **Barreira:** `{barrier}` · ⚠️ **Anomalias:** {}",
                    boss.short_description(),
                    if anomalies.is_empty() {
                        "Nenhuma".to_string()
                    } else {
                        anomalies
                    }
                ));
            }

            let mut embed = EmbedBuilder::new_common()
                .set_color(if kills > 0 {
                    Color::LIGHT_GREEN
                } else {
                    Color::DARK_GRAY
                })
                .set_author_to_user(&author)
                .set_title(format!(
                    "📖 Bestiário — {}{}",
                    enemy.name,
                    if enemy.boss.is_some() { " 👑" } else { "" }
                ))
                .set_description(desc);

            if kills > 0 {
                let entry_ref = entry.unwrap();
                let first_seen = entry_ref
                    .first_defeated_at
                    .map(|dt| format!("<t:{}:d> (<t:{}:R>)", dt.timestamp(), dt.timestamp()))
                    .unwrap_or_else(|| "Registrada".to_string());
                let autofarm_badge = if entry_ref.auto_farm_unlocked {
                    format!(
                        "🔓 **Auto-Farm Desbloqueado** (`/autofarm iniciar alvo:{}`)",
                        enemy.identifier
                    )
                } else {
                    "🔒 Auto-Farm bloqueado".to_string()
                };

                let mut drop_lines: Vec<String> = enemy
                    .drop
                    .items
                    .iter()
                    .map(|d| {
                        let discovered = entry_ref
                            .discovered_drops
                            .iter()
                            .any(|id| id == d.item.identifier);
                        let qty_str = if d.amount.0 == d.amount.1 {
                            format!("{}x", d.amount.0)
                        } else {
                            format!("{}-{}x", d.amount.0, d.amount.1)
                        };
                        format!(
                            "{} {} **{}** `{qty_str}` ({}%)",
                            if discovered { "✅" } else { "🔎" },
                            d.item.emoji,
                            d.item.display_name,
                            d.probability.value()
                        )
                    })
                    .collect();

                if let Some(boss) = enemy.boss {
                    if let Some(relic) = get_boss_relic_template(boss_kind_to_key(boss)) {
                        drop_lines.push(format!(
                            "🌟 **Relíquia:** **{}** ({} · 100% 1ª vitória / 25% rep.)",
                            relic.display_name, relic.rarity
                        ));
                    }
                }

                let drops_str = if drop_lines.is_empty() {
                    "Apenas Orbs & XP.".to_string()
                } else {
                    drop_lines.join("\n")
                };

                embed = embed
                    .add_not_inlined_field(
                        "Registro de Combate",
                        format!(
                            "⚔️ **Abates:** `{}`\n📅 **1ª Vitória:** {first_seen}\n{autofarm_badge}\n💰 **Recompensa Base:** `{}-{} ◎` · `{}-{} XP`",
                            kills.to_readable_string(),
                            enemy.drop.orbs.0,
                            enemy.drop.orbs.1,
                            enemy.drop.xp.0,
                            enemy.drop.xp.1
                        ),
                    )
                    .add_not_inlined_field("Resistências & Fraquezas", format_enemy_immunities(&enemy))
                    .add_not_inlined_field("Drops", drops_str);
            } else {
                embed = embed.add_not_inlined_field(
                    "Dados Bloqueados",
                    "🔒 Derrote 1x manualmente para revelar imunidades, drops e desbloquear Auto-Farm.",
                );
            }

            ctx.reply(Response::from(embed)).await?;
            return Ok(());
        }

        if let Some(dungeon) = find_dungeon_flexible(query) {
            let bestiary_key = dungeon_bestiary_key(dungeon.id);
            let entry = account.state.bestiary.get(&bestiary_key);
            let clears = entry.map(|e| e.kills).unwrap_or(0);
            let prot_note = dungeon
                .anomaly
                .protection_item_id()
                .and_then(items::get_item)
                .map(|i| format!(" (Proteção: {} **{}**)", i.emoji, i.display_name))
                .unwrap_or_default();

            let waves_text = dungeon
                .waves
                .iter()
                .enumerate()
                .map(|(idx, w)| {
                    let enemies_lbl = w
                        .enemy_ids
                        .iter()
                        .map(|id| get_enemy_by_id(id).map(|e| e.name).unwrap_or(id))
                        .collect::<Vec<_>>()
                        .join(" + ");
                    format!("`{}` **{}:** {}", idx + 1, w.name, enemies_lbl)
                })
                .collect::<Vec<_>>()
                .join("\n");

            let mut drops_lines: Vec<String> = dungeon
                .chest_drops
                .iter()
                .map(|d| {
                    let discovered =
                        entry.is_some_and(|e| e.discovered_drops.iter().any(|id| id == d.item_id));
                    let item_lbl = items::get_item(d.item_id)
                        .map(|i| format!("{} **{}**", i.emoji, i.display_name))
                        .unwrap_or_else(|| format!("`{}`", d.item_id));
                    let qty = if d.min_qty == d.max_qty {
                        format!("{}x", d.min_qty)
                    } else {
                        format!("{}-{}x", d.min_qty, d.max_qty)
                    };
                    format!(
                        "{} {item_lbl} `{qty}` ({}%)",
                        if discovered { "✅" } else { "🔎" },
                        d.chance_pct
                    )
                })
                .collect();
            if let Some(relic) = get_boss_relic_template(dungeon.relic_boss_key) {
                drops_lines.push(format!(
                    "🌟 **Relíquia do Baú:** **{}** ({} · 100% 1ª vitória / {}% rep.)",
                    relic.display_name, relic.rarity, dungeon.relic_repeat_chance_pct
                ));
            }

            let status_txt = if clears > 0 && entry.is_some_and(|e| e.auto_farm_unlocked) {
                format!("🏆 **Conclusões:** `{clears}` · 🔓 **Auto-Farm Desbloqueado**")
            } else if clears > 0 {
                format!("🏆 **Conclusões:** `{clears}`")
            } else {
                "🔒 Conclua 1x manualmente com `/dungeon` para desbloquear o Auto-Farm!".to_string()
            };

            let embed = EmbedBuilder::new_common()
                .set_color(if clears > 0 { Color::LIGHT_GREEN } else { Color::ORANGE })
                .set_author_to_user(&author)
                .set_title(format!("🏰 Bestiário (Dungeon) — {} {}", dungeon.emoji, dungeon.display_name))
                .set_description(format!(
                    "**ID:** `{}` · **Tier:** `{}` · **Região:** {}\n**PL Recomendado:** `{} PL` · **Custo:** `{} PA`\n⚠️ **Anomalia:** {}{prot_note}\n{status_txt}",
                    dungeon.id,
                    dungeon.tier,
                    dungeon.region.display_name(),
                    dungeon.recommended_pl,
                    dungeon.ap_cost,
                    dungeon.anomaly
                ))
                .add_not_inlined_field("Ondas", waves_text)
                .add_not_inlined_field(
                    format!("Baú Exclusivo ({}-{} ◎ · {}-{} XP)", dungeon.chest_orbs.0, dungeon.chest_orbs.1, dungeon.chest_xp.0, dungeon.chest_xp.1),
                    drops_lines.join("\n"),
                );

            ctx.reply(Response::from(embed)).await?;
            return Ok(());
        }

        ctx.reply(
            Response::new_user_reply(
                &author,
                format!("nenhum inimigo ou dungeon encontrado para `{query}`."),
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    }

    // Catalog mode
    let category = match filter_input.as_deref() {
        Some(raw) => {
            let Some(cat) = BestiaryCategory::from_str_flexible(raw) else {
                ctx.reply(
                    Response::new_user_reply(
                        &author,
                        format!("filtro `{raw}` inválido. Opções: `todos`, `descobertos`, `bosses`, `dungeons`, `autofarm`, `pendentes`, `lore`."),
                    )
                    .add_emoji_prefix(emojis::ERROR),
                )
                .await?;
                return Ok(());
            };
            cat
        }
        None => BestiaryCategory::All,
    };

    let enemy_ids: Vec<&'static str> = ALL_ENEMIES.iter().map(|e| e.identifier).collect();
    let boss_ids: Vec<&'static str> = ALL_ENEMIES
        .iter()
        .filter(|e| e.boss.is_some())
        .map(|e| e.identifier)
        .collect();
    let dungeon_ids: Vec<&'static str> = ALL_DUNGEONS.iter().map(|d| d.id).collect();
    let overview = compute_bestiary_overview(&account.state, &enemy_ids, &boss_ids, &dungeon_ids);

    let header = format!(
        "📊 **Progresso Geral:** `{}%` · **Abates Totais:** `{}`\n👾 **Inimigos:** `{}/{}` · 👑 **Bosses:** `{}/{}` · 🏰 **Dungeons:** `{}/{}`\n🤖 **Auto-Farm Liberado:** `{}` · 📖 **Lore:** `{}`",
        overview.completion_pct,
        overview.total_kills.to_readable_string(),
        overview.discovered_enemies,
        overview.total_enemies,
        overview.defeated_bosses,
        overview.total_bosses,
        overview.cleared_dungeons,
        overview.total_dungeons,
        overview.autofarm_unlocked_count,
        account.state.discovered_lore.len()
    );

    if category == BestiaryCategory::Lore {
        let mut lore_lines = Vec::new();
        for lore_id in account.state.discovered_lore.iter() {
            if let Some(entry) = get_lore_entry(lore_id) {
                lore_lines.push(format!("📜 **{}**\n  > *{}*", entry.title, entry.summary));
            } else if let Some(item) = items::get_item(lore_id) {
                lore_lines.push(format!(
                    "{} **{}** *(Livro lido)*",
                    item.emoji, item.display_name
                ));
            } else {
                lore_lines.push(format!("📖 `{lore_id}`"));
            }
        }

        if lore_lines.is_empty() {
            let embed = EmbedBuilder::new_common()
                .set_color(Color::LIGHT_GRAY)
                .set_author_to_user(&author)
                .set_title("📖 Códice de Lore")
                .set_description(format!(
                    "{header}\n\nNenhum registro de Lore descoberto ainda.\nConclua `/quests` ou leia livros raros com `/ler`!"
                ));
            ctx.reply(Response::from(embed)).await?;
            return Ok(());
        }

        let pages = lore_lines
            .chunks(6)
            .map(|chunk| {
                EmbedBuilder::new_common()
                    .set_color(Color::BLURPLE)
                    .set_author_to_user(&author)
                    .set_title(format!(
                        "📖 Códice de Lore ({} descobertos · {} códices de quest)",
                        account.state.discovered_lore.len(),
                        LORE_ENTRIES.len()
                    ))
                    .set_description(format!("{header}\n\n{}", chunk.join("\n\n")))
            })
            .collect::<Vec<_>>();
        EmbedPagination::new(ctx, pages).send().await?;
        return Ok(());
    }

    let mut rows: Vec<String> = Vec::new();

    if category != BestiaryCategory::Dungeons {
        for enemy in ALL_ENEMIES.iter() {
            let entry = account.state.bestiary.get(enemy.identifier);
            let kills = entry.map(|e| e.kills).unwrap_or(0);
            let af = entry.is_some_and(|e| e.auto_farm_unlocked);
            let include = match category {
                BestiaryCategory::All => true,
                BestiaryCategory::Discovered => kills > 0,
                BestiaryCategory::Bosses => enemy.boss.is_some(),
                BestiaryCategory::AutoFarm => af,
                BestiaryCategory::Undiscovered => kills == 0,
                BestiaryCategory::Dungeons | BestiaryCategory::Lore => false,
            };
            if !include {
                continue;
            }

            let style = infer_enemy_combat_style(enemy);
            let boss_badge = if enemy.boss.is_some() { " 👑" } else { "" };
            let status = if kills > 0 {
                format!("✅ `{} abates`{}", kills, if af { " · 🤖" } else { "" })
            } else {
                "🔒 `Não derrotado`".to_string()
            };
            rows.push(format!(
                "{} **{}**{boss_badge} (`{}`) · `{} PL` — {status}",
                style.emoji(),
                enemy.name,
                enemy.identifier,
                enemy.power_level()
            ));
        }
    }

    if matches!(
        category,
        BestiaryCategory::All
            | BestiaryCategory::Discovered
            | BestiaryCategory::Dungeons
            | BestiaryCategory::AutoFarm
            | BestiaryCategory::Undiscovered
    ) {
        for dungeon in ALL_DUNGEONS {
            let entry = account
                .state
                .bestiary
                .get(&dungeon_bestiary_key(dungeon.id));
            let clears = entry.map(|e| e.kills).unwrap_or(0);
            let af = entry.is_some_and(|e| e.auto_farm_unlocked);
            let include = match category {
                BestiaryCategory::All | BestiaryCategory::Dungeons => true,
                BestiaryCategory::Discovered => clears > 0,
                BestiaryCategory::AutoFarm => af,
                BestiaryCategory::Undiscovered => clears == 0,
                BestiaryCategory::Bosses | BestiaryCategory::Lore => false,
            };
            if !include {
                continue;
            }
            let status = if clears > 0 {
                format!(
                    "✅ `{} conclusões`{}",
                    clears,
                    if af { " · 🤖" } else { "" }
                )
            } else {
                "🔒 `Não concluída`".to_string()
            };
            rows.push(format!(
                "{} **{}** (`dungeon:{}`) · `T{}` `{} PL` — {status}",
                dungeon.emoji,
                dungeon.display_name,
                dungeon.id,
                dungeon.tier,
                dungeon.recommended_pl
            ));
        }
    }

    if rows.is_empty() {
        let embed = EmbedBuilder::new_common()
            .set_color(Color::LIGHT_GRAY)
            .set_author_to_user(&author)
            .set_title(format!("📖 Bestiário — {}", category.display_name()))
            .set_description(format!(
                "{header}\n\nNenhuma entrada encontrada para o filtro `{}`.",
                category.display_name()
            ));
        ctx.reply(Response::from(embed)).await?;
        return Ok(());
    }

    let pages = rows
        .chunks(10)
        .map(|chunk| {
            EmbedBuilder::new_common()
                .set_color(Color::BLURPLE)
                .set_author_to_user(&author)
                .set_title(format!("📖 Bestiário — {}", category.display_name()))
                .set_description(format!("{header}\n\n{}", chunk.join("\n")))
                .add_footer_text(
                    "Use /bestiario alvo:<nome> para ver imunidades, drops e Auto-Farm!",
                )
        })
        .collect::<Vec<_>>();

    EmbedPagination::new(ctx, pages).send().await?;
    Ok(())
}
