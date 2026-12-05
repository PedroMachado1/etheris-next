use etheris_core::{EquipmentSlot, MAX_RELIC_VAULT_SLOTS};
use etheris_database::equipment_service::{
    deposit_relic_to_vault, effective_character_loadout, withdraw_relic_from_vault,
};

use crate::prelude::*;

#[command("Gerencie seu Baú de Relíquias permanente (3 slots) entre gerações!")]
#[name("reliquias")]
pub async fn relics(
    mut ctx: CommandContext,
    #[rename("acao")]
    #[description("Ação desejada: ver (padrão), guardar ou retirar")]
    action: Option<String>,
    #[rename("alvo")]
    #[description(
        "Para guardar: índice (#1) ou nome da relíquia; para retirar: slot do baú (1 a 3)"
    )]
    target: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let mut account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    let mode = action
        .as_deref()
        .map(|s| clear_string(s.trim()))
        .unwrap_or_else(|| "ver".to_string());

    if matches!(mode.as_str(), "guardar" | "depositar" | "store") {
        let Some(query) = target else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "informe em **alvo** qual relíquia da sua bolsa deseja guardar (ex: `1` ou nome).",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        let Some(mut character) = ctx
            .db()
            .characters()
            .get_by_user(&author.id.to_string())
            .await?
        else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "você precisa de um personagem vivo para guardar relíquias da bolsa! Use **/registrar**.",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        match deposit_relic_to_vault(&mut character, &mut account.state, &query) {
            Ok(relic) => {
                let vault_len = account.state.relic_vault.len();
                ctx.db().characters().save(character).await?;
                ctx.db().accounts().save(account).await?;
                ctx.reply(
                    Response::new_user_reply(
                        &author,
                        format!(
                            "relíquia **{}** ({}) guardada com segurança no Baú Permanente (`{}/{}`)!",
                            relic.display_name, relic.rarity, vault_len, MAX_RELIC_VAULT_SLOTS
                        ),
                    )
                    .add_emoji_prefix("🏛️✅"),
                )
                .await?;
            }
            Err(err) => {
                ctx.reply(
                    Response::new_user_reply(&author, format!("{err}"))
                        .add_emoji_prefix(emojis::ERROR),
                )
                .await?;
            }
        }
        return Ok(());
    }

    if matches!(mode.as_str(), "retirar" | "sacar" | "withdraw") {
        let Some(target_str) = target else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "informe em **alvo** o número do slot do baú que deseja retirar (`1`, `2` ou `3`).",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        let cleaned = target_str
            .trim()
            .strip_prefix('#')
            .unwrap_or(target_str.trim());
        let Ok(slot_num) = cleaned.parse::<usize>() else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "o **alvo** para retirar deve ser um número de slot entre `1` e `3`!",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        let Some(mut character) = ctx
            .db()
            .characters()
            .get_by_user(&author.id.to_string())
            .await?
        else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "você precisa de um personagem vivo para retirar relíquias para a bolsa! Crie um sucessor com **/registrar** antes.",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        match withdraw_relic_from_vault(&mut character, &mut account.state, slot_num) {
            Ok(relic) => {
                ctx.db().characters().save(character).await?;
                ctx.db().accounts().save(account).await?;
                ctx.reply(
                    Response::new_user_reply(
                        &author,
                        format!(
                            "relíquia **{}** ({}) retirada para a bolsa do seu personagem! Use **/equipar item:\"{}\"** ou cuide para não perdê-la em batalha.",
                            relic.display_name, relic.rarity, relic.display_name
                        ),
                    )
                    .add_emoji_prefix("🌟"),
                )
                .await?;
            }
            Err(err) => {
                ctx.reply(
                    Response::new_user_reply(&author, format!("{err}"))
                        .add_emoji_prefix(emojis::ERROR),
                )
                .await?;
            }
        }
        return Ok(());
    }

    if !matches!(mode.as_str(), "ver" | "listar" | "status" | "") {
        ctx.reply(
            Response::new_user_reply(
                &author,
                format!("ação `{mode}` não reconhecida. Use `ver`, `guardar` ou `retirar`."),
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    }

    let mut embed = EmbedBuilder::new_common()
        .set_color(Color::LIGHT_YELLOW)
        .set_author_to_user(&author)
        .set_title(format!(
            "Baú de Relíquias Permanente ({}/{})",
            account.state.relic_vault.len(),
            MAX_RELIC_VAULT_SLOTS
        ))
        .set_description(
            "Relíquias guardadas neste baú sobrevivem permanentemente à morte do personagem e ficam disponíveis para gerações futuras.",
        )
        .add_footer_text("Use /reliquias acao:guardar alvo:<# ou nome> ou acao:retirar alvo:<1..3>");

    for slot in 0..MAX_RELIC_VAULT_SLOTS {
        if let Some(relic) = account.state.relic_vault.get(slot) {
            let stats_parts = relic.stats.format_summary_parts();
            let stats_line = if stats_parts.is_empty() {
                String::new()
            } else {
                format!("\nStats: `{}`", stats_parts.join(", "))
            };
            embed = embed.add_not_inlined_field(
                format!(
                    "Baú #{} — {} ({} · {} {})",
                    slot + 1,
                    relic.display_name,
                    relic.rarity,
                    relic.slot.emoji(),
                    relic.slot.display_name()
                ),
                format!("{}{stats_line}", relic.passive_description),
            );
        } else {
            embed = embed.add_not_inlined_field(format!("Baú #{}", slot + 1), "*[Slot Vazio]*");
        }
    }

    if let Some(character) = ctx
        .db()
        .characters()
        .get_by_user(&author.id.to_string())
        .await?
    {
        let loadout = effective_character_loadout(&character);
        let mut equipped_lines = Vec::new();
        for eq_slot in EquipmentSlot::ALL {
            if let Some(etheris_core::EquippedItem::Relic(r)) = loadout.slot(eq_slot) {
                equipped_lines.push(format!(
                    "• {} **{}:** 🌟 **{}** ({})",
                    eq_slot.emoji(),
                    eq_slot.display_name(),
                    r.display_name,
                    r.rarity
                ));
            }
        }
        if !equipped_lines.is_empty() {
            embed = embed.add_not_inlined_field(
                format!("Relíquias Equipadas em {}", character.name),
                equipped_lines.join("\n"),
            );
        }

        let bag_text = if character.relic_bag.is_empty() {
            "Nenhuma relíquia na mochila.".to_string()
        } else {
            character
                .relic_bag
                .iter()
                .enumerate()
                .map(|(idx, r)| {
                    format!(
                        "• `#{}` **{}** ({} · {} {}) — *{}*",
                        idx + 1,
                        r.display_name,
                        r.rarity,
                        r.slot.emoji(),
                        r.slot.display_name(),
                        r.passive_description
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        };

        embed = embed.add_not_inlined_field(
            format!(
                "Mochila de Relíquias de {} ({}) ⚠️ Perde ao morrer",
                character.name,
                character.relic_bag.len()
            ),
            bag_text,
        );
    }

    ctx.reply(Response::from(embed)).await?;
    Ok(())
}
