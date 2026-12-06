use std::sync::Arc;

use anyhow::Context;
use etheris_database::EtherisDatabase;
use etheris_discord::{
    application_command::CommandDataOption,
    twilight_http::{client::InteractionClient, Response as ApiResponse},
    twilight_model::{
        channel::{message::MessageFlags, Message},
        http::{
            attachment::Attachment,
            interaction::{InteractionResponse, InteractionResponseType},
        },
        id::{
            marker::{MessageMarker, UserMarker},
            Id,
        },
        user::User,
    },
    Interaction, InteractionData,
};

use crate::{watcher::Watcher, CommandContextHelper, EtherisClient, OptionHandler, Response};

fn should_fallback_to_channel(response: &Response) -> bool {
    !response
        .flags
        .map(|flags| flags.contains(MessageFlags::EPHEMERAL))
        .unwrap_or(false)
}

#[derive(Debug, Clone)]
pub struct CommandContext {
    pub client: Arc<EtherisClient>,
    pub interaction: Box<Interaction>,
    pub watcher: Arc<Watcher>,
    database: Arc<EtherisDatabase>,
    pub(crate) options: Vec<CommandDataOption>,

    pub already_replied: bool,
}

impl CommandContext {
    pub fn new(
        client: Arc<EtherisClient>,
        interaction: Box<Interaction>,
        watcher: Arc<Watcher>,
        database: Arc<EtherisDatabase>,
        options: Vec<CommandDataOption>,
    ) -> Self {
        Self {
            client,
            interaction,
            watcher,
            database,
            options,

            already_replied: false,
        }
    }

    pub fn from_with_interaction(ctx: &CommandContext, interaction: Box<Interaction>) -> Self {
        Self {
            client: ctx.client.clone(),
            watcher: ctx.watcher.clone(),
            database: ctx.database.clone(),
            already_replied: false,

            options: interaction
                .data
                .clone()
                .map(|data| match data {
                    InteractionData::ApplicationCommand(data) => data.options.clone(),
                    _ => vec![],
                })
                .unwrap_or_default(),

            interaction,
        }
    }

