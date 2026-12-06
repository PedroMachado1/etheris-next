use etheris_core::RegionId;
use etheris_data::world::regions::WorldRegion;
use etheris_database::{
    idle_service::{core_region_to_world, world_region_to_core},
    session_service::{travel_to_region, SessionError},
};
use etheris_discord::twilight_model::{
    channel::{message::component::ButtonStyle, Message},
    user::User,
};
use etheris_framework::{util::make_multiple_rows, watcher::WatcherOptions};

use crate::{
    prelude::*,
    util::{
        acquire_component_action_lock, has_enabled_button, truncate_chars, try_acquire_session,
        SESSION_INACTIVITY_TIMEOUT,
    },
};

const END_TRAVEL_ID: &str = "__end_travel";
const TRAVEL_AP_COST: u32 = 5;

pub fn find_world_region_flexible(query: &str) -> Option<WorldRegion> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(core_reg) = RegionId::from_str_flexible(trimmed) {
        return Some(core_region_to_world(core_reg));
    }
    let norm = clear_string(trimmed).replace(['-', '_'], " ");
    WorldRegion::LIST.iter().copied().find(|r| {
        clear_string(&r.to_string()) == norm
            || clear_string(&format!("{r:?}")) == norm
            || clear_string(&r.to_string()).contains(&norm)
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TravelEndReason {
    UserEnded,
    OutOfActionPoints,
    NotEnoughOrbs,
    CharacterDied,
    InactivityTimeout,
}

impl TravelEndReason {
    fn label(self) -> &'static str {
        match self {
            Self::UserEnded => "Encerrada pelo jogador",
            Self::OutOfActionPoints => "Pontos de Ação insuficientes para continuar",
            Self::NotEnoughOrbs => "Orbs insuficientes para os próximos destinos",
            Self::CharacterDied => "Personagem morreu",
            Self::InactivityTimeout => "Tempo esgotado por inatividade",
        }
    }

    fn color(self) -> Color {
        match self {
            Self::UserEnded => Color::ORANGE,
            Self::OutOfActionPoints | Self::NotEnoughOrbs => Color::YELLOW,
            Self::CharacterDied => Color::RED,
            Self::InactivityTimeout => Color::LIGHT_RED,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TravelSessionSummary {
    pub origin: WorldRegion,
    pub destinations: Vec<WorldRegion>,
    pub orbs_spent: i64,
    pub ap_spent: u32,
}

impl TravelSessionSummary {
    pub fn new(origin: WorldRegion) -> Self {
        Self {
            origin,
            destinations: Vec::new(),
            orbs_spent: 0,
            ap_spent: 0,
        }
    }

    pub fn record_leg(&mut self, destination: WorldRegion, price: i64) {
        self.destinations.push(destination);
        self.orbs_spent += price;
        self.ap_spent += TRAVEL_AP_COST;
    }

    pub fn format_route(&self) -> String {
        if self.destinations.is_empty() {
            return format!("{}", self.origin);
        }
        let mut parts = vec![format!("{}", self.origin)];
        for dest in &self.destinations {
            parts.push(format!("{dest}"));
        }
        parts.join(" → ")
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_summary_embed(
        &self,
        user: &User,
        character_name: &str,
        current_region: WorldRegion,
        reason: TravelEndReason,
        remaining_ap: u32,
        max_ap: u32,
        remaining_orbs: i64,
        final_note: Option<&str>,
    ) -> EmbedBuilder {
        let mut lines = Vec::new();
        if let Some(note) = final_note.filter(|s| !s.trim().is_empty()) {
            lines.push(note.trim().to_string());
            lines.push(String::new());
        }
        lines.push(format!("**Motivo:** {}", reason.label()));
        lines.push(format!(
            "**Localização atual:** {} **{}**",
            current_region.kind().emoji_str(),
            current_region
        ));
        lines.push(format!(
            "**Trechos percorridos:** `{}`",
            self.destinations.len()
        ));
        lines.push(format!(
            "**Rota:** {}",
            truncate_chars(&self.format_route(), 800)
        ));
        lines.push(format!(
            "**Gastos:** `-{}` AP (`{}/{}` restante) · `-{}` ◎ (`{}` ◎ restante)",
            self.ap_spent, remaining_ap, max_ap, self.orbs_spent, remaining_orbs
        ));

        EmbedBuilder::new_common()
            .set_color(reason.color())
            .set_author(EmbedAuthor {
                name: format!("🗺️ Resumo da Viagem — {character_name}"),
                icon_url: Some(user.avatar_url()),
            })
            .set_description(truncate_chars(&lines.join("\n"), 3800))
            .add_footer_text("Use /viajar para iniciar uma nova viagem (Grid & Web sincronizados)")
    }
}

fn build_world_map_embed(author: &User, character: &CharacterModel) -> EmbedBuilder {
    let mut regions: Vec<WorldRegion> = WorldRegion::LIST.to_vec();
    regions.sort_by_key(|r| world_region_to_core(*r).recommended_pl());

    let lines = regions
        .iter()
        .map(|r| {
            let core_r = world_region_to_core(*r);
            let visited = character.visited_regions.contains(r);
            let price = if visited {
                r.data().after_travel_price
            } else {
                r.data().first_travel_price
            };
            let marker = if *r == character.region {
                "📍"
            } else if visited {
                "✅"
            } else {
                "🗺️"
            };
            format!(
                "{marker} {} **{}** ({}) · `{} PL` · `{} ◎`",
                r.kind().emoji_str(),
                r,
                r.kind(),
                core_r.recommended_pl(),
                price
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    EmbedBuilder::new_common()
        .set_color(Color::ORANGE)
        .set_author_to_user(author)
        .set_title("🗺️ Mapa Mundial de Etheris (18 Regiões)")
        .set_description(format!(
            "📍 **Atual:** {} **{}** · 💰 **Orbs:** `{} ◎` · ⚾ **AP:** `{}/{}`\n\n{lines}",
            character.region.kind().emoji_str(),
            character.region,
            character.orbs.to_readable_string(),
            character.action_points,
            character.max_action_points
        ))
        .add_footer_text("Use /viajar destino:<região> (5 AP) ou /viajar para navegar por rotas")
}

fn build_travel_panel(
    author: &User,
    character: &CharacterModel,
    last_note: Option<&str>,
    summary: &TravelSessionSummary,
) -> (Response, Vec<WorldRegion>, bool) {
    let neighbors = character.region.neighbors();
    let visited_regions = &character.visited_regions;
    let core_curr = world_region_to_core(character.region);

    let mut desc_lines = Vec::new();
    if let Some(note) = last_note.filter(|s| !s.trim().is_empty()) {
        desc_lines.push(note.trim().to_string());
        desc_lines.push(String::new());
    }
    desc_lines.push(format!(
        "📍 **Região atual:** {} **{}** ({} · `{} PL` rec.)",
        character.region.kind().emoji_str(),
        character.region,
        character.region.kind(),
        core_curr.recommended_pl()
    ));
    desc_lines.push(format!("## Você tem {} ◎ {}", character.orbs, emojis::ORB));
    if !summary.destinations.is_empty() {
        desc_lines.push(format!(
            "🗺️ **Rota:** {} (`-{}` AP · `-{}` ◎)",
            truncate_chars(&summary.format_route(), 400),
            summary.ap_spent,
            summary.orbs_spent
        ));
    }

    let mut regions = Vec::new();
    let mut embed = EmbedBuilder::new_common()
        .set_color(Color::ORANGE)
        .set_author(EmbedAuthor {
            name: format!("Viagem de {} (18 Regiões)", character.name),
            icon_url: Some(author.avatar_url()),
        })
        .set_description(truncate_chars(&desc_lines.join("\n"), 3800))
        .add_footer_text(format!(
            "Viajar custa 5 AP · AP: {}/{} · Grid sincronizado com Web",
            character.action_points, character.max_action_points
        ));

    macro_rules! add_region {
        ($dir:ident, $dir_name:expr) => {
            if let Some(region) = neighbors.$dir {
                let core_n = world_region_to_core(region);
                embed = embed.add_field(EmbedField {
                    name: format!("{} {}", region.kind().emoji_str(), region),
                    value: format!(
                        "**{}** (`{} PL`)\n**{} {} ◎**\n{}",
                        region.kind(),
                        core_n.recommended_pl(),
                        emojis::ORB,
                        if visited_regions.contains(&region) {
                            region.data().after_travel_price
                        } else {
                            region.data().first_travel_price
                        },
                        $dir_name
                    ),
                    inline: true,
                });

                regions.push(region);
            }
        };
    }

    add_region!(up, "Ao Norte");
    add_region!(left, "Ao Oeste");
    add_region!(right, "Ao Leste");
    add_region!(down, "Ao Sul");

    let region_buttons = regions
        .iter()
        .map(|region| {
            let price = if visited_regions.contains(region) {
                region.data().after_travel_price
            } else {
                region.data().first_travel_price
            };

            ButtonBuilder::new()
                .set_custom_id(region.to_string())
                .set_label(region.to_string())
                .set_disabled(price > character.orbs || character.action_points < TRAVEL_AP_COST)
        })
        .collect::<Vec<_>>();

    let has_reachable = has_enabled_button(&region_buttons);

    let mut all_buttons = region_buttons;
    if has_reachable {
        all_buttons.push(
            ButtonBuilder::new()
                .set_custom_id(END_TRAVEL_ID)
                .set_label("Encerrar Viagem")
                .set_emoji(Emoji::from_unicode("🚪"))
                .set_style(ButtonStyle::Danger),
        );
    }

    let response = Response::new_user_reply(author, "escolha para onde você quer viajar:")
        .add_emoji_prefix("🗺️")
        .add_embed(embed)
        .set_components(make_multiple_rows(all_buttons));

    (response, regions, has_reachable)
}

#[allow(clippy::too_many_arguments)]
fn build_travel_summary_response(
    user: &User,
    character_name: &str,
    current_region: WorldRegion,
    reason: TravelEndReason,
    remaining_ap: u32,
    max_ap: u32,
    remaining_orbs: i64,
    summary: &TravelSessionSummary,
    final_note: Option<&str>,
) -> Response {
    let embed = summary.build_summary_embed(
        user,
        character_name,
        current_region,
        reason,
        remaining_ap,
        max_ap,
        remaining_orbs,
        final_note,
    );
    Response::new_user_reply(user, "sessão de viagem encerrada!")
        .add_emoji_prefix("🗺️")
        .add_embed(embed)
        .remove_all_components()
}

fn format_travel_notes(
    region: WorldRegion,
    price: i64,
    idle_note: Option<&str>,
    quest_updates: &[etheris_core::QuestProgressUpdate],
) -> String {
    let mut note = format!(
        "{} {} Você viajou até **{}** (`-5 AP`, `-{price} ◎`) e o grid exploratório foi atualizado!",
        region.kind().emoji_str(),
        emojis::SUCCESS,
        region
    );
    if let Some(idle) = idle_note {
        note.push_str(&format!("\n⏳ **Idle:** {idle}"));
    }
    for upd in quest_updates {
        if let Some(ref rep) = upd.completed {
            note.push_str(&format!(
                "\n📜 **Quest concluída:** {} **{}**! (+{} ◎ · +{} XP)",
                rep.quest_emoji, rep.quest_title, rep.orbs_awarded, rep.xp_awarded
            ));
        } else {
            note.push_str(&format!(
                "\n📜 **Quest atualizada:** {} **{}** (etapa `{}`)",
                upd.quest_emoji,
                upd.quest_title,
                upd.new_stage_index + 1
            ));
        }
    }
    note
}

#[command("Viaje entre as 18 regiões de Etheris!")]
#[name("viajar")]
#[character_required(true)]
pub async fn travel(
    mut ctx: CommandContext,
    #[rename("destino")]
    #[description(
        "Destino direto (ex: metrolis, cidadela, veu, fenda) ou 'mapa' para ver todas as 18"
    )]
    destination: Option<String>,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let character = parse_user_character!(ctx, author);

    if let Some(raw_dest) = destination
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let norm = clear_string(raw_dest);
        if matches!(norm.as_str(), "mapa" | "listar" | "lista" | "todas" | "map") {
            ctx.reply(Response::from(build_world_map_embed(&author, &character)))
                .await?;
            return Ok(());
        }

        let Some(target_region) = find_world_region_flexible(raw_dest) else {
            ctx.reply(
                Response::new_user_reply(
                    &author,
                    format!(
                        "região `{raw_dest}` não encontrada. Use `/viajar destino:mapa` para ver todas as 18 regiões."
                    ),
                )
                .add_emoji_prefix(emojis::ERROR)
                .set_ephemeral(),
            )
            .await?;
            return Ok(());
        };

        match travel_to_region(&ctx.db(), &author.id.to_string(), target_region).await {
            Ok(outcome) => {
                let note = format_travel_notes(
                    outcome.to_region,
                    outcome.price_paid,
                    outcome.idle_note.as_deref(),
                    &outcome.quest_updates,
                );
                let embed = EmbedBuilder::new_common()
                    .set_color(Color::LIGHT_GREEN)
                    .set_author_to_user(&author)
                    .set_title(format!(
                        "{} Chegou em {}!",
                        outcome.to_region.kind().emoji_str(),
                        outcome.to_region
                    ))
                    .set_description(note)
                    .add_footer_text(format!(
                        "AP: {}/{} · Orbs: {} ◎ · Use /explorar para explorar o grid",
                        outcome.character.action_points,
                        outcome.character.max_action_points,
                        outcome.character.orbs.to_readable_string()
                    ));
                ctx.reply(Response::from(embed)).await?;
            }
            Err(err) => {
                ctx.reply(
                    Response::new_user_reply(&author, format!("{err}"))
                        .add_emoji_prefix(emojis::ERROR)
                        .set_ephemeral(),
                )
                .await?;
            }
        }
        return Ok(());
    }

    let Some(session_guard) = try_acquire_session("viajar", author.id) else {
        ctx.reply(
            Response::new_user_reply(
                &author,
                "você já está com o painel de viagem aberto! Encerre a sessão atual antes de abrir outro.",
            )
            .add_emoji_prefix(emojis::ERROR)
            .set_ephemeral(),
        )
        .await?;
        return Ok(());
    };

    let summary = TravelSessionSummary::new(character.region);
    let (panel, regions, has_reachable) = build_travel_panel(&author, &character, None, &summary);

    let panel_msg = ctx.send(panel).await?;

    if !has_reachable {
        return Ok(());
    }

    let origin_region = character.region;
    tokio::spawn(async move {
        let _session = session_guard;
        if let Err(err) =
            run_travel_session(ctx, author, origin_region, regions, panel_msg, summary).await
        {
            tracing::warn!(error = %err, "Failed to handle travel session");
        }
    });

    Ok(())
}

async fn run_travel_session(
    mut ctx: CommandContext,
    author: User,
    mut current_region: WorldRegion,
    mut regions: Vec<WorldRegion>,
    panel_msg: Message,
    mut summary: TravelSessionSummary,
) -> anyhow::Result<()> {
    let author_id = author.id;
    let mut panel_owner_ctx = ctx.clone();
    let mut is_initial_reply = true;

    loop {
        let Ok(Some(collected)) = ctx
            .watcher
            .await_single_component(
                panel_msg.id,
                move |interaction| interaction.author_id() == Some(author_id),
                WatcherOptions {
                    timeout: SESSION_INACTIVITY_TIMEOUT,
                },
            )
            .await
        else {
            let (name, region, rem_ap, max_ap, rem_orbs) = if let Ok(Some(ch)) = ctx
                .db()
                .characters()
                .get_by_user(&author_id.to_string())
                .await
            {
                (
                    ch.name,
                    ch.region,
                    ch.action_points,
                    ch.max_action_points,
                    ch.orbs,
                )
            } else {
                (author.name.clone(), current_region, 0, 10, 0)
            };
            let resp = build_travel_summary_response(
                &author,
                &name,
                region,
                TravelEndReason::InactivityTimeout,
                rem_ap,
                max_ap,
                rem_orbs,
                &summary,
                None,
            );
            panel_owner_ctx
                .update_panel_message(&panel_msg, is_initial_reply, resp)
                .await
                .ok();
            break;
        };

        let data = collected.parse_message_component_data()?;
        let mut int_ctx = CommandContext::from_with_interaction(&ctx, Box::new(collected));

        let Some(click_lock) =
            acquire_component_action_lock(&mut int_ctx, &author, "viajar").await?
        else {
            continue;
        };

        let Some(mut character) = int_ctx
            .db()
            .characters()
            .get_by_user(&author_id.to_string())
            .await?
        else {
            drop(click_lock);
            break;
        };

        if !character.alive || character.check_for_death().is_some() {
            let resp = build_travel_summary_response(
                &author,
                &character.name,
                character.region,
                TravelEndReason::CharacterDied,
                character.action_points,
                character.max_action_points,
                character.orbs,
                &summary,
                Some("💀 Seu personagem morreu e a viagem foi encerrada."),
            );
            int_ctx.update_message(resp).await.ok();
            drop(click_lock);
            break;
        }

        if data.custom_id == END_TRAVEL_ID {
            let resp = build_travel_summary_response(
                &author,
                &character.name,
                character.region,
                TravelEndReason::UserEnded,
                character.action_points,
                character.max_action_points,
                character.orbs,
                &summary,
                None,
            );
            int_ctx.update_message(resp).await.ok();
            drop(click_lock);
            break;
        }

        if character.region != current_region {
            int_ctx
                .reply(
                    Response::new_user_reply(
                        &author,
                        "você já mudou de região (Web/outro comando)! Use **/viajar** novamente.",
                    )
                    .add_emoji_prefix(emojis::ERROR)
                    .set_ephemeral(),
                )
                .await?;
            drop(click_lock);
            break;
        }

        let Some(region) = regions
            .iter()
            .find(|r| r.to_string() == data.custom_id)
            .copied()
        else {
            drop(click_lock);
            continue;
        };

        let user_id_str = author_id.to_string();
        let outcome = match travel_to_region(&int_ctx.db(), &user_id_str, region).await {
            Ok(out) => out,
            Err(SessionError::Conflict(_)) => {
                match travel_to_region(&int_ctx.db(), &user_id_str, region).await {
                    Ok(out) => out,
                    Err(err) => {
                        int_ctx
                            .reply(
                                Response::new_user_reply(&author, format!("{err}"))
                                    .add_emoji_prefix(emojis::ERROR)
                                    .set_ephemeral(),
                            )
                            .await?;
                        drop(click_lock);
                        continue;
                    }
                }
            }
            Err(SessionError::InsufficientActionPoints { .. }) => {
                let resp = build_travel_summary_response(
                    &author,
                    &character.name,
                    character.region,
                    TravelEndReason::OutOfActionPoints,
                    character.action_points,
                    character.max_action_points,
                    character.orbs,
                    &summary,
                    Some(&format!(
                        "⚠️ Você precisa de **5 pontos de ação** para viajar até **{region}**!"
                    )),
                );
                int_ctx.update_message(resp).await.ok();
                drop(click_lock);
                break;
            }
            Err(err) => {
                int_ctx
                    .reply(
                        Response::new_user_reply(&author, format!("{err}"))
                            .add_emoji_prefix(emojis::ERROR)
                            .set_ephemeral(),
                    )
                    .await?;
                drop(click_lock);
                continue;
            }
        };

        character = outcome.character;
        summary.record_leg(region, outcome.price_paid);
        current_region = region;

        let last_note = format_travel_notes(
            region,
            outcome.price_paid,
            outcome.idle_note.as_deref(),
            &outcome.quest_updates,
        );

        let (next_panel, next_regions, has_reachable) =
            build_travel_panel(&author, &character, Some(&last_note), &summary);

        if !has_reachable {
            let end_reason = if character.action_points < TRAVEL_AP_COST {
                TravelEndReason::OutOfActionPoints
            } else {
                TravelEndReason::NotEnoughOrbs
            };
            let resp = build_travel_summary_response(
                &author,
                &character.name,
                character.region,
                end_reason,
                character.action_points,
                character.max_action_points,
                character.orbs,
                &summary,
                Some(&last_note),
            );
            int_ctx.update_message(resp).await?;
            drop(click_lock);
            break;
        }

        int_ctx.update_message(next_panel).await?;
        regions = next_regions;
        ctx = int_ctx.clone();
        panel_owner_ctx = int_ctx;
        is_initial_reply = true;
        drop(click_lock);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy_user() -> User {
        User {
            accent_color: None,
            avatar: None,
            avatar_decoration: None,
            banner: None,
            bot: false,
            discriminator: 0,
            email: None,
            flags: None,
            global_name: Some("Traveler".to_string()),
            id: Id::new(99),
            locale: None,
            mfa_enabled: None,
            name: "traveler".to_string(),
            premium_type: None,
            public_flags: None,
            system: None,
            verified: None,
        }
    }

    #[test]
    fn test_find_world_region_flexible_supports_all_18_regions() {
        assert_eq!(WorldRegion::LIST.len(), 18);
        for &region in WorldRegion::LIST.iter() {
            assert_eq!(
                find_world_region_flexible(&region.to_string()),
                Some(region)
            );
        }
        assert_eq!(
            find_world_region_flexible("cidadela"),
            Some(WorldRegion::AmeliaCitadel)
        );
        assert_eq!(
            find_world_region_flexible("veu da abnegacao"),
            Some(WorldRegion::AbnegationVeil)
        );
        assert_eq!(
            find_world_region_flexible("fenda primordial"),
            Some(WorldRegion::PrimordialRift)
        );
    }

    #[test]
    fn test_travel_session_summary_formats_route_and_costs() {
        let mut summary = TravelSessionSummary::new(WorldRegion::Greenagis);
        assert_eq!(summary.format_route(), "Greenagis");

        summary.record_leg(WorldRegion::Emerelis, 15);
        summary.record_leg(WorldRegion::Midgrass, 30);

        assert_eq!(summary.orbs_spent, 45);
        assert_eq!(summary.ap_spent, 10);
        assert_eq!(summary.format_route(), "Greenagis → Emerelis → Midgrass");

        let embed = summary
            .build_summary_embed(
                &dummy_user(),
                "Kael",
                WorldRegion::Midgrass,
                TravelEndReason::UserEnded,
                5,
                15,
                100,
                Some("Chegou em Midgrass"),
            )
            .build();
        let desc = embed.description.expect("description present");
        assert!(desc.contains("Greenagis → Emerelis → Midgrass"));
        assert!(desc.contains("-10"));
        assert!(desc.contains("-45"));
    }
}
