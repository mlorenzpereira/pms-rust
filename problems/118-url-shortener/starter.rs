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

pub fn app() -> Router {
    todo!()
}
