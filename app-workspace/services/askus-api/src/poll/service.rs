use llm_client::LlmClient;
use telegram_client::TelegramClient;
use validator::Validate;

use crate::{
    common::config::{LLMConfig, TelegramConfig},
    poll::{error::PollError, models::PollRequest},
};

const LLM_INSTRUCTIONS: &str = include_str!("../../prompts/askus.md");

pub struct PollService {
    llm_client: LlmClient,
    telegram_client: TelegramClient,
}

impl PollService {
    /// Initialize the service with the given LLM configuration. The service will read the LLM instructions from the file `./prompts/askus.md`.
    /// # Parameters
    /// - `llm_config`: the LLM configuration to use for the service
    pub fn new(llm_config: LLMConfig, telegram_config: TelegramConfig) -> Self {
        let llm_client = llm_client::LlmClient::builder()
            .api_key(llm_config.api_key)
            .maybe_api_url(llm_config.api_url)
            .maybe_model(llm_config.model)
            .build();

        let telegram_client = TelegramClient::builder()
            .bot_token(telegram_config.bot_token)
            .chat_id(telegram_config.chat_id)
            .build();

        Self {
            llm_client,
            telegram_client,
        }
    }

    /// Generate a poll using the LLM API.
    /// This service assumes the `PollRequest::validate` method has been called before calling this method.
    /// The client is responsible to provide an llm instructions that produces a valid Poll object as response.
    /// # Parameters
    /// - `request`: the poll request to send to the LLM API
    pub(super) async fn generate_poll(
        &self,
        request: PollRequest,
    ) -> Result<telegram_client::Poll, PollError> {
        let input = &serde_json::to_string(&request)
            .map_err(|e| PollError::InvalidPollRequest(e.to_string()))?;

        let poll = self
            .llm_client
            .generate::<telegram_client::Poll>(&LLM_INSTRUCTIONS, input)
            .await
            .map_err(|e| PollError::LLMServerError(e))?;

        poll.validate()
            .map_err(|e| PollError::InvalidPollResponse(e.to_string()))?;

        Ok(poll)
    }

    /// Send a poll to the Telegram API.
    /// This service assumes the `Poll::validate` method has been called before calling this method.
    /// # Parameters
    /// - `poll`: the poll to send to the Telegram API
    pub(super) async fn send_poll(&self, poll: telegram_client::Poll) -> Result<(), PollError> {
        self.telegram_client
            .send_poll(&poll)
            .await
            .map_err(|e| PollError::SendPollError(e.to_string()))?;
        Ok(())
    }
}
