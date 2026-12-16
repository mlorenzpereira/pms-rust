use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};

use axum::{
    extract::State,
    routing::{get, post},
    Router,
};

#[derive(Clone)]
pub struct AppState {
    pub visits: Arc<AtomicU64>,
}

async fn visit(State(state): State<AppState>) -> String {
    let now = state.visits.fetch_add(1, Ordering::SeqCst) + 1;
    now.to_string()
}

async fn count(State(state): State<AppState>) -> String {
    state.visits.load(Ordering::SeqCst).to_string()
}

pub fn app() -> Router {
    let state = AppState {
        visits: Arc::new(AtomicU64::new(0)),
    };
    Router::new()
        .route("/visit", post(visit))
        .route("/count", get(count))
        .with_state(state)
}
