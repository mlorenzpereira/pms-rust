use axum::{routing::post, Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct SumRequest {
    numbers: Vec<i64>,
}

#[derive(Serialize)]
struct SumResponse {
    sum: i64,
    count: usize,
}

#[derive(Deserialize)]
struct Greeting {
    name: String,
}

#[derive(Serialize)]
struct Message {
    message: String,
}

async fn sum(Json(req): Json<SumRequest>) -> Json<SumResponse> {
    let total: i64 = req.numbers.iter().sum();
    Json(SumResponse { sum: total, count: req.numbers.len() })
}

async fn greet(Json(body): Json<Greeting>) -> Json<Message> {
    Json(Message { message: format!("Hello, {}!", body.name) })
}

pub fn app() -> Router {
    Router::new()
        .route("/sum", post(sum))
        .route("/greet", post(greet))
}
