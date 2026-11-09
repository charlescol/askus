use std::{net::TcpListener, sync::LazyLock, thread, time::Duration};

use askus_api::server::run_server;
use reqwest::StatusCode;
use serde_json::json;

/// Stores the address of the server.
/// This is a workaround for the fact that the server needs to be running before the tests are run.
/// The same server is used for all tests, so it is started once in a separate thread and then reused.
pub static SERVER_URL: LazyLock<String> = LazyLock::new(|| {
    dotenv::dotenv().ok();

    let listener = TcpListener::bind("127.0.0.1:0").expect("Failed to bind test server");

    let address = listener
        .local_addr()
        .expect("Failed to retrieve server address");

    thread::spawn(move || {
        actix_web::rt::System::new().block_on(async {
            run_server(listener).await.expect("Test server failed");
        });
    });

    let url = format!("http://{address}");
    let client = reqwest::blocking::Client::new();

    for _ in 0..100 {
        if let Ok(response) = client
            .get(format!("{url}/health"))
            .timeout(Duration::from_millis(200))
            .send()
        {
            if response.status().is_success() {
                return url;
            }
        }

        thread::sleep(Duration::from_millis(20));
    }

    panic!("Test server did not become healthy");
});

#[tokio::test]
#[ignore = "Requires OpenAI and Telegram API access"]
async fn test_create_poll() {
    let client = reqwest::Client::new();

    let response = client
        .post(format!("{}/api/v1/poll", *SERVER_URL))
        .json(&json!({
            "subject": "Friends night",
            "participants": [
                "Alice",
                "Bob",
                "Charlie",
                "Dave"
            ]
        }))
        .send()
        .await
        .expect("Failed to send HTTP request");

    assert_eq!(response.status(), StatusCode::CREATED);
}
