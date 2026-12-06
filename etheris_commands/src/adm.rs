use etheris_data::{
    items::{get_item, get_item_by_name},
    util::{translate, untranslate},
};
use etheris_database::bson::oid::ObjectId;
use etheris_util::{
    character_image::generate_character_image_buffer, generate_random_character_appearance,
};

use crate::prelude::*;

type IdString = String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Help,
    ResetCache(Option<IdString>),
    ResetCooldowns(Option<IdString>),
    ResetAp(Option<IdString>),
    Reskin(IdString),
    AddOrbs(IdString, i32),
    RemoveOrbs(IdString, i32),
    AddItem(IdString, String, i32),
    RemoveItem(IdString, String, i32),
    Translate(String),
    Untranslate(String),
    GenerateSkin,
}

impl Command {
    pub const HELP_EXAMPLES: &'static [&'static str] = &[
        "help",
        "reset cache [id]",
        "reset cooldowns [id]",
        "reset ap [all|id]",
        "reskin <id>",
        "add orbs <id> [quantity]",
        "remove orbs <id> [quantity]",
        "add item <id> <item> [quantity]",
        "remove item <id> <item> [quantity]",
        "translate <text>",
        "untranslate <text>",
        "generate skin",
    ];

    pub fn parse(input: &str) -> Option<Command> {
        let mut splitted = input.trim().split(' ');

        let command = splitted.next()?.to_lowercase();

        match command.as_str() {
            "help" => Some(Command::Help),
            "translate" => Some(Command::Translate(splitted.collect::<Vec<_>>().join(" "))),
            "untranslate" => Some(Command::Untranslate(splitted.collect::<Vec<_>>().join(" "))),
            "reset" => {
                let subcommand = splitted.next()?.to_lowercase();
                match subcommand.as_str() {
                    "cache" => {
                        let id = splitted.next().map(str::to_owned);
                        Some(Command::ResetCache(id))
                    }
                    "cooldowns" | "cd" => {
                        let id = splitted.next().map(str::to_owned);
                        Some(Command::ResetCooldowns(id))
                    }
                    "ap" => {
                        let target = splitted
                            .next()
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .and_then(|s| {
                                if s.eq_ignore_ascii_case("all") || s.eq_ignore_ascii_case("todos")
                                {
                                    None
                                } else {
                                    Some(s.to_owned())
                                }
                            });
                        Some(Command::ResetAp(target))
                    }
                    _ => None,
                }
            }
            "reskin" => {
                let id = splitted.next().map(str::to_owned)?;
                Some(Command::Reskin(id))
            }
            "add" | "remove" => {
                let subcommand = splitted.next()?.to_lowercase();

                match subcommand.as_str() {
                    "orbs" => {
                        let id = splitted.next()?.to_lowercase();
                        let quantity = splitted.next().unwrap_or("1").parse::<i32>().ok()?;

                        match command.as_str() {
                            "add" => Some(Command::AddOrbs(id, quantity)),
                            "remove" => Some(Command::RemoveOrbs(id, quantity)),
                            _ => None,
                        }
                    }
                    "item" => {
                        let id = splitted.next()?.to_lowercase();
                        let item = splitted.next()?.to_owned();
                        let quantity = splitted.next().unwrap_or("1").parse::<i32>().ok()?;

                        match command.as_str() {
                            "add" => Some(Command::AddItem(id, item, quantity)),
                            "remove" => Some(Command::RemoveItem(id, item, quantity)),
                            _ => None,
                        }
                    }
                    _ => None,
                }
            }
            "generate" => {
                let subcommand = splitted.next()?.to_lowercase();

                match subcommand.as_str() {
                    "skin" => Some(Command::GenerateSkin),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

#[command("Comando restrito.")]
#[name("adm")]
#[character_required(false)]
pub async fn adm(
    mut ctx: CommandContext,
    #[rename("comando")]
    #[description("Comando a ser executado")]
    command: String,
) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    if !config::is_admin(author.id.get()) {
        ctx.reply(
            Response::new_user_reply(&author, "você não tem permissão para usar esse comando!")
                .add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    }

    let Some(command) = Command::parse(&command) else {
        ctx.reply(
            Response::new_user_reply(&author, "comando inválido!").add_emoji_prefix(emojis::ERROR),
        )
        .await?;
        return Ok(());
    };

    macro_rules! parse_character {
        ($id:expr) => {{
            let id = match $id.as_str() {
                "self" => author.id.to_string(),
                _ => $id,
            };

            match ctx.db().characters().get_by_user(&id).await? {
                Some(character) => Some(character),
                None => {
                    ctx.db()
                        .characters()
                        .get_by_id(ObjectId::parse_str(id)?)
                        .await?
                }
            }
        }};
    }

    match command {
        Command::Help => {
            ctx.reply(Response::new_user_reply(
                &author,
                format!(
                    "exemplos de comandos:\n```\n{}\n```",
                    Command::HELP_EXAMPLES.join("\n")
                ),
            ))
            .await?;
        }
        Command::Translate(text) => {
            let output = translate(&text);
            ctx.reply(Response::new_user_reply(&author, format!("```{output}```")))
                .await?;
        }
        Command::Untranslate(text) => {
            let output = untranslate(&text);
            ctx.reply(Response::new_user_reply(&author, format!("```{output}```")))
                .await?;
        }
        Command::ResetCache(id) => {
            let character = parse_character!(id.clone().unwrap_or(author.id.to_string()))
                .context("character not found")?;
            ctx.reply(Response::new_user_reply(
                &author,
                format!(
                    "o cache em memória foi desativado na arquitetura multi-processo; leituras de {} já vêm direto do MongoDB.",
                    character.name
                ),
            ))
            .await?;
        }
        Command::ResetCooldowns(id) => {
            let user = ctx
                .client
                .get_user(Id::new(
                    id.clone().unwrap_or(author.id.to_string()).parse()?,
                ))
                .await?;
            ctx.db()
                .cooldowns()
                .delete_all_user_cooldowns(user.id.to_string())
                .await?;

            ctx.reply(Response::new_user_reply(
                &author,
                format!(
                    "você resetou os cooldowns de {} com sucesso.",
                    user.display_name()
                ),
            ))
            .await?;
        }
        Command::ResetAp(target) => match target {
            None => {
                let modified = ctx.db().characters().reset_all_action_points().await?;
                ctx.reply(Response::new_user_reply(
                    &author,
                    format!(
                        "você resetou o AP de **{modified}** personagem(ns) vivo(s) com sucesso."
                    ),
                ))
                .await?;
            }
            Some(id) => {
                let character = parse_character!(id).context("character not found")?;
                let modified = ctx
                    .db()
                    .characters()
                    .reset_character_action_points(character.id)
                    .await?;
                let message = if modified {
                    format!(
                        "você resetou o AP de **{}** para **{}/{}** com sucesso.",
                        character.name, character.max_action_points, character.max_action_points
                    )
                } else {
                    format!(
                        "o AP de **{}** já está cheio (**{}/{}**) ou o personagem não está elegível para recarga.",
                        character.name, character.action_points, character.max_action_points
                    )
                };
                ctx.reply(Response::new_user_reply(&author, message))
                    .await?;
            }
        },
        Command::Reskin(id) => {
            let mut character = parse_character!(id).context("character not found")?;
            character.appearance = generate_random_character_appearance();

            ctx.db().characters().save(character.clone()).await?;

            ctx.reply(Response::new_user_reply(
                &author,
                format!(
                    "você regerou a aparência do personagem **{}** com sucesso.",
                    character.name
                ),
            ))
            .await?;
        }
        Command::AddOrbs(id, quantity) => {
            let mut character = parse_character!(id).context("character not found")?;

            character.add_orbs(quantity.clamp(1, i32::MAX) as i64);
            ctx.db().characters().save(character.clone()).await?;

            ctx.reply(Response::new_user_reply(
                &author,
                format!(
                    "você adicionou **{} ◎** ao personagem {} com sucesso.",
                    quantity, character.name
                ),
            ))
            .await?;
        }
        Command::RemoveOrbs(id, quantity) => {
            let mut character = parse_character!(id).context("character not found")?;

            character.remove_orbs(quantity.clamp(1, i32::MAX) as i64);
            ctx.db().characters().save(character.clone()).await?;

            ctx.reply(Response::new_user_reply(
                &author,
                format!(
                    "você removeu **{} ◎** ao personagem {} com sucesso.",
                    quantity, character.name
                ),
            ))
            .await?;
        }
        Command::AddItem(id, item, quantity) => {
            let mut character = parse_character!(id).context("character not found")?;
            let item = match get_item(&item) {
                Some(item) => item,
                None => get_item_by_name(&item).context("item not found")?,
            };

            character.add_item(item, quantity.clamp(1, i32::MAX) as usize, None);
            ctx.db().characters().save(character.clone()).await?;

            ctx.reply(Response::new_user_reply(
                &author,
                format!(
                    "você adicionou **{}x {}** ao personagem {} com sucesso.",
                    quantity, item.display_name, character.name
                ),
            ))
            .await?;
        }
        Command::RemoveItem(id, item, quantity) => {
            let mut character = parse_character!(id).context("character not found")?;
            let item = match get_item(&item) {
                Some(item) => item,
                None => get_item_by_name(&item).context("item not found")?,
            };

            character.remove_item(item, quantity.clamp(1, i32::MAX) as usize);
            ctx.db().characters().save(character.clone()).await?;

            ctx.reply(Response::new_user_reply(
                &author,
                format!(
                    "você removeu **{}x {}** ao personagem {} com sucesso.",
                    quantity, item.display_name, character.name
                ),
            ))
            .await?;
        }
        Command::GenerateSkin => {
            let image = generate_character_image_buffer(&generate_random_character_appearance());
            let attachment = DiscordAttachment::from_bytes("image.png".to_owned(), image, 1);

            let embed = EmbedBuilder::new_common()
                .set_color(Color::LIGHT_CYAN)
                .set_image(format!("attachment://{}", attachment.filename));

            ctx.reply(Response::from(embed).set_attachments(vec![attachment]))
                .await?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Command;

    #[test]
    fn parse_reset_ap_variants() {
        assert_eq!(Command::parse("reset ap"), Some(Command::ResetAp(None)));
        assert_eq!(Command::parse("reset ap all"), Some(Command::ResetAp(None)));
        assert_eq!(
            Command::parse("reset ap TODOS"),
            Some(Command::ResetAp(None))
        );
        assert_eq!(Command::parse("reset ap   "), Some(Command::ResetAp(None)));
        assert_eq!(
            Command::parse("reset ap self"),
            Some(Command::ResetAp(Some("self".to_string())))
        );
        assert_eq!(
            Command::parse("reset ap 283733395165413376"),
            Some(Command::ResetAp(Some("283733395165413376".to_string())))
        );
    }

    #[test]
    fn parse_reset_cooldowns_still_works() {
        assert_eq!(
            Command::parse("reset cooldowns"),
            Some(Command::ResetCooldowns(None))
        );
        assert_eq!(
            Command::parse("reset cd 123"),
            Some(Command::ResetCooldowns(Some("123".to_string())))
        );
    }
}
