use chrono::Utc;
use etheris_core::{
    start_autofarm_session, DEFAULT_SAFETY_THRESHOLD_PCT, MAX_SAFETY_THRESHOLD_PCT,
    MIN_SAFETY_THRESHOLD_PCT, RISKY_DROP_BONUS_PCT, RISKY_ORBS_BONUS_MULTIPLIER,
};
use etheris_data::items;
use etheris_database::combat_v2_service::scaled_health_for_snapshot;
use etheris_util::math;

use super::{build_player_combat_snapshot, build_target_snapshot};
use crate::prelude::*;

fn resolve_food_for_autofarm(
    character: &CharacterModel,
    food_query: &str,
    effective_max_health: i32,
) -> Result<(String, String, i32, usize), String> {
    let resolved_item = character
        .get_inventory_item_by_name(food_query)
        .and_then(|inv| items::get_item(&inv.identifier))
        .or_else(|| items::get_item(food_query.trim()))
        .or_else(|| items::get_item_by_name(food_query.trim()))
        .ok_or_else(|| format!("comida `{food_query}` não encontrada no seu inventário ou catálogo!"))?;

    let Some(props) = resolved_item.consumption_properties else {
        return Err(format!(
            "**{}** não é um item consumível para Auto-Eat!",
            resolved_item.display_name
        ));
    };

    if props.health_regenation <= 0 {
        return Err(format!(
            "**{}** não restaura Resistência/Vida! Escolha uma comida ou poção de cura.",
            resolved_item.display_name
        ));
    }

    let stock: usize = character
        .inventory
        .iter()
        .filter(|i| i.identifier == resolved_item.identifier)
        .map(|i| i.quantity)
        .sum();
    if stock == 0 {
        return Err(format!(
            "você não possui nenhuma unidade de **{}** no inventário!",
            resolved_item.display_name
        ));
    }

    let heal = math::calculate_health_regeneration(props, 1, effective_max_health).max(1);
    Ok((
        resolved_item.identifier.to_string(),
        format!("{} {}", resolved_item.emoji, resolved_item.display_name),
        heal,
        stock,
    ))
}

