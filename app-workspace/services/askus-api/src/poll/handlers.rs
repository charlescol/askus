use crate::{
    common::error::ApiError,
    poll::{dto::PollRequest, error::PollError, service::PollService},
};
use actix_web::{HttpResponse, post, web};
use validator::Validate;

#[utoipa::path(
    post,
    path = "/poll",
    request_body = PollRequest,
    responses(
        (status = 400, description = "Invalid request"),
        (status = 500, description = "Internal server error")
    ),
    tag = "Polls"
)]
#[post("/poll")]
async fn create_poll(
    service: web::Data<PollService>,
    body: web::Bytes,
) -> Result<HttpResponse, ApiError> {
    let request: PollRequest =
        serde_json::from_slice(&body).map_err(|e| PollError::InvalidPollRequest(e.to_string()))?;
    let input = service.resolve_request(request).await?;

    // Validate the input
    input
        .validate()
        .map_err(|e| PollError::InvalidPollRequest(e.to_string()))?;

    let poll = service.generate_poll(input).await?;
    service.send_poll(poll).await?;

    Ok(HttpResponse::Created().finish())
}
