use std::net::TcpListener;

use askus_api::server::run_server;
use tracing_subscriber::EnvFilter;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let (writer, _guard) = tracing_appender::non_blocking(std::io::stdout());
    tracing_subscriber::fmt()
        .with_writer(writer)
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let listener = TcpListener::bind("0.0.0.0:8080")?;
    run_server(listener).await
}
