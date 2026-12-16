use std::{
    collections::HashMap,
    sync::{atomic::{AtomicU64, Ordering}, Arc, Mutex},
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

const MAX_N: u64 = 1_000_000;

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

fn validate(req: &JobRequest) -> Result<(), String> {
    match req.kind.as_str() {
        "sum" => match req.n {
            Some(n) if n <= MAX_N => Ok(()),
            Some(_) => Err(format!("n must be <= {MAX_N}")),
            None => Err("sum needs n".into()),
        },
        "reverse" => {
            if req.text.is_some() {
                Ok(())
            } else {
                Err("reverse needs text".into())
            }
        }
        other => Err(format!("unknown kind: {other}")),
    }
}

fn run(req: &JobRequest) -> Value {
    match req.kind.as_str() {
        "sum" => {
            let n = req.n.unwrap_or(0);
            let total: u64 = (1..=n).sum();
            Value::from(total)
        }
        _ => {
            let text = req.text.clone().unwrap_or_default();
            Value::from(text.chars().rev().collect::<String>())
        }
    }
}

/// Background worker: drains the queue and records results.
async fn worker(mut rx: mpsc::Receiver<(u64, JobRequest)>, jobs: Arc<Mutex<HashMap<u64, JobState>>>) {
    while let Some((id, req)) = rx.recv().await {
        let result = run(&req);
        jobs.lock().unwrap().insert(id, JobState::Done(result));
    }
}

async fn create_job(State(state): State<AppState>, Json(req): Json<JobRequest>) -> Response {
    if let Err(msg) = validate(&req) {
        return (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "error": msg }))).into_response();
    }
    let id = state.next_id.fetch_add(1, Ordering::SeqCst) + 1;
    state.jobs.lock().unwrap().insert(id, JobState::Pending);
    if state.tx.send((id, req)).await.is_err() {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "worker stopped" })),
        )
            .into_response();
    }
    (
        StatusCode::ACCEPTED,
        Json(json!({ "id": id, "status": "pending" })),
    )
        .into_response()
}

async fn get_job(State(state): State<AppState>, Path(id): Path<u64>) -> Response {
    let jobs = state.jobs.lock().unwrap();
    match jobs.get(&id) {
        Some(JobState::Pending) => Json(json!({ "id": id, "status": "pending" })).into_response(),
        Some(JobState::Done(v)) => {
            Json(json!({ "id": id, "status": "done", "result": v })).into_response()
        }
        None => (StatusCode::NOT_FOUND, Json(json!({ "error": "job not found" }))).into_response(),
    }
}

pub fn app() -> Router {
    let (tx, rx) = mpsc::channel::<(u64, JobRequest)>(100);
    let jobs = Arc::new(Mutex::new(HashMap::new()));
    tokio::spawn(worker(rx, jobs.clone()));
    let state = AppState {
        tx,
        jobs,
        next_id: Arc::new(AtomicU64::new(0)),
    };
    Router::new()
        .route("/jobs", post(create_job))
        .route("/jobs/{id}", get(get_job))
        .with_state(state)
}
