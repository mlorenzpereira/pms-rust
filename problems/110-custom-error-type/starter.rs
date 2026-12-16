use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Item {
    pub id: u32,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct DivideInput {
    pub a: i64,
    pub b: i64,
}

#[derive(Debug, Serialize)]
pub struct Quotient {
    pub quotient: i64,
}

#[derive(Debug)]
pub enum AppError {
    NotFound(String),
    BadRequest(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        todo!()
    }
}

pub fn app() -> Router {
    todo!()
}
