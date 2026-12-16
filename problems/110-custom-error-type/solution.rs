use axum::{
    extract::Path,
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
        let (status, message) = match self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
        };
        (status, Json(serde_json::json!({ "error": message }))).into_response()
    }
}

fn find_item(id: u32) -> Result<Item, AppError> {
    let items = [
        Item { id: 1, name: "apple".to_string() },
        Item { id: 2, name: "banana".to_string() },
    ];
    items
        .into_iter()
        .find(|item| item.id == id)
        .ok_or_else(|| AppError::NotFound(format!("item {id} not found")))
}

async fn get_item(Path(id): Path<u32>) -> Result<Json<Item>, AppError> {
    Ok(Json(find_item(id)?))
}

async fn divide(Json(input): Json<DivideInput>) -> Result<Json<Quotient>, AppError> {
    if input.b == 0 {
        return Err(AppError::BadRequest("division by zero".to_string()));
    }
    Ok(Json(Quotient {
        quotient: input.a / input.b,
    }))
}

pub fn app() -> Router {
    Router::new()
        .route("/items/{id}", get(get_item))
        .route("/divide", post(divide))
}
