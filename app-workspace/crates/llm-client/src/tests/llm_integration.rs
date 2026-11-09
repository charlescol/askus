use my_crate::LlmClient;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct TestResponse {
    message: String,
}

#[tokio::test]
#[ignore = "Requires a valid OpenAI API key"]
async fn test_generate() {
    dotenv::dotenv().ok();

    let client = LlmClient::builder()
        .api_key(std::env::var("OPENAI_API_KEY").expect("OPENAI_API_KEY must be set"))
        .build();

    let result: TestResponse = client
        .generate(
            "Return a JSON object with a non-empty message field.",
            "Say hello.",
        )
        .await
        .expect("Failed to generate LLM response");

    assert!(!result.message.trim().is_empty());
}
