use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{
    extract::{Request, State},
    middleware::{self, Next},
    response::Response,
    routing::get,
    Json, Router,
};

pub const WINDOW: Duration = Duration::from_secs(60);

/// Shared limiter state: per API key, `(count_in_window, window_start)`.
#[derive(Clone)]
pub struct Limiter {
    pub limit: u32,
    pub buckets: Arc<Mutex<HashMap<String, (u32, Instant)>>>,
}

pub fn app(limit: u32) -> Router {
    todo!()
}
