use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Account {
    pub id: String,
    pub owner: String,
    pub balance: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Transfer {
    pub transfer_id: String,
    pub from: String,
    pub to: String,
    pub amount: i64,
    pub from_balance: i64,
    pub to_balance: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateAccount {
    pub id: String,
    pub owner: String,
    pub balance: i64,
}

#[derive(Debug, Deserialize)]
pub struct TransferRequest {
    pub transfer_id: String,
    pub from: String,
    pub to: String,
    pub amount: i64,
}

#[derive(Debug, Default)]
pub struct Bank {
    pub accounts: HashMap<String, Account>,
    /// Every successful transfer, keyed by its `transfer_id` (idempotency).
    pub transfers: HashMap<String, Transfer>,
}

pub type SharedBank = Arc<RwLock<Bank>>;

#[derive(Debug, PartialEq)]
pub enum AppError {
    NotFound(String),
    Conflict(String),
    Validation(String),
}

pub fn app() -> Router {
    todo!()
}
