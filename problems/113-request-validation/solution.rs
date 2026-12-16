use std::collections::BTreeMap;

use axum::{
    extract::rejection::JsonRejection,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct SignupInput {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct Created {
    pub username: String,
    pub email: String,
}

fn email_ok(email: &str) -> bool {
    match email.split_once('@') {
        Some((local, domain)) => {
            !local.is_empty()
                && !email.contains(' ')
                && !domain.contains('@')
                && domain.split('.').count() >= 2
                && domain.split('.').all(|part| !part.is_empty())
        }
        None => false,
    }
}

fn validate(input: &SignupInput) -> BTreeMap<&'static str, Vec<String>> {
    let mut errors: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    let username_ok = (3..=20).contains(&input.username.len())
        && input
            .username
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !username_ok {
        errors
            .entry("username")
            .or_default()
            .push("must be 3-20 letters, digits or underscores".to_string());
    }
    if !email_ok(&input.email) {
        errors
            .entry("email")
            .or_default()
            .push("must look like name@domain.tld".to_string());
    }
    if input.password.chars().count() < 8 {
        errors
            .entry("password")
            .or_default()
            .push("must be at least 8 characters".to_string());
    }
    errors
}

async fn signup(payload: Result<Json<SignupInput>, JsonRejection>) -> Response {
    let Json(input) = match payload {
        Ok(json) => json,
        Err(rejection) => {
            let body = serde_json::json!({ "errors": { "body": [rejection.body_text()] } });
            return (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response();
        }
    };
    let errors = validate(&input);
    if !errors.is_empty() {
        let body = serde_json::json!({ "errors": errors });
        return (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response();
    }
    (
        StatusCode::CREATED,
        Json(Created {
            username: input.username,
            email: input.email,
        }),
    )
        .into_response()
}

pub fn app() -> Router {
    Router::new().route("/signup", post(signup))
}
