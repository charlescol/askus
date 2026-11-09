use telegram_client::{Poll, TelegramClient};

#[tokio::test]
#[ignore = "Requires valid Telegram credentials and a chat"]
async fn test_send_poll() {
    let poll = Poll::builder()
        .question("Are you free on Sunday?".into())
        .options(vec!["Yes".into(), "No".into(), "Maybe".into()])
        .build();

    dotenv::dotenv().ok();

    let telegram_client = TelegramClient::builder()
        .bot_token(std::env::var("TELEGRAM_BOT_TOKEN").expect("TELEGRAM_BOT_TOKEN must be set"))
        .chat_id(
            std::env::var("TELEGRAM_CHAT_ID")
                .expect("TELEGRAM_CHAT_ID must be set")
                .parse::<i64>()
                .expect("TELEGRAM_CHAT_ID must be a valid i64"),
        )
        .build();

    let result = telegram_client.send_poll(&poll).await;

    assert!(result.is_ok(), "Failed to send poll: {result:?}");
}
