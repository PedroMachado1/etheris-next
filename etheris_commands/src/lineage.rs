use etheris_core::{
    effective_offline_cap_hours, purchase_lineage_upgrade, LineageUpgradeKind,
    MAX_RELIC_VAULT_SLOTS,
};

use crate::prelude::*;

#[command("Veja o histórico da sua linhagem, geração, heranças e compre upgrades permanentes!")]
#[name("linhagem")]
pub async fn lineage(
    mut ctx: CommandContext,
    #[rename("melhorar")]
    #[description("Comprar upgrade permanente de Linhagem: offline, xp, orbs")]
    upgrade: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let mut account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    if let Some(ref raw_upgrade) = upgrade {
        let Some(kind) = LineageUpgradeKind::from_str_flexible(raw_upgrade) else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!(
                        "upgrade `{raw_upgrade}` inválido. Opções: `offline`, `xp`, `orbs`."
                    ),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        match purchase_lineage_upgrade(&mut account.state, kind) {
            Ok(receipt) => {
                ctx.db().accounts().save(account).await?;
                let embed = EmbedBuilder::new_common()
                    .set_color(Color::LIGHT_GREEN)
                    .set_author_to_user(&author)
                    .set_title("✨ Aprimoramento de Linhagem Adquirido!")
                    .set_description(format!(
                        "{} **{}** evoluído para **`{}/{}`**!\n\n> {}\n\n💳 **Custo:** `{}` pts · **Pontos Restantes:** `{}` pts",
                        receipt.kind.emoji(),
                        receipt.kind.display_name(),
                        receipt.new_rank,
                        receipt.max_rank,
                        receipt.kind.description(),
                        receipt.cost_paid.to_readable_string(),
                        receipt.remaining_points.to_readable_string()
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

    let xp_pct = (state.lineage_bonuses.xp_multiplier_bonus * 100.0).round() as i64;
    let total_offline_h = effective_offline_cap_hours(state);
    let bonuses_text = format!(
        "⏳ **Teto Offline Efetivo:** `{}h` *(+{}h da linhagem)*\n🌀 **Bônus de XP:** `+{}%`\n💰 **Herança ao Registrar:** `+{} ◎` iniciais",
        total_offline_h,
        state.lineage_bonuses.extra_offline_hours,
        xp_pct,
        state.lineage_bonuses.starting_orbs.to_readable_string()
    );

    let upgrades_text = LineageUpgradeKind::ALL
        .iter()
        .map(|kind| {
            let rank = kind.current_rank(&state.lineage_bonuses);
            let max = kind.max_rank();
            let cost_str = match kind.next_cost(&state.lineage_bonuses) {
                Some(cost) => format!("Próximo: **`{cost} pts`**"),
                None => "**`MAX`**".to_string(),
            };
            format!(
                "{} **{}** (`{rank}/{max}`) — {cost_str}\n  > {}",
                kind.emoji(),
                kind.display_name(),
                kind.description()
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let embed = EmbedBuilder::new_common()
        .set_color(Color::BLURPLE)
        .set_author_to_user(&author)
        .set_title("🧬 Linhagem de Etheris")
        .set_description(format!(
            "🧬 **Geração Atual:** `#{}`\n✨ **Pontos de Linhagem:** `{}`\n📜 **Receitas Herdadas:** `{}`\n🌍 **Quests de Mundo:** `{}` · 📖 **Lore:** `{}`\n📚 **Bestiário Descoberto:** `{}`\n🏺 **Baú de Relíquias:** `{}/{}`",
            state.generation,
            state.lineage_points.to_readable_string(),
            state.unlocked_recipes.len(),
            state.world_quests_completed.len(),
            state.discovered_lore.len(),
            state.bestiary.len(),
            state.relic_vault.len(),
            MAX_RELIC_VAULT_SLOTS
        ))
        .add_not_inlined_field("Bônus Ativos da Linhagem", bonuses_text)
        .add_not_inlined_field("Upgrades Permanentes (`/linhagem melhorar:<tipo>`)", upgrades_text)
        .add_not_inlined_field("Últimos Personagens Caídos", &fallen_text)
        .add_footer_text("Use /linhagem melhorar:offline | xp | orbs · /reliquias para o baú");

    ctx.reply(Response::from(embed)).await?;
    Ok(())
}
