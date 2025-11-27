use axum::{Json, response::IntoResponse};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Expense {
    id: Box<str>,
    amount: i64,
}

impl From<rules::Expense> for Expense {
    fn from(expense: rules::Expense) -> Self {
        Self {
            id: expense.id().into(),
            amount: expense.amount(),
        }
    }
}

impl IntoResponse for Expense {
    fn into_response(self) -> axum::response::Response {
        Json(self).into_response()
    }
}
