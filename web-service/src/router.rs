use crate::{
    donation::Donation, donation_list::DonationList, expense_list::ExpenseList,
    new_donation::NewDonation, new_expense::NewExpense, service_error::ServiceError,
    treasury::Treasury,
};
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
        .map(Donation::from)
        .map(|donation| (StatusCode::CREATED, donation))
        .map_err(ServiceError::from)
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

async fn add_expense<R: Repository>(
    State(service): State<Service<R>>,
    Json(new_expense): Json<NewExpense>,
) -> impl IntoResponse {
    service
        .add_expense(&new_expense)
        .await
        .map(|()| StatusCode::CREATED)
        .map_err(|e| {
            tracing::error!(e);

            StatusCode::INTERNAL_SERVER_ERROR
        })
}

async fn list_expenses<R: Repository>(State(service): State<Service<R>>) -> impl IntoResponse {
    service
        .get_expenses()
        .await
        .map(ExpenseList::from)
        .map_err(|e| {
            tracing::error!(e);

            StatusCode::INTERNAL_SERVER_ERROR
        })
}

async fn get_treasury<R: Repository>(State(service): State<Service<R>>) -> impl IntoResponse {
    service
        .get_treasury_account()
        .await
        .map(Treasury::from)
        .map_err(|e| {
            tracing::error!(e);

            StatusCode::INTERNAL_SERVER_ERROR
        })
}

fn expenses_router<R: Repository + 'static>(service: Service<R>) -> Router {
    Router::new()
        .route("/", get(list_expenses).post(add_expense))
        .with_state(service)
}

fn donations_router<R: Repository + 'static>(service: Service<R>) -> Router {
    Router::new()
        .route("/", get(list_donations).post(add_donation))
        .with_state(service)
}

pub fn router<R: Repository + 'static>(service: Service<R>) -> Router {
    Router::new()
        .route("/treasury", get(get_treasury))
        .with_state(service.clone())
        .nest("/donations", donations_router(service.clone()))
        .nest("/expenses", expenses_router(service))
}
