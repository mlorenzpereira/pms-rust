use axum::{extract::Path, http::StatusCode, routing::get, Json, Router};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct User {
    pub id: u32,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Post {
    pub id: u32,
    pub title: String,
}

fn all_users() -> Vec<User> {
    vec![
        User { id: 1, name: "Ada".to_string() },
        User { id: 2, name: "Linus".to_string() },
    ]
}

fn all_posts() -> Vec<Post> {
    vec![
        Post { id: 1, title: "Hello".to_string() },
        Post { id: 2, title: "Ownership".to_string() },
    ]
}

async fn health() -> &'static str {
    "ok"
}

async fn list_users() -> Json<Vec<User>> {
    Json(all_users())
}

async fn get_user(Path(id): Path<u32>) -> Result<Json<User>, StatusCode> {
    all_users()
        .into_iter()
        .find(|u| u.id == id)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn list_posts() -> Json<Vec<Post>> {
    Json(all_posts())
}

pub fn health_router() -> Router {
    Router::new().route("/health", get(health))
}

pub fn users_router() -> Router {
    Router::new()
        .route("/users", get(list_users))
        .route("/users/{id}", get(get_user))
}

pub fn posts_router() -> Router {
    Router::new().route("/posts", get(list_posts))
}

pub fn api_v1() -> Router {
    users_router().merge(posts_router())
}

pub fn app() -> Router {
    health_router().nest("/api/v1", api_v1())
}
