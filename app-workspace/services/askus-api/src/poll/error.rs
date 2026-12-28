use thiserror::Error;
use tracing::info;

use crate::common::error::ApiError;

#[derive(Debug, Error)]
pub enum PollError {
    #[error("Invalid poll request: {0}")]
    InvalidPollRequest(String),

    #[error("Error while creating poll {0}")]
    CreatePollError(String),

    #[error("Error while fetching members display names: {0}")]
    GetMembersError(String),

    #[error("LLM Server Error: {0}")]
    LLMServerError(#[from] anyhow::Error),

    #[error("Invalid poll response: {0}")]
    InvalidPollResponse(String),

    #[error("Error while sending poll {0}")]
    SendPollError(String),
}

impl From<PollError> for ApiError {
    fn from(error: PollError) -> Self {
        info!("Error while processing poll: {:?}", error);
        match error {
            PollError::InvalidPollRequest(msg) => ApiError::BadRequest(msg.to_string()),
            PollError::LLMServerError(_) => ApiError::Internal,
            PollError::InvalidPollResponse(_) => ApiError::Internal,
            PollError::SendPollError(_) => ApiError::Internal,
            PollError::CreatePollError(_) => ApiError::Internal,
            PollError::GetMembersError(_) => ApiError::Internal,
        }
    }
}
