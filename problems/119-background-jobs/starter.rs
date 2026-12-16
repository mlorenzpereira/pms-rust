use std::{
    collections::HashMap,
    sync::{atomic::AtomicU64, Arc, Mutex},
};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::mpsc;

#[derive(Debug, Clone, Deserialize)]
pub struct JobRequest {
    pub kind: String,
    #[serde(default)]
    pub n: Option<u64>,
    #[serde(default)]
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum JobState {
    Pending,
    Done(Value),
}

#[derive(Clone)]
pub struct AppState {
    pub tx: mpsc::Sender<(u64, JobRequest)>,
    pub jobs: Arc<Mutex<HashMap<u64, JobState>>>,
    pub next_id: Arc<AtomicU64>,
}

pub fn app() -> Router {
    todo!()
}
