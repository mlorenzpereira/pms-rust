use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{
    extract::{Request, State},
    http::{header, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde_json::json;

pub const WINDOW: Duration = Duration::from_secs(60);

#[derive(Clone)]
pub struct Limiter {
    pub limit: u32,
    pub buckets: Arc<Mutex<HashMap<String, (u32, Instant)>>>,
}

async fn rate_limit(State(limiter): State<Limiter>, req: Request, next: Next) -> Response {
    let key = match req.headers().get("x-api-key").and_then(|v| v.to_str().ok()) {
        Some(k) => k.to_string(),
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": "missing api key" })),
            )
                .into_response()
        }
    };

    let now = Instant::now();
    // Decide while holding the lock; never hold it across `.await`.
    let decision: Result<u32, u64> = {
        let mut buckets = limiter.buckets.lock().unwrap();
        let entry = buckets.entry(key).or_insert((0, now));
        if now.duration_since(entry.1) >= WINDOW {
            *entry = (0, now);
        }
        if entry.0 < limiter.limit {
            entry.0 += 1;
            Ok(limiter.limit - entry.0)
        } else {
            let left = WINDOW - now.duration_since(entry.1);
            // Round up to whole seconds, at least 1.
            Err(((left.as_millis() as u64) + 999) / 1000)
        }
    };

    match decision {
        Ok(remaining) => {
            let mut res = next.run(req).await;
            res.headers_mut().insert(
                "x-ratelimit-remaining",
                HeaderValue::from_str(&remaining.to_string()).unwrap(),
            );
            res
        }
        Err(retry_after) => (
            StatusCode::TOO_MANY_REQUESTS,
            [(header::RETRY_AFTER, retry_after.to_string())],
            Json(json!({ "error": "rate limit exceeded", "retry_after": retry_after })),
        )
            .into_response(),
    }
}

async fn data() -> Json<serde_json::Value> {
    Json(json!({ "ok": true }))
}

async fn health() -> &'static str {
    "up"
}

pub fn app(limit: u32) -> Router {
    let limiter = Limiter {
        limit,
        buckets: Arc::new(Mutex::new(HashMap::new())),
    };
    Router::new()
        .route("/data", get(data))
        .route_layer(middleware::from_fn_with_state(limiter, rate_limit))
        .route("/health", get(health))
}
