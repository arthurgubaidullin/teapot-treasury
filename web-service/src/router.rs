use crate::{donation_list::DonationList, new_donation::NewDonation};
use axum::{Json, Router, extract::State, http::StatusCode, response::IntoResponse, routing::get};
use repository::Repository;
use service::Service;

async fn add_donation<R: Repository>(
    State(service): State<Service<R>>,
    Json(new_donation): Json<NewDonation>,
) -> impl IntoResponse {
    service
        .add_donation(&new_donation)
        .await
        .map(|()| StatusCode::CREATED)
        .map_err(|e| {
            tracing::error!(e);

            StatusCode::INTERNAL_SERVER_ERROR
        })
}

async fn list_donations<R: Repository>(State(service): State<Service<R>>) -> impl IntoResponse {
    service
        .get_donations()
        .await
        .map(DonationList::from)
        .map_err(|e| {
            tracing::error!(e);

            StatusCode::INTERNAL_SERVER_ERROR
        })
}

fn donations_router<R: Repository + 'static>(service: Service<R>) -> Router {
    Router::new()
        .route("/", get(list_donations).post(add_donation))
        .with_state(service)
}

pub fn router<R: Repository + 'static>(service: Service<R>) -> Router {
    Router::new().nest("/donations", donations_router(service))
}
