use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug, Serialize, Deserialize, Validate, utoipa::ToSchema)]
pub struct PollRequest {
    /// The subject of the poll, eg "Friends night"
    #[validate(length(min = 1))]
    #[schema(min_length = 1, example = "Friends night")]
    pub subject: String,

    /// The participants name of the poll, eg ["Alice", "Bob", "Charlie", "Dave"]
    #[validate(length(min = 2))]
    #[schema(min_items = 2, example = json!(["Alice", "Bob", "Charlie", "Dave"]))]
    pub participants: Vec<String>,
}
