use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde_json::json;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthUser {
    pub name: String,
    pub is_admin: bool,
}

#[derive(Debug)]
pub enum AuthError {
    MissingToken,
    InvalidToken,
}

pub fn app() -> Router {
    todo!()
}
