use chrono::Utc;
use etheris_core::{
    xp_to_next_level, ActiveSlayerContract, SlayerTier, ALL_SLAYER_SHOP_ITEMS, SLAYER_REROLL_COST,
};
use etheris_data::items;
use etheris_database::combat_v2_service::{
    assign_character_slayer_contract, buy_slayer_shop_item, cancel_character_slayer_contract,
    reroll_character_slayer_contract,
};

use crate::prelude::*;

fn format_contract_block(contract: &ActiveSlayerContract) -> String {
    let hazard_line = match contract.hazard {
        Some(anom) => {
            let prot = anom
                .protection_item_id()
                .and_then(items::get_item)
                .map(|i| format!(" (Proteção: {} **{}**)", i.emoji, i.display_name))
                .unwrap_or_default();
            format!("\n⚠️ **Perigo:** {anom}{prot}")
        }
        None => String::new(),
    };
    format!(
        "{} **{}** ({})\n🎯 **Alvo:** **{}** (`{}/{}` abates)\n📍 **Região:** {}\n🎁 **Recompensa:** `{} 🪙` + `{} XP Slayer`{hazard_line}",
        contract.tier.emoji(),
        contract.tier.display_name(),
        contract.enemy_id,
        contract.enemy_name,
        contract.progress,
        contract.required_kills,
        contract.region.display_name(),
        contract.coin_reward,
        contract.xp_reward,
    )
}

