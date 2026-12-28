use llm_client::LlmClient;
use matrix_client::MatrixClient;
use rand::seq::IndexedRandom;
use validator::Validate;

use crate::{
    common::config::{Config, PollConfig},
    poll::{dto::PollRequest, error::PollError, models::PollInput},
};

pub struct PollService {
    llm_client: LlmClient,
    client: MatrixClient,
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

        let matrix_client = MatrixClient::builder()
            .access_token(config.matrix.access_token)
            .room_id(config.matrix.room_id)
            .maybe_api_base_url(config.matrix.api_base_url)
            .build();

        Self {
            llm_client,
            client: matrix_client,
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
        request: PollInput,
    ) -> Result<matrix_client::Poll, PollError> {
        let input = &serde_json::to_string(&request)
            .map_err(|e| PollError::InvalidPollRequest(e.to_string()))?;

        let poll = self
            .llm_client
            .generate::<matrix_client::Poll>(&self.llm_instructions, input)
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
    pub(super) async fn send_poll(&self, poll: matrix_client::Poll) -> Result<(), PollError> {
        self.client
            .send_poll(&poll)
            .await
            .map_err(|e| PollError::SendPollError(e.to_string()))?;
        Ok(())
    }

    /// Resolve a poll request by filling in missing fields with default values or fetching them from the Matrix API.
    /// # Parameters
    /// - `request`: the poll request to resolve
    pub(super) async fn resolve_request(
        &self,
        request: PollRequest,
    ) -> Result<PollInput, PollError> {
        let participants = match request.participants {
            Some(participants) => participants,
            None => self
                .client
                .get_display_names()
                .await
                .map_err(|e| PollError::GetMembersError(e.to_string()))?
                .into_iter()
                .filter(|name| !self.poll_config.exclude.contains(name))
                .collect(),
        };

        let subject = match request.subject {
            Some(subject) => subject,
            None => self
                .poll_config
                .subjects
                .choose(&mut rand::rng())
                .cloned()
                .ok_or(PollError::CreatePollError(
                    "Subjects list cannot be empty".into(),
                ))?,
        };
        Ok(PollInput {
            participants,
            subject,
        })
    }
}
