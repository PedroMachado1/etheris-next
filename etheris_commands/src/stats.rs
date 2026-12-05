use etheris_core::{compute_bestiary_overview, CombatStyle, ALL_DUNGEONS};
use etheris_rpg::data::enemies::ALL_ENEMIES;

use crate::prelude::*;

#[command("Veja as estatísticas de um personagem em Etheris")]
#[name("estatísticas")]
#[character_required(true)]
pub async fn stats(
    mut ctx: CommandContext,
    #[rename("usuário")]
    #[description("O usuário que você quer ver as estatísticas")]
    user: Option<User>,
) -> anyhow::Result<()> {
    let user = user.unwrap_or(ctx.author().await?);
    let character = parse_user_character!(ctx, user);
    let account = ctx
        .db()
        .accounts()
        .get_or_create_by_user(&user.id.to_string())
        .await?;

    let enemy_ids: Vec<&'static str> = ALL_ENEMIES.iter().map(|e| e.identifier).collect();
    let boss_ids: Vec<&'static str> = ALL_ENEMIES
        .iter()
        .filter(|e| e.boss.is_some())
        .map(|e| e.identifier)
        .collect();
    let dungeon_ids: Vec<&'static str> = ALL_DUNGEONS.iter().map(|d| d.id).collect();
    let overview = compute_bestiary_overview(&account.state, &enemy_ids, &boss_ids, &dungeon_ids);

    let combat_v2_summary = format!(
        "⚔️ **Corpo-a-Corpo:** `Nv {}` (`{} XP`)\n🏹 **Distância:** `Nv {}` (`{} XP`)\n🔮 **Éter:** `Nv {}` (`{} XP`)\n🎯 **Slayer:** `Nv {}` · `{} 🪙` · `{}` contratos (seq. `{}`)\n📖 **Bestiário:** `{}/{}` inimigos (`{}%`) · 🔓 Auto-Farm: `{}`\n🌍 **Quests de Mundo:** `{}` · 📜 **Lore:** `{}`",
        character.combat_styles.level(CombatStyle::Melee),
        character.combat_styles.xp(CombatStyle::Melee).to_readable_string(),
        character.combat_styles.level(CombatStyle::Ranged),
        character.combat_styles.xp(CombatStyle::Ranged).to_readable_string(),
        character.combat_styles.level(CombatStyle::Ether),
        character.combat_styles.xp(CombatStyle::Ether).to_readable_string(),
        character.slayer.level(),
        character.slayer.coins.to_readable_string(),
        character.slayer.completed_contracts,
        character.slayer.streak,
        overview.discovered_enemies,
        overview.total_enemies,
        overview.completion_pct,
        overview.autofarm_unlocked_count,
        account.state.world_quests_completed.len(),
        account.state.discovered_lore.len(),
    );

    let image = character.create_image_bufer();
    let attachment =
        image.map(|image| DiscordAttachment::from_bytes("image.png".to_owned(), image, 1));

    let embed = EmbedBuilder::new()
        .set_author(EmbedAuthor {
            name: format!("Personagem de {}", user.display_name()),
            icon_url: Some(user.avatar_url()),
        })
        .set_color(Color::YELLOW)
        .set_thumbnail(if let Some(attachment) = &attachment {
            format!("attachment://{}", attachment.filename)
        } else {
            user.avatar_url()
        })
        .add_inlined_field("PvE", render_stats(character.stats.pve))
        .add_inlined_field("PvP", render_stats(character.stats.pvp))
        .add_not_inlined_field("Combate 2.0 & Slayer", combat_v2_summary)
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

fn render_stats(stats: BattleStats) -> String {
    let win_rate =
        ((stats.wins as f32) / ((stats.losses + stats.wins) as f32) * 100.0).round() as i32;
    format!("**Vitórias**: `{}`\n**Derrotas**: `{}`\n**Porcentagem de vitórias**: {win_rate}%\n**Desistências**: `{}`\n**Riscos de Vida**: `{}`\n\n**Nocautes**: {}\n**Assassinatos**: {}",
        stats.wins, stats.losses, stats.withdrawals, stats.life_risks, stats.knockouts, stats.kills
    )
}
