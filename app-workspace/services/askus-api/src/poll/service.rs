use llm_client::LlmClient;
use rand::seq::IndexedRandom;
use telegram_client::TelegramClient;
use validator::Validate;

use crate::{
    common::config::{Config, PollConfig},
    poll::{error::PollError, models::PollRequest},
};

pub struct PollService {
    llm_client: LlmClient,
    telegram_client: TelegramClient,
    poll_config: PollConfig,
    llm_instructions: String,
}

impl PollService {
    /// Initialize the service with the given LLM configuration. The service will read the LLM instructions from the file `./prompts/askus.md`.
    /// # Parameters
    /// - `llm_config`: the LLM configuration to use for the service
    pub fn new(config: Config) -> Self {
        let llm_client = llm_client::LlmClient::builder()
            .api_key(config.llm.api_key)
            .maybe_api_url(config.llm.api_url)
            .maybe_model(config.llm.model)
            .build();

        let telegram_client = TelegramClient::builder()
            .bot_token(config.telegram.bot_token)
            .chat_id(config.telegram.chat_id)
            .build();

        Self {
            llm_client,
            telegram_client,
            poll_config: config.poll,
            llm_instructions: config.llm_instructions,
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
            .generate::<telegram_client::Poll>(&self.llm_instructions, input)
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

    /// Build a poll request from the poll configuration.
    /// The request is not guaranteed to be valid.
    /// `PollRequest::validate` method should be called to validate the request.
    pub(super) fn build_default_request(&self) -> Result<PollRequest, PollError> {
        Ok(PollRequest {
            participants: self.poll_config.participants.clone(),
            subject: self
                .poll_config
                .subjects
                .choose(&mut rand::rng())
                .cloned()
                .ok_or(PollError::CreatePollError(
                    "Subjects list cannot be empty".into(),
                ))?,
        })
    }
}
