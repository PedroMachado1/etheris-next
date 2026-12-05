use etheris_core::{EventLogKind, MAX_EVENT_LOG_ENTRIES};

use crate::prelude::*;

const ENTRIES_PER_PAGE: usize = 10;

fn kind_emoji(kind: EventLogKind) -> &'static str {
    match kind {
        EventLogKind::Idle => "⏳",
        EventLogKind::Death => "💀",
        EventLogKind::Lineage => "🧬",
        EventLogKind::Relic => "🏺",
        EventLogKind::Combat => "⚔️",
        EventLogKind::Quest => "📜",
        EventLogKind::System => "⚙️",
    }
}

fn parse_filter(input: &str) -> Option<EventLogKind> {
    match clear_string(input.trim()).as_str() {
        "idle" | "profissao" | "profissoes" => Some(EventLogKind::Idle),
        "morte" | "mortes" | "death" => Some(EventLogKind::Death),
        "linhagem" | "lineage" => Some(EventLogKind::Lineage),
        "reliquia" | "reliquias" | "relic" => Some(EventLogKind::Relic),
        "combate" | "batalha" | "combat" => Some(EventLogKind::Combat),
        "quest" | "quests" | "missao" | "missoes" => Some(EventLogKind::Quest),
        "sistema" | "system" => Some(EventLogKind::System),
        _ => None,
    }
}

#[command("Veja o histórico permanente de eventos da sua conta e progresso offline!")]
#[name("log")]
pub async fn event_log(
    mut ctx: CommandContext,
    #[rename("filtro")]
    #[description("Filtrar por categoria: idle, morte, linhagem, reliquia, combate, quest, sistema")]
    filter_input: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&author.id.to_string())
        .await?;

    let filter = if let Some(ref raw) = filter_input {
        let Some(kind) = parse_filter(raw) else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!(
                        "filtro `{raw}` inválido. Filtros aceitos: `idle`, `morte`, `linhagem`, `reliquia`, `combate`, `quest`, `sistema`."
                    ),
                )
                .add_emoji_prefix(emojis::ERROR),
            )
            .await?;
            return Ok(());
        };
        Some(kind)
    } else {
        None
    };

    let entries = account
        .state
        .event_log
        .entries()
        .iter()
        .rev()
        .filter(|e| filter.map_or(true, |k| e.kind == k))
        .collect::<Vec<_>>();

    if entries.is_empty() {
        let embed = EmbedBuilder::new_common()
            .set_color(Color::LIGHT_GRAY)
            .set_author_to_user(&author)
            .set_title("Diário de Eventos (Event Log)")
            .set_description(
                "Nenhum evento registrado com esse filtro ainda.\nInicie uma atividade com `/idle iniciar` ou explore o mundo!",
            );
        ctx.reply(Response::from(embed)).await?;
        return Ok(());
    }

    let pages = entries
        .chunks(ENTRIES_PER_PAGE)
        .map(|chunk| {
            let lines = chunk
                .iter()
                .map(|entry| {
                    let msg = if entry.message.chars().count() > 220 {
                        format!(
                            "{}...",
                            entry.message.chars().take(217).collect::<String>()
                        )
                    } else {
                        entry.message.clone()
                    };
                    format!(
                        "{} <t:{}:R> — {msg}",
                        kind_emoji(entry.kind),
                        entry.timestamp.timestamp()
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");

            EmbedBuilder::new_common()
                .set_color(Color::BLUE)
                .set_author_to_user(&author)
                .set_title(format!(
                    "Diário de Eventos ({}/{MAX_EVENT_LOG_ENTRIES})",
                    account.state.event_log.entries().len()
                ))
                .set_description(lines)
        })
        .collect::<Vec<_>>();

    EmbedPagination::new(ctx, pages).send().await?;
    Ok(())
}
