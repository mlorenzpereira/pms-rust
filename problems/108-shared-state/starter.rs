use std::sync::{atomic::AtomicU64, Arc};

use axum::{
    extract::State,
    routing::{get, post},
    Router,
};

#[derive(Clone)]
pub struct AppState {
    pub visits: Arc<AtomicU64>,
}

pub fn app() -> Router {
    todo!()
}
