use etheris_core::{get_dungeon, CombatStyle, EquipmentSlot};
use etheris_database::equipment_service::effective_character_loadout;
use etheris_rpg::{list::get_boxed_skill_from_kind, Fighter, FighterData};

use crate::prelude::*;

#[command("Veja o perfil de um personagem em Etheris")]
#[name("perfil")]
#[character_required(true)]
pub async fn profile(
    mut ctx: CommandContext,
    #[rename("usuário")]
    #[description("O usuário que você quer ver o perfil")]
    user: Option<User>,
) -> anyhow::Result<()> {
    let user = user.unwrap_or(ctx.author().await?);
    let character = parse_user_character!(ctx, user);

    let fighter = Fighter::new(
        0,
        Default::default(),
        Default::default(),
        FighterData::new_from_character(0, &character, user.clone(), Default::default()),
    );

    let image = character.create_image_bufer();
    let attachment =
        image.map(|image| DiscordAttachment::from_bytes("image.png".to_owned(), image, 1));

    let idle_status_line = match &character.active_idle {
        Some(session) => {
            let action_name = etheris_core::get_action(&session.action_id)
                .map(|a| a.display_name)
                .unwrap_or(&session.action_id);
            format!(
                "**Idle Ativo**: {} {} — `{}`",
                session.profession.emoji(),
                session.profession.display_name(),
                action_name
            )
        }
        None => String::from("**Idle Ativo**: Nenhum"),
    };

    let loadout = effective_character_loadout(&character);
    let gear_totals = loadout.total_stats();
    let combat_style = loadout.active_combat_style();
    let weapon_line = if let Some(main_hand) = loadout.slot(EquipmentSlot::MainHand) {
        format!("**Arma / Mão Principal**: {}", main_hand.display_label())
    } else {
        String::from("**Nenhuma arma equipada**")
    };
    let equipment_line = format!(
        "**Equipamentos**: `{}/8` slots · DEF `+{}` · Redução `{}%` · {} **{}**",
        loadout.equipped_count(),
        gear_totals.defense,
        gear_totals.damage_reduction_pct,
        combat_style.emoji(),
        combat_style.display_name()
    );
    let styles_line = format!(
        "**Estilos**: ⚔️ `Nv {}` · 🏹 `Nv {}` · 🔮 `Nv {}`",
        character.combat_styles.level(CombatStyle::Melee),
        character.combat_styles.level(CombatStyle::Ranged),
        character.combat_styles.level(CombatStyle::Ether),
    );
    let blessings_line = if character.active_blessings.is_empty() {
        String::from("**Bênçãos**: Nenhuma")
    } else {
        let labels = character
            .active_blessings
            .active
            .iter()
            .map(|b| format!("{} {}", b.emoji(), b.display_name()))
            .collect::<Vec<_>>()
            .join(", ");
        format!("**Bênçãos**: {labels}")
    };
    let combat_bg_line = if let Some(af) = &character.active_autofarm {
        format!("\n**Auto-Farm Ativo**: 🤖 `{}`", af.target.display_name)
    } else if let Some(d_run) = &character.active_dungeon {
        let d_name = get_dungeon(&d_run.dungeon_id)
            .map(|d| d.display_name)
            .unwrap_or(&d_run.dungeon_id);
        format!(
            "\n**Dungeon Ativa**: 🏰 `{d_name}` (`{}/{}`)",
            d_run.current_wave + 1,
            d_run.total_waves
        )
    } else {
        String::new()
    };
    let quests_line = format!(
        "\n**Quests Ativas**: 📜 `{}` (`/quests`)",
        character.quests.active_entries().len()
    );

    let embed = EmbedBuilder::new()
        .set_author(EmbedAuthor {
            name: format!("Personagem de {}", user.display_name()),
            icon_url: Some(user.avatar_url()),
        })
        .set_color(Color::BLURPLE)
        .set_description(format!(
            "**Geração**: `#{}`\n{}\n{}\n{}\n{}\n{}\n**Habilidades**: {}\n**Nível de Poder**: `{} PL`\n{}{}{}",
            character.generation,
            character
                .personalities
                .iter()
                .map(|p| format!("**{p}**"))
                .collect::<Vec<_>>()
                .join(", "),
            weapon_line,
            equipment_line,
            styles_line,
            blessings_line,
            character
                .skills
                .iter()
                .map(|s| format!("`{}`", get_boxed_skill_from_kind(s.clone()).data(&fighter).name))
                .collect::<Vec<_>>()
                .join(", "),
            fighter.pl,
            idle_status_line,
            combat_bg_line,
            quests_line
        ))
        .add_field_with_emoji(
            Emoji::from_unicode("📄"),
            EmbedField {
                name: "Nome".into(),
                value: format!("```\n{}\n```", character.name),
                inline: false,
            },
        )
        .add_field_with_emoji(
            Emoji::from_unicode("🎈"),
            EmbedField {
                name: "Idade".into(),
                value: format!("{} anos", character.age()),
                inline: true,
            },
        )
        .add_field_with_emoji(
            emojis::ORB,
            EmbedField {
                name: "Orbs".into(),
                value: format!("{} ◎", character.orbs.to_readable_string()),
                inline: true,
            },
        )
        .add_field_with_emoji(
            character.region.kind().emoji_str(),
            EmbedField {
                name: "Região".into(),
                value: character.region.to_string(),
                inline: true,
            },
        )
        .add_field_with_emoji(
            Emoji::from_unicode("⚾"),
            EmbedField {
                name: "Pontos de Ação".into(),
                value: format!(
                    "{}{}",
                    if character.action_points <= character.max_action_points {
                        format!("**{}**/{}", character.action_points, character.max_action_points)
                    } else {
                        bold(&character.action_points.to_string())
                    },
                    if character.action_points < character.max_action_points {
                        format!("\nRecarrega em: `{}`",
                        crate::util::format_duration(
                            (character.last_refill.0
                                + chrono::Duration::try_minutes(character.refill_minutes as i64).unwrap())
                                - chrono::Utc::now()
                        ))
                    } else {
                        String::new()
                    }
                ),
                inline: true,
            },
        )
        .add_field_with_emoji(
            Emoji::from_unicode("🌀"),
            EmbedField {
                name: "Experiência".into(),
                value: format!(
                    "Vida: `{} XP`\nForça: `{} XP`\nInteligência: `{} XP`\nConhecimento: **{} pontos**",
                    character.health_xp, character.strength_xp, character.intelligence_xp, character.knowledge_points
                ),
                inline: true,
            },
        )
        .add_field_with_emoji(Emoji::from_unicode("💪"), EmbedField {
            name: "Atributos".into(),
            value: format!("{} **Resistência**: **{}**/{}\n{} **Vitalidade**: {}/{}\n{} **Ether**: {}/{}", emojis::RESISTANCE, character.stats.resistance.value, character.stats.resistance.max, emojis::VITALITY, character.stats.vitality.value, character.stats.vitality.max, emojis::ETHER, character.stats.ether.value, character.stats.ether.max),
            inline: true,
        })
        .set_image(if let Some(attachment) = &attachment {
            format!("attachment://{}", attachment.filename)
        } else {
            user.avatar_url()
        })
        .add_footer_text(
            "Use /habilidades para ver mais informações sobre habilidades do personagem",
        )
        .set_current_timestamp();

    ctx.reply(
        Response::from(embed).set_attachments(if let Some(attachment) = attachment {
            vec![attachment]
        } else {
            vec![]
        }),
    )
    .await?;

    Ok(())
}
