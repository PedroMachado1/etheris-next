use std::time::Duration;

use etheris_data::personality::Personality;
use etheris_discord::twilight_model::channel::message::component::ButtonStyle;
use etheris_framework::{util::make_multiple_rows, watcher::WatcherOptions};
use tokio_stream::StreamExt;

use crate::prelude::*;

#[command("Registre seu personagem em Etheris!")]
#[name("registrar")]
pub async fn register(
    mut ctx: CommandContext,
    #[rename("nome")]
    #[description("O nome do seu personagem")]
    #[min_max_length(2, 32)]
    name: String,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    if ctx.db().characters().is_user_registered(author.id).await? {
        ctx.reply(
            Response::new_user_reply(
                &author,
                "você já possui um personagem registrado! Use **/perfil** para ver ele.",
            )
            .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    }

    let (message_id, buttons) = send_personalities_prompt(&mut ctx, &author, &name).await?;

    tokio::spawn(async move {
        if let Err(err) = finish_registration(ctx, author, name, buttons, message_id).await {
            tracing::error!(error = %err, "Failed to finish character registration");
        }
    });

    Ok(())
}

const MAX_PERSONALITIES: usize = 3;

async fn send_personalities_prompt(
    ctx: &mut CommandContext,
    author: &User,
    character_name: &str,
) -> anyhow::Result<(Id<MessageMarker>, Vec<ButtonBuilder>)> {
    let buttons = Personality::LIST
        .iter()
        .map(|p| {
            ButtonBuilder::new()
                .set_label(p.to_string())
                .set_custom_id(p.to_string())
        })
        .collect::<Vec<_>>();
    let rows = make_multiple_rows(buttons.clone());

    let message = ctx
        .send(
            Response::new_user_reply(
                author,
                format!(
                    "escolha {MAX_PERSONALITIES} traços de personalidade para o seu personagem **{character_name}**:"
                ),
            )
            .set_components(rows),
        )
        .await?;

    Ok((message.id, buttons))
}

async fn finish_registration(
    mut ctx: CommandContext,
    author: User,
    name: String,
    mut buttons: Vec<ButtonBuilder>,
    message_id: Id<MessageMarker>,
) -> anyhow::Result<()> {
    let mut personalities: [Option<Personality>; MAX_PERSONALITIES] = Default::default();
    let mut index = 0;

    let author_id = author.id;
    let stream = ctx.watcher.create_component_stream(
        message_id,
        move |int| int.author_id() == Some(author_id),
        WatcherOptions {
            timeout: Duration::from_secs(256),
        },
    );

    tokio::pin!(stream);

    while let Some(Ok(input)) = stream.next().await {
        let data = input.parse_message_component_data()?;

        let personality = *Personality::LIST
            .iter()
            .find(|p| p.to_string() == data.custom_id)
            .context("Finding a personality in the list should never fail")?;
        personalities[index] = Some(personality);
        index += 1;

        let exclusive_personalities = personalities
            .iter()
            .filter_map(|p| p.map(|p| p.exclusive_personality()))
            .flatten()
            .copied()
            .collect::<Vec<_>>();

        buttons = buttons
            .iter()
            .map(|b| {
                let data = b.data.clone();
                let button_selected = personalities
                    .iter()
                    .any(|p| p.is_some_and(|p| Some(p.to_string()) == data.custom_id));
                let exclusive_ed = exclusive_personalities
                    .iter()
                    .any(|p| Some(p.to_string()) == data.custom_id);

                b.clone()
                    .set_disabled(exclusive_ed || button_selected || index == MAX_PERSONALITIES)
                    .set_style(if button_selected {
                        ButtonStyle::Success
                    } else {
                        ButtonStyle::Secondary
                    })
            })
            .collect();

        let mut int_ctx = CommandContext::from_with_interaction(&ctx, Box::new(input));
        int_ctx
            .update_message(Response::default().set_components(make_multiple_rows(buttons.clone())))
            .await?;

        if index == MAX_PERSONALITIES {
            break;
        }
    }

    let mut valid_personalities = Vec::with_capacity(MAX_PERSONALITIES);
    for p in personalities {
        if let Some(personality) = p {
            valid_personalities.push(personality);
        } else {
            return Ok(());
        }
    }

    let mut skills = valid_personalities
        .iter()
        .flat_map(|p| p.initial_learnable_skills())
        .collect::<Vec<_>>();
    skills.sort_unstable();
    skills.dedup();

    let user_lock = match ctx
        .client
        .try_lock_user_for_timeout(author.id, "registrar", Duration::from_millis(1500))
        .await
    {
        Ok(guard) => guard,
        Err(active) => {
            ctx.reply(
                Response::new_user_reply(&author, format_busy_command_message(active.as_deref()))
                    .add_emoji_prefix(emojis::ERROR)
                    .set_ephemeral(),
            )
            .await?;
            return Ok(());
        }
    };

    if ctx
        .db()
        .characters()
        .get_by_user(&author.id.to_string())
        .await?
        .is_some()
    {
        ctx.reply(
            Response::new_user_reply(
                &author,
                "você já possui um personagem registrado! Use **/perfil** para ver ele.",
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
    let generation = account.state.generation;
    let inherited_recipes = account.state.unlocked_recipes.clone();
    let inherited_count = inherited_recipes.len();
    let starting_orbs = account.state.lineage_bonuses.starting_orbs;

    ctx.db()
        .characters()
        .register_character(
            author.id,
            Some(account.id),
            generation,
            inherited_recipes,
            starting_orbs,
            name.clone(),
            valid_personalities,
            skills,
        )
        .await?;
    drop(user_lock);

    let orbs_note = if starting_orbs > 0 {
        format!(" e **+{} ◎** iniciais", starting_orbs.to_readable_string())
    } else {
        String::new()
    };
    let lineage_note = if inherited_count > 0 || starting_orbs > 0 {
        format!(
            "\n📜 **Herança da Linhagem (Geração #{generation}):** {inherited_count} receita(s) preservada(s) no seu Livro de Receitas{orbs_note}."
        )
    } else {
        format!("\n🧬 **Linhagem:** Geração #{generation} iniciada.")
    };

    ctx.reply(Response::new_user_reply(
        &author,
        format!("você registrou o personagem **{}** com sucesso!{}\nUse **/perfil** para ver os atributos e aparência do seu personagem.\nUse **/aprender** para escolher as suas primeiras habilidades!\n\n**❓ Sua primeira vez?**\nUse **/tutorial** para aprender o básico de Etheris!", name, lineage_note),
    )
    .add_emoji_prefix(emojis::SUCCESS)).await?;

    Ok(())
}
