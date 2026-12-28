use std::collections::HashMap;

use anyhow::{Result, bail};
use bon::Builder;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize)]
struct JoinedMembersResponse {
    joined: HashMap<String, RoomMember>,
}

#[derive(Debug, Deserialize)]
struct RoomMember {
    display_name: Option<String>,
}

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
pub struct MatrixClient {
    #[builder(skip = reqwest::Client::new())]
    http_client: reqwest::Client,

    access_token: String,
    room_id: String,

    #[builder(default = "https://matrix.org".to_string())]
    api_base_url: String,
}

impl MatrixClient {
    /// Send a poll to the configured Matrix room.
    /// # Parameters
    /// - `poll`: the poll to send
    pub async fn send_poll(&self, poll: &Poll) -> Result<()> {
        poll.validate()?;

        if poll.options.len() > 20 {
            bail!("Matrix polls support at most 20 options");
        }

        if poll.is_anonymous {
            bail!("Matrix does not support truly anonymous polls");
        }

        let answers = poll
            .options
            .iter()
            .enumerate()
            .map(|(i, text)| {
                json!({
                    "id": i.to_string(),
                    "org.matrix.msc1767.text": text,
                })
            })
            .collect::<Vec<_>>();

        let max_selections = if poll.allows_multiple_answers {
            poll.options.len()
        } else {
            1
        };

        let fallback = std::iter::once(poll.question.clone())
            .chain(
                poll.options
                    .iter()
                    .enumerate()
                    .map(|(i, text)| format!("{}. {}", i + 1, text)),
            )
            .collect::<Vec<_>>()
            .join("\n");

        let payload = json!({
            "org.matrix.msc1767.text": fallback,
            "org.matrix.msc3381.poll.start": {
                "question": {
                    "org.matrix.msc1767.text": poll.question,
                },
                "kind": "org.matrix.msc3381.poll.disclosed",
                "max_selections": max_selections,
                "answers": answers,
            },
        });

        let txn_id = Uuid::new_v4().to_string();

        let mut url = reqwest::Url::parse(&self.api_base_url)?;

        url.path_segments_mut()
            .map_err(|_| anyhow::anyhow!("Invalid Matrix API base URL"))?
            .pop_if_empty()
            .extend([
                "_matrix",
                "client",
                "v3",
                "rooms",
                self.room_id.as_str(),
                "send",
                "org.matrix.msc3381.poll.start",
                txn_id.as_str(),
            ]);

        let response = self
            .http_client
            .put(url)
            .bearer_auth(&self.access_token)
            .json(&payload)
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("Matrix request failed: {}", e.without_url()))?;

        let status = response.status();
        let body: Value = response.json().await?;

        if !status.is_success() || body["event_id"].as_str().is_none() {
            bail!("Matrix API error ({status}): {body}");
        }

        Ok(())
    }

    /// Get the display names of all joined room members.
    /// # Returns
    /// A vector of display names of all joined room members. If a member does not have a display name, it will not be included in the result.
    pub async fn get_display_names(&self) -> Result<Vec<String>> {
        let mut url = reqwest::Url::parse(&self.api_base_url)?;

        url.path_segments_mut()
            .map_err(|_| anyhow::anyhow!("Invalid Matrix API base URL"))?
            .pop_if_empty()
            .extend([
                "_matrix",
                "client",
                "v3",
                "rooms",
                self.room_id.as_str(),
                "joined_members",
            ]);

        let response = self
            .http_client
            .get(url)
            .bearer_auth(&self.access_token)
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("Matrix request failed: {}", e.without_url()))?;

        let status = response.status();

        if !status.is_success() {
            let body: Value = response.json().await?;
            bail!("Matrix API error ({status}): {body}");
        }

        let body: JoinedMembersResponse = response.json().await?;

        let mut display_names = body
            .joined
            .into_values()
            .filter_map(|member| member.display_name)
            .collect::<Vec<_>>();

        display_names.sort();

        Ok(display_names)
    }
}
