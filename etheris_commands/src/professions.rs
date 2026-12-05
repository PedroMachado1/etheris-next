use etheris_core::{
    actions_for_profession, compute_action_modifiers, get_action, node_mastery_level, pool_percent,
    xp_to_next_level, ProfessionCategory, ProfessionKind, MAX_PROFESSION_LEVEL,
};
use etheris_data::items;
use etheris_database::idle_service::world_region_to_core;

use crate::prelude::*;

#[command("Veja suas 9 profissões, bônus regionais e nós disponíveis em Etheris!")]
#[name("profissoes")]
#[character_required(true)]
pub async fn professions(
    mut ctx: CommandContext,
    #[rename("profissao")]
    #[description("Profissão para detalhar nós e receitas (ex: mineracao, ferraria, culinaria)")]
    profession_input: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let character = parse_user_character!(ctx, author);
    let account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;
    let core_region = world_region_to_core(character.region);

    if let Some(query) = profession_input {
        let Some(prof) = ProfessionKind::from_str_flexible(&query) else {
            let list = ProfessionKind::ALL
                .iter()
                .map(|p| format!("{} **{}**", p.emoji(), p.display_name()))
                .collect::<Vec<_>>()
                .join(", ");
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!("profissão `{query}` não encontrada.\nProfissões disponíveis: {list}"),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };

        let char_level = character.professions.level(prof);
        let char_xp = character.professions.xp(prof);
        let pool_pct = pool_percent(&account.state, prof);
        let actions = actions_for_profession(prof);

        let next_text = match xp_to_next_level(char_xp) {
            Some(rem) => format!("faltam `{}` XP", rem.to_readable_string()),
            None => "Nível Máximo!".to_string(),
        };

        let mut lines = Vec::new();
        for action in actions {
            let mods = compute_action_modifiers(&account.state, action, core_region);
            let mastery_lv = node_mastery_level(&account.state, prof, action.id);
            let biome_ok = action.is_available_in_region(core_region);
            let level_ok = char_level >= action.required_level;

            let status = if !level_ok {
                format!("🔒 Nv {}", action.required_level)
            } else if !biome_ok {
                "🚫 Outro bioma".to_string()
            } else {
                "✅ Disponível".to_string()
            };

            let out_label = items::get_item(action.output_item_id)
                .map(|i| format!("{} {}", i.emoji, i.display_name))
                .unwrap_or_else(|| action.output_item_id.to_string());

            let inputs_label = if action.inputs.is_empty() {
                "Coleta direta".to_string()
            } else {
                action
                    .inputs
                    .iter()
                    .map(|inp| {
                        let name = items::get_item(inp.item_id)
                            .map(|i| i.display_name)
                            .unwrap_or(inp.item_id);
                        format!("{}x {name}", inp.quantity)
                    })
                    .collect::<Vec<_>>()
                    .join(" + ")
            };

            lines.push(format!(
                "**{}** (`{}`) · {}\n> Nv Req: `{}` · Maestria: `Nv {}/99` · Tempo: `{:.1}s` · +{} XP\n> {} ➔ **{}x** {out_label} *(Duplo {:.0}% · Preservação {:.0}%)*",
                action.display_name,
                action.id,
                status,
                action.required_level,
                mastery_lv,
                mods.effective_interval_ms as f64 / 1000.0,
                action.base_xp,
                inputs_label,
                action.output_quantity,
                mods.double_chance * 100.0,
                mods.preservation_chance * 100.0,
            ));
        }

        let embed = EmbedBuilder::new_common()
            .set_color(Color::CYAN)
            .set_author_to_user(&author)
            .set_title(format!(
                "{} {} — Nv {}/{} ({})",
                prof.emoji(),
                prof.display_name(),
                char_level,
                MAX_PROFESSION_LEVEL,
                prof.category().display_name()
            ))
            .set_description(format!(
                "📍 **Região:** {} ({})\n✨ **XP:** `{}` ({}) · 🏆 **Pool de Maestria:** `{:.1}%`\n\n{}",
                character.region,
                character.region.kind(),
                char_xp.to_readable_string(),
                next_text,
                pool_pct,
                lines.join("\n\n")
            ))
            .add_footer_text(format!(
                "Use /idle iniciar profissao:{} para começar",
                prof.key()
            ));

        ctx.reply(Response::from(embed)).await?;
        return Ok(());
    }

    let format_group = |category: ProfessionCategory| -> String {
        ProfessionKind::ALL
            .iter()
            .filter(|p| p.category() == category)
            .map(|&p| {
                let lv = character.professions.level(p);
                let xp = character.professions.xp(p);
                let pool = pool_percent(&account.state, p);
                let next = match xp_to_next_level(xp) {
                    Some(rem) => format!("faltam `{} XP`", rem.to_readable_string()),
                    None => "`MAX`".to_string(),
                };
                format!(
                    "{} **{}**: `Nv {}/{}` ({}) · Pool `{:.1}%`",
                    p.emoji(),
                    p.display_name(),
                    lv,
                    MAX_PROFESSION_LEVEL,
                    next,
                    pool
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };

    let regional_bonus = if core_region.is_city() {
        format!(
            "🏙️ Bônus de Cidade em **{}**: **+{:.0}%** velocidade e **+{:.0}%** preservação na Produção!",
            character.region,
            core_region.city_production_speed_bonus() * 100.0,
            core_region.city_production_preservation_bonus() * 100.0
        )
    } else if core_region.astrology_speed_bonus() > 0.0 {
        format!(
            "🔮 Céu Etéreo em **{}**: **+{:.0}%** velocidade em Astrologia Etérea!",
            character.region,
            core_region.astrology_speed_bonus() * 100.0
        )
    } else {
        format!(
            "{} Região atual: **{}** ({}) — nós de coleta disponíveis dependem do bioma.",
            character.region.kind().emoji_str(),
            character.region,
            character.region.kind()
        )
    };

    let active_idle_text = match &character.active_idle {
        Some(session) => {
            let name = get_action(&session.action_id)
                .map(|a| a.display_name)
                .unwrap_or(&session.action_id);
            format!(
                "{} **{}** — `{}` (em {})",
                session.profession.emoji(),
                session.profession.display_name(),
                name,
                session.region.display_name()
            )
        }
        None => "Nenhuma atividade idle ativa (`/idle iniciar`).".to_string(),
    };

    let embed = EmbedBuilder::new_common()
        .set_color(Color::LIGHT_GREEN)
        .set_author_to_user(&author)
        .set_title(format!(
            "Profissões de {} (Nível Total: {})",
            character.name,
            character.professions.total_level()
        ))
        .set_description(format!(
            "{regional_bonus}\n⏳ **Idle Ativo:** {active_idle_text}"
        ))
        .add_not_inlined_field(
            "Coleta (por bioma)",
            format_group(ProfessionCategory::Gathering),
        )
        .add_not_inlined_field(
            "Produção (bônus nas cidades)",
            format_group(ProfessionCategory::Production),
        )
        .add_not_inlined_field("Suporte Global", format_group(ProfessionCategory::Support))
        .add_footer_text("Use /profissoes profissao:<nome> para ver nós, receitas e maestrias");

    ctx.reply(Response::from(embed)).await?;
    Ok(())
}
