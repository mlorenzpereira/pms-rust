use axum::{
    http::{Method, StatusCode},
    routing::{any, delete, get, post, put},
    Router,
};

async fn list() -> &'static str {
    "list"
}

async fn create() -> (StatusCode, &'static str) {
    (StatusCode::CREATED, "created")
}

async fn replace() -> &'static str {
    "replaced"
}

async fn remove() -> StatusCode {
    StatusCode::NO_CONTENT
}

async fn echo_method(method: Method) -> String {
    method.to_string()
}

pub fn app() -> Router {
    Router::new()
        .route(
            "/resource",
            get(list).post(create).put(replace).delete(remove),
        )
        .route("/echo-method", any(echo_method))
}
