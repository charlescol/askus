#[get("/health")]
pub async fn health() -> HttpResponse {
    HttpResponse::Ok().finish()
}
