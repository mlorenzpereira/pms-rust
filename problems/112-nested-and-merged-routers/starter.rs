use axum::{routing::get, Json, Router};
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

pub fn health_router() -> Router {
    todo!()
}

pub fn users_router() -> Router {
    todo!()
}

pub fn posts_router() -> Router {
    todo!()
}

pub fn api_v1() -> Router {
    todo!()
}

pub fn app() -> Router {
    todo!()
}
