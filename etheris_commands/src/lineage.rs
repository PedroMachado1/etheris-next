use etheris_core::MAX_RELIC_VAULT_SLOTS;

use crate::prelude::*;

#[command("Veja o histórico da sua linhagem, geração e heranças entre mortes!")]
#[name("linhagem")]
pub async fn lineage(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;
    let state = &account.state;

    let fallen_text = if state.fallen_characters.is_empty() {
        "Nenhum personagem caído registrado ainda.".to_string()
    } else {
        state
            .fallen_characters
            .iter()
            .rev()
            .take(5)
            .map(|f| {
                format!(
                    "• **{}** (Gen #{}) — `{} PL` · {} anos · `{}` (+{} pts)",
                    f.name, f.generation, f.power_level, f.age, f.cause, f.points_awarded
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };

    let embed = EmbedBuilder::new_common()
        .set_color(Color::BLURPLE)
        .set_author_to_user(&author)
        .set_title("Linhagem de Etheris")
        .set_description(format!(
            "🧬 **Geração Atual:** `#{}`\n✨ **Pontos de Linhagem:** `{}`\n📜 **Receitas Herdadas:** `{}`\n📖 **Bestiário Descoberto:** `{}`\n🏺 **Baú de Relíquias:** `{}/{}`",
            state.generation,
            state.lineage_points.to_readable_string(),
            state.unlocked_recipes.len(),
            state.bestiary.len(),
            state.relic_vault.len(),
            MAX_RELIC_VAULT_SLOTS
        ))
        .add_not_inlined_field("Últimos Personagens Caídos", &fallen_text)
        .add_footer_text("Use /reliquias para inspecionar o seu Baú de Relíquias");

    ctx.reply(Response::from(embed)).await?;
    Ok(())
}
