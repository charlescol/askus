use crate::{
    common::error::ApiError,
    poll::{error::PollError, models::PollRequest, service::PollService},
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
    let request: PollRequest = if body.is_empty() {
        service.build_default_request()?
    } else {
        serde_json::from_slice(&body).map_err(|e| PollError::InvalidPollRequest(e.to_string()))?
    };

    request
        .validate()
        .map_err(|e| PollError::InvalidPollRequest(e.to_string()))?;

    let poll = service.generate_poll(request).await?;
    service.send_poll(poll).await?;

    Ok(HttpResponse::Created().finish())
}
