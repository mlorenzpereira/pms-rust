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

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let msg = match self {
            AuthError::MissingToken => "missing or malformed token",
            AuthError::InvalidToken => "invalid token",
        };
        (StatusCode::UNAUTHORIZED, Json(json!({ "error": msg }))).into_response()
    }
}

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AuthError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let value = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or(AuthError::MissingToken)?;
        let token = value
            .strip_prefix("Bearer ")
            .ok_or(AuthError::MissingToken)?;
        match token {
            "tok-alice" => Ok(AuthUser {
                name: "alice".into(),
                is_admin: false,
            }),
            "tok-root" => Ok(AuthUser {
                name: "root".into(),
                is_admin: true,
            }),
            _ => Err(AuthError::InvalidToken),
        }
    }
}

async fn me(user: AuthUser) -> Json<serde_json::Value> {
    let role = if user.is_admin { "admin" } else { "user" };
    Json(json!({ "name": user.name, "role": role }))
}

async fn admin(user: AuthUser) -> Response {
    if !user.is_admin {
        return (StatusCode::FORBIDDEN, Json(json!({ "error": "forbidden" }))).into_response();
    }
    Json(json!({ "message": format!("welcome, {}", user.name) })).into_response()
}

pub fn app() -> Router {
    Router::new()
        .route("/me", get(me))
        .route("/admin", get(admin))
}
