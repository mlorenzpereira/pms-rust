use axum::{extract::Path, routing::get, Router};

async fn show_user(Path(id): Path<u32>) -> String {
    format!("user {id}")
}

async fn show_user_post(Path((id, post_id)): Path<(u32, u32)>) -> String {
    format!("user {id} post {post_id}")
}

async fn add(Path((a, b)): Path<(i64, i64)>) -> String {
    (a + b).to_string()
}

pub fn app() -> Router {
    Router::new()
        .route("/users/{id}", get(show_user))
        .route("/users/{id}/posts/{post_id}", get(show_user_post))
        .route("/add/{a}/{b}", get(add))
}