    pub fn interaction_client(&self) -> InteractionClient<'_> {
        self.client
            .http
            .interaction(self.interaction.application_id)
    }

    pub fn author_id(&self) -> Id<UserMarker> {
        self.interaction.author_id().unwrap()
    }

    pub fn options(&self) -> OptionHandler {
        OptionHandler { ctx: self }
    }

    pub fn helper(&mut self) -> CommandContextHelper {
        CommandContextHelper { ctx: self }
    }

    pub fn db(&self) -> Arc<EtherisDatabase> {
        self.database.clone()
    }

    pub async fn author(&self) -> anyhow::Result<User> {
        let id = self.author_id();
        let user = self.client.http.user(id).await?.model().await?;

        Ok(user)
    }

    pub async fn fetch_interaction_reply(&self) -> anyhow::Result<Message> {
        if !self.already_replied {
            anyhow::bail!("This CommandContext didn't replied yet");
        }

        let response = self
            .interaction_client()
            .response(&self.interaction.token)
            .await?;

        Ok(response.model().await?)
    }

    pub async fn reply(&mut self, response: impl Into<Response>) -> anyhow::Result<()> {
        if self.already_replied {
            self.followup_interaction(response).await?;
        } else {
            self.reply_interaction(response).await?;
        }

        Ok(())
    }

    pub async fn send(&mut self, response: impl Into<Response>) -> anyhow::Result<Message> {
        let response = response.into();
        if self.already_replied {
            match self.followup_interaction(response.clone()).await {
                Ok(resp) => Ok(resp.model().await?),
                Err(err) => {
                    if should_fallback_to_channel(&response) {
                        tracing::debug!(
                            error = %err,
                            "followup_interaction failed, falling back to send_in_channel"
                        );
                        Ok(self.send_in_channel(response).await?.model().await?)
                    } else {
                        Err(err)
                    }
                }
            }
        } else {
            self.reply_interaction(response).await?;
            self.fetch_interaction_reply().await
        }
    }

    pub async fn send_in_channel(
        &mut self,
        response: impl Into<Response>,
    ) -> anyhow::Result<ApiResponse<Message>> {
        let channel = self
            .interaction
            .channel
            .clone()
            .context("Channel not found")?;
        let response = response.into();
        let json = response.to_json();

        Ok(self
            .client
            .http
            .create_message(channel.id)
            .payload_json(&json)
            .await?)
    }

    pub async fn reply_interaction(&mut self, response: impl Into<Response>) -> anyhow::Result<()> {
        self.already_replied = true;
        let response = response.into();

        self.interaction_client()
            .create_response(
                self.interaction.id,
                &self.interaction.token,
                &InteractionResponse {
                    kind: InteractionResponseType::ChannelMessageWithSource,
                    data: Some(response.into()),
                },
            )
            .await?;

        Ok(())
    }

    pub async fn followup_interaction(
        &mut self,
        response: impl Into<Response>,
    ) -> anyhow::Result<ApiResponse<Message>> {
        let response = response.into();
        let json = response.to_json();

        Ok(self
            .interaction_client()
            .create_followup(&self.interaction.token)
            .payload_json(&json)
            .await?)
    }

    pub async fn update_interaction_reply(
        &self,
        response: impl Into<Response>,
    ) -> anyhow::Result<ApiResponse<Message>> {
        if !self.already_replied {
            anyhow::bail!("This CommandContext didn't replied yet");
        }

        let response = response.into();
        let json = response.to_json();

        Ok(self
            .interaction_client()
            .update_response(&self.interaction.token)
            .payload_json(&json)
            .await?)
    }

    pub async fn update_followup_message(
        &self,
        message_id: Id<MessageMarker>,
        response: impl Into<Response>,
    ) -> anyhow::Result<ApiResponse<Message>> {
        let response = response.into();
        let json = response.to_json();

        Ok(self
            .interaction_client()
            .update_followup(&self.interaction.token, message_id)
            .payload_json(&json)
            .await?)
    }

    pub async fn update_panel_message(
        &self,
        message: &Message,
        is_initial_reply: bool,
        response: impl Into<Response>,
    ) -> anyhow::Result<()> {
        let response = response.into();
        if is_initial_reply {
            match self.update_interaction_reply(response.clone()).await {
                Ok(_) => return Ok(()),
                Err(err) => {
                    tracing::debug!(
                        error = %err,
                        message_id = %message.id,
                        "update_interaction_reply failed, falling back to update_specific_message"
                    );
                }
            }
        } else {
            match self
                .update_followup_message(message.id, response.clone())
                .await
            {
                Ok(_) => return Ok(()),
                Err(err) => {
                    tracing::debug!(
                        error = %err,
                        message_id = %message.id,
                        "update_followup_message failed, falling back to update_specific_message"
                    );
                }
            }
        }

        self.update_specific_message(message, response).await
    }

    pub async fn delete_reply_message(&self) -> anyhow::Result<()> {
        self.interaction_client()
            .delete_response(&self.interaction.token)
            .await?;

        Ok(())
    }

    pub async fn update_message(&mut self, response: impl Into<Response>) -> anyhow::Result<()> {
        self.already_replied = true;
        let response = response.into();

        self.interaction_client()
            .create_response(
                self.interaction.id,
                &self.interaction.token,
                &InteractionResponse {
                    kind: InteractionResponseType::UpdateMessage,
                    data: Some(response.into()),
                },
            )
            .await?;

        Ok(())
    }

    pub async fn update_specific_message(
        &self,
        message: &Message,
        response: impl Into<Response>,
    ) -> anyhow::Result<()> {
        let response = response.into();

        const EMPTY_ARRAY: &[Attachment] = &[];
        let attachments = match response.attachments.as_ref() {
            Some(s) => s,
            None => EMPTY_ARRAY,
        };

        self.client
            .http
            .update_message(message.channel_id, message.id)
            .attachments(attachments)?
            .payload_json(&response.clone().to_json())
            .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_fallback_to_channel() {
        let normal = Response::from_string("mensagem normal");
        assert!(should_fallback_to_channel(&normal));

        let ephemeral = Response::from_string("apenas você").set_ephemeral();
        assert!(!should_fallback_to_channel(&ephemeral));
    }
}
