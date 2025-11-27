use crate::expense::Expense;
use axum::{Json, response::IntoResponse};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ExpenseList {
    list: Vec<Expense>,
}

impl From<Vec<rules::Expense>> for ExpenseList {
    fn from(expenses: Vec<rules::Expense>) -> Self {
        Self {
            list: expenses.into_iter().map(From::from).collect(),
        }
    }
}

impl IntoResponse for ExpenseList {
    fn into_response(self) -> axum::response::Response {
        Json(self).into_response()
    }
}
