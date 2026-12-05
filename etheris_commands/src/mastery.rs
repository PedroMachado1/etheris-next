use etheris_core::{
    actions_for_profession, compute_astrology_bonuses, effective_offline_cap_hours,
    find_action_in_profession, has_checkpoint, max_pool_xp, node_mastery_level, node_mastery_xp,
    pool_percent, pool_xp, spend_mastery_pool, unlocked_checkpoints, MasteryCheckpoint,
    ProfessionKind, MAX_MASTERY_LEVEL, MAX_OFFLINE_HOURS,
};

use crate::prelude::*;

fn render_progress_bar(percent: f64) -> String {
    let filled = ((percent / 100.0) * 10.0).floor().clamp(0.0, 10.0) as usize;
    let empty = 10 - filled;
    format!("[{}{}]", "█".repeat(filled), "░".repeat(empty))
}

#[command("Consulte seu Pool de Maestria permanente, sinergias e constelações de Astrologia!")]
#[name("maestria")]
pub async fn mastery(
    mut ctx: CommandContext,
    #[rename("profissao")]
    #[description("Profissão para inspecionar ou investir XP do Pool")]
    profession_input: Option<String>,
    #[rename("investir_acao")]
    #[description("Nome ou ID da ação onde investir XP do Pool (requer profissao e xp)")]
    invest_action: Option<String>,
    #[rename("xp")]
    #[description("Quantidade de XP do Pool de Maestria para investir")]
    xp_amount: Option<i64>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let mut account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    if invest_action.is_some() || xp_amount.is_some() {
        let (Some(prof_str), Some(action_query), Some(xp_val)) =
            (&profession_input, &invest_action, xp_amount)
        else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    "para investir XP do Pool de Maestria, informe **profissao**, **investir_acao** e **xp**!",
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        let Some(prof) = ProfessionKind::from_str_flexible(prof_str) else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!("profissão `{prof_str}` não encontrada."),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        if xp_val <= 0 {
            ctx.reply(
                Response::new_user_reply(&author, "o valor de `xp` deve ser maior que zero!")
                    .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        }

        let Some(action) = find_action_in_profession(prof, action_query) else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!(
                        "ação `{action_query}` não encontrada em **{}**.",
                        prof.display_name()
                    ),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        match spend_mastery_pool(&mut account.state, prof, action.id, xp_val as u64) {
            Ok(report) => {
                let new_pool_pct = pool_percent(&account.state, prof);
                ctx.db().accounts().save(account).await?;

                let mut msg = format!(
                    "você investiu **{} XP** do Pool de **{}** em **{}** (`Nv {}` ➔ **`Nv {}`**)! Pool restante: `{:.1}%`.",
                    report.pool_xp_spent.to_readable_string(),
                    prof.display_name(),
                    action.display_name,
                    report.node_level_before,
                    report.node_level_after,
                    new_pool_pct
                );
                if !report.lost_checkpoints.is_empty() {
                    let lost = report
                        .lost_checkpoints
                        .iter()
                        .map(|cp| cp.to_string())
                        .collect::<Vec<_>>()
                        .join(", ");
                    msg.push_str(&format!("\n⚠️ **Atenção:** este gasto desativou temporariamente o(s) marco(s): **{lost}**."));
                }

                ctx.reply(Response::new_user_reply(&author, msg).add_emoji_prefix(emojis::SUCCESS))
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

    if let Some(prof_str) = profession_input {
        let Some(prof) = ProfessionKind::from_str_flexible(&prof_str) else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!("profissão `{prof_str}` não encontrada."),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        let cur_pool = pool_xp(&account.state, prof);
        let max_pool = max_pool_xp(prof);
        let pct = pool_percent(&account.state, prof);

        let checkpoints_text = MasteryCheckpoint::ALL
            .iter()
            .map(|cp| {
                let active = has_checkpoint(&account.state, prof, *cp);
                let icon = if active { "✅" } else { "⬜" };
                format!("{icon} **{}**: {}", cp, cp.description(prof))
            })
            .collect::<Vec<_>>()
            .join("\n");

        let nodes_text = actions_for_profession(prof)
            .into_iter()
            .map(|a| {
                let n_lv = node_mastery_level(&account.state, prof, a.id);
                let n_xp = node_mastery_xp(&account.state, prof, a.id);
                format!(
                    "• **{}** (`{}`): `Nv {}/{}` ({} XP)",
                    a.display_name,
                    a.id,
                    n_lv,
                    MAX_MASTERY_LEVEL,
                    n_xp.to_readable_string()
                )
            })
            .collect::<Vec<_>>()
            .join("\n");

        let embed = EmbedBuilder::new_common()
            .set_color(Color::BLURPLE)
            .set_author_to_user(&author)
            .set_title(format!("🏆 Maestria — {} {}", prof.emoji(), prof.display_name()))
            .set_description(format!(
                "**Pool da Profissão:** `{}` `({:.1}%)`\n`{}` / `{}` XP\n*A Maestria sobrevive permanentemente entre gerações da Linhagem!*",
                render_progress_bar(pct),
                pct,
                cur_pool.to_readable_string(),
                max_pool.to_readable_string(),
            ))
            .add_not_inlined_field("Marcos do Pool (10% / 25% / 50% / 95%)", checkpoints_text)
            .add_not_inlined_field("Maestria por Nó / Receita", nodes_text)
            .add_footer_text(format!(
                "Use /maestria profissao:{} investir_acao:<id> xp:<quantia> para evoluir um nó",
                prof.key()
            ));

        ctx.reply(Response::from(embed)).await?;
        return Ok(());
    }

    let pools_summary = ProfessionKind::ALL
        .iter()
        .map(|&prof| {
            let pct = pool_percent(&account.state, prof);
            let cur = pool_xp(&account.state, prof);
            let max = max_pool_xp(prof);
            let cps = unlocked_checkpoints(&account.state, prof);
            let cp_badges = if cps.is_empty() {
                "nenhum marco".to_string()
            } else {
                cps.iter()
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
                    .join(" · ")
            };
            format!(
                "{} **{}**: `{:.1}%` `{}`/`{}` ({})",
                prof.emoji(),
                prof.display_name(),
                pct,
                cur.to_readable_string(),
                max.to_readable_string(),
                cp_badges
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let astro = compute_astrology_bonuses(&account.state);
    let offline_cap = effective_offline_cap_hours(&account.state);
    let astro_text = format!(
        "⏳ **Teto Offline Atual:** `{offline_cap}h / {MAX_OFFLINE_HOURS}h` *(Astrologia +{0}h · Linhagem +{1}h)*\n⛏️ Velocidade Coleta: `+{2:.0}%` · ⚒️ Produção Vel/Pres: `+{3:.0}% / +{4:.0}%`\n🌿 Duplo Natureza: `+{5:.0}%` · ✨ Global XP/Vel/Maestria: `+{6:.0}% / +{7:.0}% / +{8:.0}%`",
        astro.extra_offline_hours,
        account.state.lineage_bonuses.extra_offline_hours,
        astro.gathering_speed_bonus * 100.0,
        astro.production_speed_bonus * 100.0,
        astro.production_preservation_bonus * 100.0,
        astro.nature_double_chance * 100.0,
        astro.global_xp_bonus * 100.0,
        astro.global_speed_bonus * 100.0,
        astro.global_mastery_xp_bonus * 100.0,
    );

    let embed = EmbedBuilder::new_common()
        .set_color(Color::LIGHT_YELLOW)
        .set_author_to_user(&author)
        .set_title("Maestria Permanente da Conta & Astrologia Etérea")
        .set_description(pools_summary)
        .add_not_inlined_field("Bênçãos das Constelações & Teto Offline", astro_text)
        .add_footer_text("Use /maestria profissao:<nome> para ver sinergias de 95% e nós");

    ctx.reply(Response::from(embed)).await?;
    Ok(())
}
