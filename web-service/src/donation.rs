use axum::{Json, response::IntoResponse};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Donation {
    id: Box<str>,
    from_person: Box<str>,
    amount: i64,
}

impl From<rules::Donation> for Donation {
    fn from(donation: rules::Donation) -> Self {
        Self {
            id: donation.id().into(),
            from_person: donation.from().name().into(),
            amount: donation.amount(),
        }
    }
}

impl IntoResponse for Donation {
    fn into_response(self) -> axum::response::Response {
        Json(self).into_response()
    }
}
