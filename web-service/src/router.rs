use axum::{Router, http::StatusCode, response::IntoResponse, routing::post};

async fn add_donation() -> impl IntoResponse {
    StatusCode::NOT_IMPLEMENTED
}

fn donations_router() -> Router {
    Router::new().route("/", post(add_donation))
}

pub fn router() -> Router {
    Router::new().nest("/donations", donations_router())
}
