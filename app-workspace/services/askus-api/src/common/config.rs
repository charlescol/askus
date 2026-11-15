use init_config::{
    ConfigLoader,
    error::ConfigError::{self, ConfigFileNotFound},
};
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct Config {
    pub llm: LLMConfig,
    pub telegram: TelegramConfig,
    pub poll: PollConfig,
    pub llm_instructions: String,
}

#[derive(Debug, Clone)]
pub struct LLMConfig {
    pub api_key: String,
    pub api_url: Option<String>,
    pub model: Option<String>,
}
#[derive(Debug, Clone)]
pub struct TelegramConfig {
    pub bot_token: String,
    pub chat_id: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PollConfig {
    pub participants: Vec<String>,
    pub subjects: Vec<String>,
}

impl Config {
    pub fn new() -> Result<Self, ConfigError> {
        #[cfg(debug_assertions)]
        dotenv::dotenv().ok();

        Ok(Self {
            llm: LLMConfig {
                api_key: ConfigLoader::load_or_fail("OPENAI_API_KEY")?,
                api_url: ConfigLoader::optional_env_var("OPENAI_API_URL"),
                model: ConfigLoader::optional_env_var("OPENAI_MODEL"),
            },
            telegram: TelegramConfig {
                bot_token: ConfigLoader::load_or_fail("TELEGRAM_BOT_TOKEN")?,
                chat_id: ConfigLoader::try_parse_env_var("TELEGRAM_CHAT_ID")?,
            },
            poll: ConfigLoader::load_toml_config(&ConfigLoader::load_or_default(
                "POLL_CONFIG_PATH",
                "resources/poll_config.toml",
            ))?,
            llm_instructions: std::fs::read_to_string("resources/prompts/askus.md")
                .map_err(|e| ConfigFileNotFound(e.to_string()))?,
        })
    }
}
