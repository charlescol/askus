use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate, utoipa::ToSchema)]
pub struct PollRequest {
    /// The subject of the poll. Generated automatically if omitted.
    #[validate(length(min = 1))]
    #[schema(min_length = 1, example = "Friends night")]
    pub subject: Option<String>,

    /// Poll participants. Fetched from Matrix if omitted.
    #[validate(length(min = 2))]
    #[schema(example = json!(["Alice", "Bob", "Charlie", "Dave"]))]
    pub participants: Option<Vec<String>>,
}
