use axum::{extract::Query, routing::get, Router};
use serde::Deserialize;

#[derive(Deserialize)]
struct GreetParams {
    name: Option<String>,
    #[serde(default)]
    excited: bool,
}

#[derive(Deserialize)]
struct SearchParams {
    q: String,
    #[serde(default = "default_page")]
    page: u32,
}

fn default_page() -> u32 {
    1
}

async fn greet(Query(params): Query<GreetParams>) -> String {
    let name = params.name.unwrap_or_else(|| "stranger".to_string());
    let punct = if params.excited { "!" } else { "." };
    format!("Hello, {name}{punct}")
}

async fn search(Query(params): Query<SearchParams>) -> String {
    format!("q={} page={}", params.q, params.page)
}

pub fn app() -> Router {
    Router::new()
        .route("/greet", get(greet))
        .route("/search", get(search))
}
