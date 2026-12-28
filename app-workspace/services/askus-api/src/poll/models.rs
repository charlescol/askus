use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PollInput {
    #[validate(length(min = 1))]
    pub subject: String,

    #[validate(length(min = 2))]
    pub participants: Vec<String>,
}
