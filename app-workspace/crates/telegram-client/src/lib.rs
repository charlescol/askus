use anyhow::{Result, bail};
use bon::Builder;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use validator::Validate;

#[derive(Debug, Clone, Builder, Validate, Deserialize, Serialize)]
pub struct Poll {
    /// Question generated for the poll.
    #[validate(length(min = 1))]
    pub question: String,

    #[validate(length(min = 2))]
    pub options: Vec<String>,
    #[builder(default = false)]
    #[serde(default)]
    pub is_anonymous: bool,
    #[builder(default = false)]
    #[serde(default)]
    pub allows_multiple_answers: bool,
}

#[derive(Builder)]
pub struct TelegramClient {
    #[builder(skip = reqwest::Client::new())]
    http_client: reqwest::Client,

    bot_token: String,
    chat_id: i64,

    #[builder(default = "https://api.telegram.org".to_string())]
    api_base_url: String,
}

impl TelegramClient {
    /// Send a poll to the configured Telegram chat.
    /// # Parameters
    /// - `poll`: the poll to send
    pub async fn send_poll(&self, poll: &Poll) -> Result<()> {
        let payload = json!({
            "chat_id": self.chat_id,
            "question": poll.question,
            "options": poll.options
                .iter()
                .map(|text| json!({ "text": text }))
                .collect::<Vec<_>>(),
            "is_anonymous": poll.is_anonymous,
            "allows_multiple_answers": poll.allows_multiple_answers,
        });

        let url = format!(
            "{}/bot{}/sendPoll",
            self.api_base_url.trim_end_matches('/'),
            self.bot_token
        );

        let response = self
            .http_client
            .post(url)
            .json(&payload)
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("Telegram request failed: {}", e.without_url()))?;

        let status = response.status();
        let body: Value = response.json().await?;

        if !status.is_success() || body["ok"] != true {
            bail!("Telegram API error ({status}): {body}");
        }

        Ok(())
    }
}
