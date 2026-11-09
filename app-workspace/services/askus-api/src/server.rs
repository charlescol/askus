use std::net::TcpListener;

use actix_web::{App, HttpServer, web};
use serde::Deserialize;
use utoipa::openapi::{Info, OpenApi, Server};
use utoipa_actix_web::{AppExt, scope};
use utoipa_swagger_ui::SwaggerUi;

use crate::{common::config::Config, poll::handlers::create_poll};

#[derive(Clone, Deserialize)]
struct ApiMetadata {
    info: Info,
    servers: Vec<Server>,
}

pub async fn run_server(listener: TcpListener) -> std::io::Result<()> {
    let metadata: ApiMetadata =
        serde_json::from_str(include_str!("../openapi.json")).expect("Invalid OpenAPI metadata");

    let config = Config::new().expect("Failed to load configuration");

    let poll_service = web::Data::new(crate::poll::service::PollService::new(
        config.llm,
        config.telegram,
    ));

    HttpServer::new(move || {
        let mut openapi = OpenApi::default();
        openapi.info = metadata.info.clone();
        openapi.servers = Some(metadata.servers.clone());

        App::new()
            .into_utoipa_app()
            .openapi(openapi)
            .app_data(poll_service.clone())
            .service(scope::scope("/api/v1").service(create_poll))
            .openapi_service(|api| {
                SwaggerUi::new("/swagger-ui/{_:.*}").url("/api/openapi.json", api)
            })
            .into_app()
    })
    .listen(listener)?
    .run()
    .await
}