#[command("Inicie Auto-Farm determinístico offline contra um inimigo ou Dungeon desbloqueada!")]
#[name("autofarm iniciar")]
#[character_required(true)]
pub async fn autofarm_start(
    mut ctx: CommandContext,
    #[rename("alvo")]
    #[description("Nome ou ID do inimigo ou Dungeon desbloqueada no Bestiário")]
    target_input: String,
    #[rename("comida")]
    #[description("Opcional: comida/poção do inventário para Auto-Eat automático")]
    food_input: Option<String>,
    #[rename("limiar")]
    #[description("% mínima de Resistência para fuga segura (15 a 80, padrão: 30)")]
    safety_input: Option<i64>,
    #[rename("arriscado")]
    #[description("Se true, desativa fuga de segurança em troca de +25% Orbs / +20% drops (RISCO DE PERMADEATH!)")]
    risky_input: Option<bool>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let initial_char = parse_user_character!(ctx, author);

    if initial_char.active_idle.is_some() {
        ctx.reply(
            Response::new_user_reply(
                &author,
                "você já possui uma atividade `/idle` rodando em segundo plano! Encerre com **/idle parar** antes de iniciar o Auto-Farm.",
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    }

    if initial_char.active_autofarm.is_some() {
        ctx.reply(
            Response::new_user_reply(
                &author,
                "você já possui uma sessão de Auto-Farm ativa! Use **/autofarm parar** ou **/autofarm status**.",
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    }

    let Some(target) = build_target_snapshot(&target_input) else {
        ctx.reply(
            Response::new_user_reply(
                &author,
                format!("alvo ou Dungeon `{target_input}` não encontrado."),
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    };

    let safety_threshold_pct = safety_input
        .unwrap_or(DEFAULT_SAFETY_THRESHOLD_PCT as i64)
        .clamp(0, 255) as u8;
    if !(MIN_SAFETY_THRESHOLD_PCT..=MAX_SAFETY_THRESHOLD_PCT).contains(&safety_threshold_pct) {
        ctx.reply(
            Response::new_user_reply(
                &author,
                format!(
                    "limiar `{safety_threshold_pct}%` inválido! Informe entre `{MIN_SAFETY_THRESHOLD_PCT}%` e `{MAX_SAFETY_THRESHOLD_PCT}%`."
                ),
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    }

    let risky_mode = risky_input.unwrap_or(false);
    if risky_mode {
        let bonus_orbs_pct = ((RISKY_ORBS_BONUS_MULTIPLIER - 1.0) * 100.0).round() as i32;
        let confirmed = ctx
            .helper()
            .create_confirmation(
                author.id,
                false,
                Response::new_user_reply(
                    &author,
                    format!(
                        "⚠️ **ATENÇÃO — MODO ARRISCADO (PERMADEATH)** ⚠️\nAo ativar o **Modo Arriscado**, seu personagem **NÃO fugirá** quando a comida acabar ou a Resistência zerar!\nSe sua Vitalidade zerar durante a simulação, **{} morrerá permanentemente**!\n\nBônus do modo arriscado: **+{bonus_orbs_pct}% Orbs** e **+{RISKY_DROP_BONUS_PCT}% chance de drops**.\nTem certeza absoluta que deseja iniciar assim?",
                        initial_char.name
                    ),
                )
                .add_emoji_prefix("☠️"),
            )
            .await?;

        if !confirmed {
            return Ok(());
        }
    }

    let mut character = parse_user_character!(ctx, author);
    if character.active_idle.is_some() || character.active_autofarm.is_some() {
        ctx.send(
            Response::new_user_reply(
                &author,
                "seu estado mudou e já existe outra atividade ativa!",
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    }

    let account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    let player = build_player_combat_snapshot(&character);
    let (food_id, food_label, food_heal, food_stock) = if let Some(ref food_query) = food_input {
        match resolve_food_for_autofarm(
            &character,
            food_query,
            player.max_resistance + player.max_vitality,
        ) {
            Ok((id, label, heal, stock)) => (Some(id), Some(label), heal, stock),
            Err(msg) => {
                ctx.send(Response::new_user_reply(&author, msg).add_emoji_prefix(emojis::ERROR))
                    .await?;
                return Ok(());
            }
        }
    } else {
        (None, None, 0, 0)
    };

    let (cur_res, cur_vit) = scaled_health_for_snapshot(&character, &player);
    match start_autofarm_session(
        &account.state,
        player,
        target.clone(),
        cur_res,
        cur_vit,
        food_id,
        food_heal,
        food_stock,
        safety_threshold_pct,
        risky_mode,
        Utc::now(),
    ) {
        Ok((session, metrics)) => {
            character.active_autofarm = Some(session);
            ctx.db().characters().save(character).await?;

            let anomaly_line = match target.anomaly {
                Some(anom) => format!(
                    "\n⚠️ **Anomalia:** {anom} ({})",
                    if metrics.anomaly_mitigated {
                        "✅ protegida"
                    } else {
                        "❌ sem proteção! +30% dano recebido"
                    }
                ),
                None => String::new(),
            };
            let food_line = match food_label {
                Some(label) => format!(
                    "\n🍖 **Auto-Eat:** {label} (`+{food_heal}` cura · estoque: `{food_stock}x`)"
                ),
                None => "\n🍖 **Auto-Eat:** Sem comida alocada".to_string(),
            };
            let safety_line = if risky_mode {
                "\n☠️ **Proteção:** DESATIVADA (Modo Arriscado — Permadeath possível!)"
                    .to_string()
            } else {
                format!(
                    "\n🛡️ **Trava Permadeath:** Fuga automática em `{safety_threshold_pct}%` de Resistência ou se acabar comida"
                )
            };

            let embed = EmbedBuilder::new_common()
                .set_color(if risky_mode {
                    Color::ORANGE
                } else {
                    Color::LIGHT_GREEN
                })
                .set_author_to_user(&author)
                .set_title(format!("🤖 Auto-Farm Iniciado — {}!", target.display_name))
                .set_description(format!(
                    "⚔️ **Seu DPT estimado:** `{}` · **Hit máx. inimigo:** `{}`\n⏱️ **Ritmo:** `~{}s`/abate (`{}` turnos) · **Triângulo:** `{}`{anomaly_line}{food_line}{safety_line}",
                    metrics.player_dpt,
                    metrics.enemy_max_hit,
                    metrics.seconds_per_kill,
                    metrics.turns_per_kill,
                    metrics.triangle.display_label()
                ))
                .add_footer_text("Use /autofarm status, /autofarm resgatar ou /autofarm parar");

            ctx.send(Response::from(embed)).await?;
        }
        Err(err) => {
            ctx.send(
                Response::new_user_reply(&author, format!("{err}"))
                    .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
        }
    }

    Ok(())
}
