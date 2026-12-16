use axum::{
    extract::Path,
    http::{StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};

async fn teapot() -> (StatusCode, &'static str) {
    (StatusCode::IM_A_TEAPOT, "I'm a teapot")
}

async fn created() -> (StatusCode, &'static str) {
    (StatusCode::CREATED, "created")
}

async fn empty() -> StatusCode {
    StatusCode::NO_CONTENT
}

async fn set_status(Path(code): Path<u16>) -> Response {
    match StatusCode::from_u16(code) {
        Ok(status) => (status, format!("status {code}")).into_response(),
        Err(_) => (StatusCode::BAD_REQUEST, "invalid status code").into_response(),
    }
}

async fn not_found(uri: Uri) -> (StatusCode, String) {
    (StatusCode::NOT_FOUND, format!("no such page: {}", uri.path()))
}

pub fn app() -> Router {
    Router::new()
        .route("/teapot", get(teapot))
        .route("/created", get(created))
        .route("/empty", get(empty))
        .route("/status/{code}", get(set_status))
        .fallback(not_found)
}
