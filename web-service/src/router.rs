use axum::{Router, extract::State, http::StatusCode, response::IntoResponse, routing::post};
use repository::Repository;
use service::Service;

async fn add_donation<R: Repository>(State(_): State<Service<R>>) -> impl IntoResponse {
    StatusCode::NOT_IMPLEMENTED
}

fn donations_router<R: Repository + 'static>(service: Service<R>) -> Router {
    Router::new()
        .route("/", post(add_donation))
        .with_state(service)
}

pub fn router<R: Repository + 'static>(service: Service<R>) -> Router {
    Router::new().nest("/donations", donations_router(service))
}
