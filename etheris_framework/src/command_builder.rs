#![allow(unused)]
use std::collections::HashMap;

use etheris_discord::{
    twilight_model::{
        application::command::{CommandOption, CommandOptionType, CommandType},
        id::{
            marker::{ApplicationMarker, GuildMarker},
            Id,
        },
    },
    ApiCommand,
};

#[derive(Debug, Clone, PartialEq)]
pub struct CommandBuilder {
    pub command: ApiCommand,
}

impl CommandBuilder {
    pub fn new(
        application_id: Id<ApplicationMarker>,
        name: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            command: ApiCommand {
                application_id: Some(application_id),
                name: name.into(),
                description: description.into(),
                default_member_permissions: None,
                name_localizations: None,
                description_localizations: None,
                dm_permission: None,
                guild_id: None,
                id: None,
                nsfw: None,
                kind: CommandType::ChatInput,
                options: vec![],
                version: Id::new(1),
            },
        }
    }

    pub fn set_guild_id(mut self, guild_id: Id<GuildMarker>) -> Self {
        self.command.guild_id = Some(guild_id);
        self
    }

    pub fn add_option(mut self, option: CommandOptionBuilder) -> Self {
        self.command.options.push(option.build());
        self
    }

    pub fn set_options(mut self, options: Vec<CommandOption>) -> Self {
        self.command.options = options;
        self
    }

    pub fn build(self) -> ApiCommand {
        self.command
    }
}

pub struct CommandOptionBuilder {
    option: CommandOption,
}

impl CommandOptionBuilder {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        kind: CommandOptionType,
    ) -> Self {
        Self {
            option: CommandOption {
                name: name.into(),
                description: description.into(),
                kind,
                autocomplete: None,
                channel_types: None,
                choices: None,
                name_localizations: None,
                description_localizations: None,
                min_length: None,
                max_length: None,
                min_value: None,
                max_value: None,
                options: None,
                required: None,
            },
        }
    }

    pub fn set_required(mut self, required: bool) -> Self {
        self.option.required = Some(required);
        self
    }

    pub fn set_min_max_length(mut self, min: u16, max: u16) -> Self {
        self.option.min_length = Some(min);
        self.option.max_length = Some(max);
        self
    }

    pub fn set_options(mut self, options: Vec<CommandOption>) -> Self {
        self.option.options = Some(options);
        self
    }

    pub fn build(self) -> CommandOption {
        self.option
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_builder_and_option_builder() {
        let app_id = Id::new(42);
        let guild_id = Id::new(99);
        let opt =
            CommandOptionBuilder::new("nome", "Nome do personagem", CommandOptionType::String)
                .set_required(true)
                .set_min_max_length(3, 24)
                .build();

        let cmd = CommandBuilder::new(app_id, "registrar", "Cria um personagem")
            .set_guild_id(guild_id)
            .add_option(CommandOptionBuilder::new(
                "idade",
                "Idade inicial",
                CommandOptionType::Integer,
            ))
            .set_options(vec![opt.clone()])
            .build();

        assert_eq!(cmd.application_id, Some(app_id));
        assert_eq!(cmd.guild_id, Some(guild_id));
        assert_eq!(cmd.name, "registrar");
        assert_eq!(cmd.description, "Cria um personagem");
        assert_eq!(cmd.kind, CommandType::ChatInput);
        assert_eq!(cmd.options, vec![opt]);
        assert_eq!(cmd.options[0].required, Some(true));
        assert_eq!(cmd.options[0].min_length, Some(3));
        assert_eq!(cmd.options[0].max_length, Some(24));
    }

    #[test]
    fn test_option_builder_nested_options() {
        let child =
            CommandOptionBuilder::new("alvo", "Alvo do comando", CommandOptionType::String).build();
        let sub =
            CommandOptionBuilder::new("iniciar", "Inicia sessão", CommandOptionType::SubCommand)
                .set_options(vec![child.clone()])
                .build();

        assert_eq!(sub.kind, CommandOptionType::SubCommand);
        assert_eq!(sub.options, Some(vec![child]));
    }
}
