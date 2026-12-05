use std::time::Duration;

use etheris_discord::twilight_model::channel::message::component::ButtonStyle;
use etheris_framework::watcher::WatcherOptions;

use crate::prelude::*;

#[command("Viaje para outra região em Etheris!")]
#[name("viajar")]
#[character_required(true)]
pub async fn travel(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    let character = parse_user_character!(ctx, author);
    let visited_regions = character.visited_regions.clone();

    let character_image = character.create_image_bufer().unwrap_or_default();
    let attachment = DiscordAttachment::from_bytes("image.png".to_owned(), character_image, 1);

    let neighbors = character.region.neighbors();

    let mut regions = vec![];
    let mut embed = EmbedBuilder::new_common()
        .set_color(Color::ORANGE)
        .set_author(EmbedAuthor {
            name: format!("Viagem de {}", character.name),
            icon_url: Some(author.avatar_url()),
        })
        .set_thumbnail(format!("attachment://{}", attachment.filename))
        .set_description(format!("## Você tem {} ◎ {}", character.orbs, emojis::ORB))
        .add_footer_text("Viajar custa 5 pontos de ação");

    macro_rules! add_region {
        ($dir:ident, $dir_name:expr) => {
            if let Some(region) = neighbors.$dir {
                embed = embed.add_field(EmbedField {
                    name: format!("{} {}", region.kind().emoji_str(), region),
                    value: format!(
                        "**{}**\n**{} {} ◎**\n{}",
                        region.kind(),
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

    let buttons = regions
        .iter()
        .map(|region| {
            let price = if visited_regions.contains(&region) {
                region.data().after_travel_price
            } else {
                region.data().first_travel_price
            };

            ButtonBuilder::new()
                .set_custom_id(region.to_string())
                .set_label(region.to_string())
                .set_disabled(price > character.orbs)
        })
        .collect::<Vec<_>>();
    let row = ActionRowBuilder::new().add_buttons(buttons.clone());

    let message = ctx
        .send(
            Response::new_user_reply(&author, "escolha para onde você quer viajar:")
                .add_embed(embed)
                .set_components(vec![row]),
        )
        .await?;

    let Ok(Some(collected)) = ctx
        .watcher
        .await_single_component(
            message.id,
            move |interaction| interaction.author_id() == Some(author.id),
            WatcherOptions {
                timeout: Duration::from_secs(60),
            },
        )
        .await
    else {
        return Ok(());
    };

    let data = collected.parse_message_component_data()?;

    let mut character = parse_user_character!(ctx, author);
    let mut ctx = CommandContext::from_with_interaction(&ctx, Box::new(collected));

    let buttons = buttons
        .into_iter()
        .map(|b| {
            let custom_id = b.data.custom_id.clone().unwrap_or_default();
            b.set_disabled(true)
                .set_style(if custom_id == data.custom_id {
                    ButtonStyle::Success
                } else {
                    ButtonStyle::Secondary
                })
        })
        .collect::<Vec<_>>();

    ctx.update_message(
        Response::default().set_components(vec![ActionRowBuilder::new().add_buttons(buttons)]),
    )
    .await
    .ok();

    let Some(region) = regions.iter().find(|r| r.to_string() == data.custom_id) else {
        return Ok(());
    };

    if character.action_points < 5 {
        ctx.send(
            Response::new_user_reply(
                &author,
                format!(
                    "você precisa de **5 pontos de ação** para viajar até **{}**!",
                    region
                ),
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    }

    let price = if visited_regions.contains(&region) {
        region.data().after_travel_price
    } else {
        region.data().first_travel_price
    };

    if character.orbs < price {
        ctx.send(
            Response::new_user_reply(
                &author,
                format!(
                    "você precisa de **{} {} orbs ** para viajar até **{}**!",
                    emojis::ORB,
                    price,
                    region
                ),
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    }

    character.action_points -= 5;
    character.remove_orbs(price);

    let mut travel_idle_note = String::new();
    if character.active_idle.is_some() {
        let mut account = ctx
            .db()
            .accounts()
            .get_or_create_by_user(&author.id.to_string())
            .await?;
        let new_core_region = etheris_database::idle_service::world_region_to_core(*region);
        let report = etheris_database::idle_service::settle_character_idle(
            &mut character,
            &mut account.state,
            chrono::Utc::now(),
            etheris_core::IdleSettleMode::RegionChanged {
                new_region: new_core_region,
            },
        )?;
        ctx.db().accounts().save(account).await?;

        match &report.stop_reason {
            Some(etheris_core::IdleStopReason::BiomeIncompatible { .. }) => {
                travel_idle_note = format!(
                    "\n⏳ **Idle encerrado por bioma incompatível** (`{}`): **{} ciclo(s)** resgatados (+{} XP · registrado em `/log`).",
                    report.action_name,
                    report.cycles_completed,
                    report.xp_gained
                );
            }
            Some(etheris_core::IdleStopReason::OutOfResources { missing_item_id }) => {
                let item_name = items::get_item(missing_item_id)
                    .map(|i| i.display_name)
                    .unwrap_or(missing_item_id);
                travel_idle_note = format!(
                    "\n⏳ **Idle pausado por falta de {item_name}** (`{}`): **{} ciclo(s)** resgatados (+{} XP).",
                    report.action_name,
                    report.cycles_completed,
                    report.xp_gained
                );
            }
            Some(_) | None => {
                let city_note = if new_core_region.is_city()
                    && report.profession.category() == etheris_core::ProfessionCategory::Production
                {
                    " (bônus de cidade ativo a partir de agora!)"
                } else {
                    ""
                };
                if report.cycles_completed > 0 {
                    travel_idle_note = format!(
                        "\n⏳ **Idle ({})** auto-resgatado antes da viagem (**{} ciclo(s)**, +{} XP) e continua ativo em **{}**{city_note}.",
                        report.action_name,
                        report.cycles_completed,
                        report.xp_gained,
                        region
                    );
                } else {
                    travel_idle_note = format!(
                        "\n⏳ **Idle ({})** continua ativo em **{}**{city_note}.",
                        report.action_name,
                        region
                    );
                }
            }
        }
    }

    character.visited_regions.insert(*region);
    character.travel_to(*region);

    let mut travel_quest_note = String::new();
    if !character.quests.active_entries().is_empty() {
        let mut account = ctx
            .db()
            .accounts()
            .get_or_create_by_user(&author.id.to_string())
            .await?;
        let updates = etheris_database::quest_service::on_character_region_visited(
            &mut character,
            &mut account.state,
            *region,
            chrono::Utc::now(),
        );
        if !updates.is_empty() {
            ctx.db().accounts().save(account).await?;
            for upd in updates {
                if let Some(ref rep) = upd.completed {
                    travel_quest_note.push_str(&format!(
                        "\n📜 **Quest concluída:** {} **{}**! (+{} ◎ · +{} XP)",
                        rep.quest_emoji, rep.quest_title, rep.orbs_awarded, rep.xp_awarded
                    ));
                } else {
                    travel_quest_note.push_str(&format!(
                        "\n📜 **Quest atualizada:** {} **{}** (etapa `{}`)",
                        upd.quest_emoji,
                        upd.quest_title,
                        upd.new_stage_index + 1
                    ));
                }
            }
        }
    }

    ctx.db().characters().save(character).await?;

    ctx.send(
        Response::new_user_reply(
            &author,
            format!(
                "você viajou até **{}**!{travel_idle_note}{travel_quest_note}",
                region
            ),
        )
        .add_emoji_prefix(format!("{} {}", region.kind().emoji_str(), emojis::SUCCESS)),
    )
    .await?;

    Ok(())
}
