use etheris_discord::{
    application_command::CommandDataOption,
    twilight_model::{
        application::interaction::application_command::CommandOptionValue, user::User,
    },
};

use crate::CommandContext;

pub fn find_option_value<'a>(
    options: &'a [CommandDataOption],
    option_name: &str,
) -> Option<&'a CommandOptionValue> {
    options
        .iter()
        .find(|o| o.name == option_name)
        .map(|o| &o.value)
}

pub fn option_as_string(value: &CommandOptionValue) -> Option<String> {
    match value {
        CommandOptionValue::String(value) => Some(value.clone()),
        _ => None,
    }
}

pub fn option_as_integer(value: &CommandOptionValue) -> Option<i64> {
    match value {
        CommandOptionValue::Integer(value) => Some(*value),
        _ => None,
    }
}

pub fn option_as_number(value: &CommandOptionValue) -> Option<f64> {
    match value {
        CommandOptionValue::Number(value) => Some(*value),
        _ => None,
    }
}

pub fn option_as_boolean(value: &CommandOptionValue) -> Option<bool> {
    match value {
        CommandOptionValue::Boolean(value) => Some(*value),
        _ => None,
    }
}

pub struct OptionHandler<'a> {
    pub ctx: &'a CommandContext,
}

impl<'a> OptionHandler<'a> {
    pub fn get_option_value(
        &self,
        option_name: impl Into<String>,
    ) -> anyhow::Result<Option<CommandOptionValue>> {
        let option_name: String = option_name.into();
        Ok(find_option_value(&self.ctx.options, &option_name).cloned())
    }

    pub fn get_string(&self, option_name: impl Into<String>) -> anyhow::Result<Option<String>> {
        let Some(value) = self.get_option_value(option_name)? else {
            return Ok(None);
        };

        Ok(option_as_string(&value))
    }

    pub fn get_integer(&self, option_name: impl Into<String>) -> anyhow::Result<Option<i64>> {
        let Some(value) = self.get_option_value(option_name)? else {
            return Ok(None);
        };

        Ok(option_as_integer(&value))
    }

    pub fn get_number(&self, option_name: impl Into<String>) -> anyhow::Result<Option<f64>> {
        let Some(value) = self.get_option_value(option_name)? else {
            return Ok(None);
        };

        Ok(option_as_number(&value))
    }

    pub async fn get_user(&self, option_name: impl Into<String>) -> anyhow::Result<Option<User>> {
        let Some(value) = self.get_option_value(option_name)? else {
            return Ok(None);
        };

        Ok(match value {
            CommandOptionValue::User(user_id) => {
                let user = self.ctx.client.get_user(user_id).await?;

                Some(user)
            }
            _ => None,
        })
    }

    pub fn get_boolean(&self, option_name: impl Into<String>) -> anyhow::Result<Option<bool>> {
        let Some(value) = self.get_option_value(option_name)? else {
            return Ok(None);
        };

        Ok(option_as_boolean(&value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opt(name: &str, value: CommandOptionValue) -> CommandDataOption {
        CommandDataOption {
            name: name.to_string(),
            value,
        }
    }

    #[test]
    fn test_find_and_extract_option_values() {
        let options = vec![
            opt("nome", CommandOptionValue::String("Kael".to_string())),
            opt("quantidade", CommandOptionValue::Integer(12)),
            opt("fator", CommandOptionValue::Number(1.5)),
            opt("arriscado", CommandOptionValue::Boolean(true)),
        ];

        assert_eq!(
            find_option_value(&options, "nome").and_then(option_as_string),
            Some("Kael".to_string())
        );
        assert_eq!(
            find_option_value(&options, "quantidade").and_then(option_as_integer),
            Some(12)
        );
        assert_eq!(
            find_option_value(&options, "fator").and_then(option_as_number),
            Some(1.5)
        );
        assert_eq!(
            find_option_value(&options, "arriscado").and_then(option_as_boolean),
            Some(true)
        );
        assert!(find_option_value(&options, "inexistente").is_none());
        // Type mismatch yields None
        assert!(find_option_value(&options, "nome")
            .and_then(option_as_integer)
            .is_none());
    }
}
