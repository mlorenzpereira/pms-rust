use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Instant,
};

use axum::{
    extract::Request,
    http::{HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};

static REQUEST_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Adds `x-request-id` (echoed or generated) and `x-response-time` to every response.
async fn add_headers(req: Request, next: Next) -> Response {
    let start = Instant::now();
    let request_id = match req.headers().get("x-request-id").cloned() {
        Some(v) => v,
        None => {
            let n = REQUEST_COUNTER.fetch_add(1, Ordering::Relaxed);
            HeaderValue::from_str(&format!("req-{n}")).unwrap()
        }
    };
    let mut res = next.run(req).await;
    res.headers_mut().insert("x-request-id", request_id);
    let ms = start.elapsed().as_millis();
    res.headers_mut().insert(
        "x-response-time",
        HeaderValue::from_str(&format!("{ms}ms")).unwrap(),
    );
    res
}

/// Short-circuits with 401 unless `x-api-key: letmein` is present.
async fn require_key(req: Request, next: Next) -> Response {
    let ok = req
        .headers()
        .get("x-api-key")
        .map(|v| v == "letmein")
        .unwrap_or(false);
    if ok {
        next.run(req).await
    } else {
        (StatusCode::UNAUTHORIZED, "unauthorized").into_response()
    }
}

async fn public() -> &'static str {
    "public"
}

async fn secret() -> &'static str {
    "top secret"
}

pub fn app() -> Router {
    Router::new()
        .route("/secret", get(secret))
        .route_layer(middleware::from_fn(require_key))
        .route("/public", get(public))
        .layer(middleware::from_fn(add_headers))
}
