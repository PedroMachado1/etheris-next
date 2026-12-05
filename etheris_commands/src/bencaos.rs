use etheris_core::{EtherBlessingKind, MAX_ACTIVE_BLESSINGS};
use etheris_database::combat_v2_service::{
    clear_character_blessings, toggle_character_blessing,
};

use crate::prelude::*;

#[command("Ative ou desative até 2 Bênçãos de Éter para seus combates!")]
#[name("bencaos")]
#[character_required(true)]
pub async fn bencaos(
    mut ctx: CommandContext,
    #[rename("bencao")]
    #[description("Nome da bênção para alternar, ou 'limpar' para desativar todas")]
    blessing_input: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let mut character = parse_user_character!(ctx, author);

    if let Some(raw) = blessing_input {
        let norm = clear_string(raw.trim());
        if matches!(norm.as_str(), "limpar" | "desativar" | "clear" | "nenhuma") {
            clear_character_blessings(&mut character);
            ctx.db().characters().save(character).await?;
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "todas as **Bênçãos de Éter** foram desativadas.",
                )
                .add_emoji_prefix("✨"),
            )
            .await?;
            return Ok(());
        }

        let Some(kind) = EtherBlessingKind::from_str_flexible(&raw) else {
            let valid = EtherBlessingKind::ALL
                .iter()
                .map(|b| format!("{} `{}`", b.emoji(), b.display_name()))
                .collect::<Vec<_>>()
                .join(", ");
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!("bênção `{raw}` não encontrada.\nOpções: {valid}, ou `limpar`."),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        match toggle_character_blessing(&mut character, kind) {
            Ok(now_active) => {
                let total_cost = character.active_blessings.total_ether_per_turn();
                let active_count = character.active_blessings.active.len();
                ctx.db().characters().save(character).await?;

                let status_verb = if now_active {
                    "**ativada**"
                } else {
                    "**desativada**"
                };
                let embed = EmbedBuilder::new_common()
                    .set_color(if now_active {
                        Color::CYAN
                    } else {
                        Color::LIGHT_GRAY
                    })
                    .set_author_to_user(&author)
                    .set_title(format!("{} Bênção {status_verb}!", kind.emoji()))
                    .set_description(format!(
                        "**{}** ({})\nConsumirá `{}` {} Éter/turno quando ativa.\n**Slots usados:** `{active_count}/{MAX_ACTIVE_BLESSINGS}` · **Custo total:** `{total_cost}` Éter/turno",
                        kind.display_name(),
                        kind.description(),
                        kind.ether_per_turn(),
                        emojis::ETHER
                    ))
                    .add_footer_text("Use /bencaos sem argumentos para ver todas as bênçãos");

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

    let total_cost = character.active_blessings.total_ether_per_turn();
    let active_count = character.active_blessings.active.len();

    let list_text = EtherBlessingKind::ALL
        .iter()
        .map(|b| {
            let active = character.active_blessings.contains(*b);
            let badge = if active { "✅ ATIVA" } else { "⬜ Inativa" };
            format!(
                "{badge} · {} **{}** (`{} {} Éter/t`)\n> {}",
                b.emoji(),
                b.display_name(),
                b.ether_per_turn(),
                emojis::ETHER,
                b.description()
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n");

    let embed = EmbedBuilder::new_common()
        .set_color(Color::BLURPLE)
        .set_author_to_user(&author)
        .set_title(format!(
            "✨ Bênçãos de Éter ({active_count}/{MAX_ACTIVE_BLESSINGS} ativas)"
        ))
        .set_description(format!(
            "**Manutenção atual:** `{total_cost}` {} Éter por turno seu em combate.\nSe seu Éter ficar abaixo do custo, suas Bênçãos ficam suspensas até recuperar Éter.\n\n{list_text}",
            emojis::ETHER
        ))
        .add_footer_text("Use /bencaos bencao:<nome> para ativar/desativar, ou 'limpar'");

    ctx.reply(Response::from(embed)).await?;
    Ok(())
}
