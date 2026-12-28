use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::poll::{dto::PollRequest, error::PollError};

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PollInput {
    #[validate(length(min = 1))]
    pub subject: String,

    #[validate(length(min = 2))]
    pub participants: Vec<String>,
}

impl TryFrom<PollRequest> for PollInput {
    type Error = PollError;

    fn try_from(request: PollRequest) -> Result<Self, Self::Error> {
        let participants = request
            .participants
            .ok_or_else(|| PollError::InvalidPollRequest("Missing participants".to_string()))?;

        let subject = request
            .subject
            .ok_or_else(|| PollError::InvalidPollRequest("Missing subject".to_string()))?;

        let input = Self {
            subject,
            participants,
        };

        input
            .validate()
            .map_err(|e| PollError::InvalidPollRequest(e.to_string()))?;

        Ok(input)
    }
}
