use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Clone)]
pub struct Link {
    pub code: String,
    pub url: String,
    pub hits: u64,
}

#[derive(Debug, Default)]
pub struct Store {
    pub codes_by_url: HashMap<String, String>,
    pub links: HashMap<String, Link>,
    pub next_id: u64,
}

#[derive(Clone, Default)]
pub struct AppState {
    pub store: Arc<Mutex<Store>>,
}

#[derive(Debug, Deserialize)]
pub struct ShortenRequest {
    pub url: String,
}

fn is_valid_url(url: &str) -> bool {
    (url.starts_with("http://") || url.starts_with("https://"))
        && url.bytes().all(|b| b.is_ascii_graphic())
}

async fn shorten(State(state): State<AppState>, Json(req): Json<ShortenRequest>) -> Response {
    if !is_valid_url(&req.url) {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": "invalid url" })),
        )
            .into_response();
    }
    let mut store = state.store.lock().unwrap();
    if let Some(code) = store.codes_by_url.get(&req.url).cloned() {
        return (StatusCode::OK, Json(json!({ "code": code, "url": req.url }))).into_response();
    }
    store.next_id += 1;
    let code = store.next_id.to_string();
    store.codes_by_url.insert(req.url.clone(), code.clone());
    store.links.insert(
        code.clone(),
        Link {
            code: code.clone(),
            url: req.url.clone(),
            hits: 0,
        },
    );
    (
        StatusCode::CREATED,
        Json(json!({ "code": code, "url": req.url })),
    )
        .into_response()
}

async fn follow(State(state): State<AppState>, Path(code): Path<String>) -> Response {
    let mut store = state.store.lock().unwrap();
    match store.links.get_mut(&code) {
        Some(link) => {
            link.hits += 1;
            Redirect::temporary(&link.url).into_response()
        }
        None => (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response(),
    }
}

async fn stats(State(state): State<AppState>, Path(code): Path<String>) -> Response {
    let store = state.store.lock().unwrap();
    match store.links.get(&code) {
        Some(l) => Json(json!({ "code": l.code, "url": l.url, "hits": l.hits })).into_response(),
        None => (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response(),
    }
}

pub fn app() -> Router {
    Router::new()
        .route("/shorten", post(shorten))
        .route("/stats/{code}", get(stats))
        .route("/{code}", get(follow))
        .with_state(AppState::default())
}
