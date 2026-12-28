use init_config::{
    ConfigLoader,
    error::ConfigError::{self, ConfigFileNotFound},
};
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct Config {
    pub llm: LLMConfig,
    pub matrix: MatrixConfig,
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
pub struct MatrixConfig {
    pub access_token: String,
    pub room_id: String,
    pub api_base_url: Option<String>,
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
            matrix: MatrixConfig {
                access_token: ConfigLoader::load_or_fail("MATRIX_ACCESS_TOKEN")?,
                room_id: ConfigLoader::load_or_fail("MATRIX_ROOM_ID")?,
                api_base_url: ConfigLoader::optional_env_var("MATRIX_API_BASE_URL"),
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
