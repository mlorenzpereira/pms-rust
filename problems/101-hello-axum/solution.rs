use axum::{routing::get, Router};

async fn root() -> &'static str {
    "Hello, Axum!"
}

async fn about() -> &'static str {
    "SNSoft Rust Playground axum track"
}

pub fn app() -> Router {
    Router::new().route("/", get(root)).route("/about", get(about))
}