#[command("Aceite contratos Slayer regionais, ganhe Moedas Slayer e compre proteção ambiental!")]
#[name("slayer")]
#[character_required(true)]
pub async fn slayer(
    mut ctx: CommandContext,
    #[rename("acao")]
    #[description("Ação desejada: status (padrão), novo, rerolar, cancelar, loja, comprar")]
    action: Option<String>,
    #[rename("alvo")]
    #[description("Tier desejado (Iniciante/Médio/Difícil/Elite) ou item da loja para comprar")]
    target: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let mut character = parse_user_character!(ctx, author);

    let mode = action
        .as_deref()
        .map(|s| clear_string(s.trim()))
        .unwrap_or_else(|| "status".to_string());

    if matches!(mode.as_str(), "novo" | "contrato" | "pegar" | "new") {
        let tier = if let Some(ref raw) = target {
            let Some(parsed) = SlayerTier::from_str_flexible(raw) else {
                let tiers = SlayerTier::ALL
                    .iter()
                    .map(|t| format!("{} `{}`", t.emoji(), t.display_name()))
                    .collect::<Vec<_>>()
                    .join(" · ");
                ctx.reply(
                    Response::new_user_reply(
                        &author,
                        format!("tier `{raw}` inválido. Opções: {tiers}."),
                    )
                    .add_emoji_prefix(emojis::ERROR),
                )
                .await?;
                return Ok(());
            };
            Some(parsed)
        } else {
            None
        };

        match assign_character_slayer_contract(&mut character, tier, Utc::now()) {
            Ok(contract) => {
                ctx.db().characters().save(character).await?;
                let embed = EmbedBuilder::new_common()
                    .set_color(Color::ORANGE)
                    .set_author_to_user(&author)
                    .set_title("🎯 Novo Contrato Slayer Aceito!")
                    .set_description(format_contract_block(&contract))
                    .add_footer_text(format!(
                        "Viaje até {} e use /caçar ou Auto-Farm!",
                        contract.region.display_name()
                    ));
                ctx.reply(Response::from(embed)).await?;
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

    if matches!(mode.as_str(), "rerolar" | "trocar" | "reroll") {
        let tier = target.as_deref().and_then(SlayerTier::from_str_flexible);
        match reroll_character_slayer_contract(&mut character, tier, Utc::now()) {
            Ok(contract) => {
                let coins_left = character.slayer.coins;
                ctx.db().characters().save(character).await?;
                let embed = EmbedBuilder::new_common()
                    .set_color(Color::LIGHT_YELLOW)
                    .set_author_to_user(&author)
                    .set_title("🔄 Contrato Slayer Rerolado!")
                    .set_description(format!(
                        "{}\n\n💳 **Custo:** `{SLAYER_REROLL_COST} 🪙` · **Saldo:** `{coins_left} 🪙`",
                        format_contract_block(&contract)
                    ));
                ctx.reply(Response::from(embed)).await?;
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

    if matches!(mode.as_str(), "cancelar" | "abandonar" | "cancel") {
        match cancel_character_slayer_contract(&mut character) {
            Ok(removed) => {
                ctx.db().characters().save(character).await?;
                ctx.reply(
                    Response::new_user_reply(
                        &author,
                        format!(
                            "contrato contra **{}** cancelado (sequência de contratos resetada para `0`).",
                            removed.enemy_name
                        ),
                    )
                    .add_emoji_prefix("🗑️"),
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

    if matches!(mode.as_str(), "loja" | "shop") {
        let lines = ALL_SLAYER_SHOP_ITEMS
            .iter()
            .map(|it| {
                let emoji = items::get_item(it.item_id)
                    .map(|d| d.emoji.to_string())
                    .unwrap_or_else(|| "🎁".to_string());
                format!(
                    "• {emoji} **{}** (`{}x`) — **`{} 🪙`**\n  > {}",
                    it.display_name, it.quantity, it.coin_cost, it.description
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");

        let embed = EmbedBuilder::new_common()
            .set_color(Color::LIGHT_YELLOW)
            .set_author_to_user(&author)
            .set_title(format!(
                "🛒 Loja Slayer — Saldo: {} 🪙",
                character.slayer.coins
            ))
            .set_description(lines)
            .add_footer_text("Use /slayer acao:comprar alvo:<nome> para adquirir");

        ctx.reply(Response::from(embed)).await?;
        return Ok(());
    }

    if matches!(mode.as_str(), "comprar" | "buy") {
        let Some(query) = target else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "informe em **alvo** qual item da Loja Slayer deseja comprar (veja `/slayer acao:loja`).",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        match buy_slayer_shop_item(&mut character, &query) {
            Ok(item) => {
                let balance = character.slayer.coins;
                ctx.db().characters().save(character).await?;
                let emoji = items::get_item(item.item_id)
                    .map(|d| d.emoji.to_string())
                    .unwrap_or_else(|| "🎁".to_string());
                ctx.reply(
                    Response::new_user_reply(
                        &author,
                        format!(
                            "você comprou **{}x {emoji} {}** por `{}` 🪙! Saldo restante: `{}` 🪙.",
                            item.quantity, item.display_name, item.coin_cost, balance
                        ),
                    )
                    .add_emoji_prefix("🛒"),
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

    if !matches!(mode.as_str(), "status" | "ver" | "") {
        ctx.reply(
            Response::new_user_reply(
                &author,
                format!("ação `{mode}` inválida. Use `status`, `novo`, `rerolar`, `cancelar`, `loja` ou `comprar`."),
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    }

    let lv = character.slayer.level();
    let next_xp = match xp_to_next_level(character.slayer.xp) {
        Some(rem) => format!("faltam `{} XP`", rem.to_readable_string()),
        None => "`MAX`".to_string(),
    };
    let unlocked_tiers = SlayerTier::ALL
        .iter()
        .map(|t| {
            let ok = t.is_unlocked(lv, character.pl);
            format!(
                "{} {} **{}** *(Nv {} ou {} PL)*",
                if ok { "✅" } else { "🔒" },
                t.emoji(),
                t.display_name(),
                t.required_slayer_level(),
                t.required_pl_alternative()
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let contract_text = match &character.slayer.active_contract {
        Some(c) => format_contract_block(c),
        None => "Nenhum contrato ativo. Use `/slayer acao:novo` para receber um alvo!".to_string(),
    };

    let embed = EmbedBuilder::new_common()
        .set_color(Color::ORANGE)
        .set_author_to_user(&author)
        .set_title("🎯 Painel Slayer")
        .set_description(format!(
            "**Nível Slayer:** `Nv {lv}` (`{} XP` · {next_xp})\n**Moedas Slayer:** `{} 🪙`\n**Contratos Concluídos:** `{}` · **Sequência:** `{}` *(+50% a cada 5)*",
            character.slayer.xp.to_readable_string(),
            character.slayer.coins.to_readable_string(),
            character.slayer.completed_contracts,
            character.slayer.streak
        ))
        .add_not_inlined_field("Contrato Atual", contract_text)
        .add_not_inlined_field("Tiers de Contrato", unlocked_tiers)
        .add_footer_text(format!(
            "/slayer acao:novo · /slayer acao:rerolar ({SLAYER_REROLL_COST} 🪙) · /slayer acao:loja"
        ));

    ctx.reply(Response::from(embed)).await?;
    Ok(())
}
