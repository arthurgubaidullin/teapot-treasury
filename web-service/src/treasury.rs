use axum::{Json, response::IntoResponse};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Treasury {
    balance: i64,
}

impl From<rules::Account> for Treasury {
    fn from(account: rules::Account) -> Self {
        Self {
            balance: account.balance(),
        }
    }
}

impl IntoResponse for Treasury {
    fn into_response(self) -> axum::response::Response {
        Json(self).into_response()
    }
}
