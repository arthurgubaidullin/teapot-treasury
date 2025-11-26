use crate::donation::Donation;
use axum::{Json, response::IntoResponse};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct DonationList {
    list: Vec<Donation>,
}

impl From<Vec<rules::Donation>> for DonationList {
    fn from(donations: Vec<rules::Donation>) -> Self {
        Self {
            list: donations.into_iter().map(From::from).collect(),
        }
    }
}

impl IntoResponse for DonationList {
    fn into_response(self) -> axum::response::Response {
        Json(self).into_response()
    }
}
