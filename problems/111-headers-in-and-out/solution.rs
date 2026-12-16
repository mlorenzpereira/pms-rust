use axum::{
    http::{header, HeaderMap, HeaderName, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};

const API_KEY: &str = "secret123";

async fn whoami(headers: HeaderMap) -> impl IntoResponse {
    let agent = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("anonymous")
        .to_string();
    (
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
            (HeaderName::from_static("x-served-by"), "pms"),
        ],
        agent,
    )
}

async fn secure(headers: HeaderMap) -> Response {
    match headers.get("x-api-key").and_then(|v| v.to_str().ok()) {
        None => (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, "ApiKey")],
            "missing api key",
        )
            .into_response(),
        Some(key) if key != API_KEY => (StatusCode::FORBIDDEN, "invalid api key").into_response(),
        Some(_) => "welcome".into_response(),
    }
}

pub fn app() -> Router {
    Router::new()
        .route("/whoami", get(whoami))
        .route("/secure", get(secure))
}
