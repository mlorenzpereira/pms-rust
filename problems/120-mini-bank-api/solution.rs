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
use serde_json::json;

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

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            AppError::NotFound(m) => (StatusCode::NOT_FOUND, m),
            AppError::Conflict(m) => (StatusCode::CONFLICT, m),
            AppError::Validation(m) => (StatusCode::UNPROCESSABLE_ENTITY, m),
        };
        (status, Json(json!({ "error": msg }))).into_response()
    }
}

async fn create_account(
    State(shared): State<SharedBank>,
    Json(req): Json<CreateAccount>,
) -> Result<(StatusCode, Json<Account>), AppError> {
    if req.id.trim().is_empty() || req.owner.trim().is_empty() {
        return Err(AppError::Validation("id and owner are required".into()));
    }
    if req.balance < 0 {
        return Err(AppError::Validation("balance must be >= 0".into()));
    }
    let mut bank = shared.write().unwrap();
    if bank.accounts.contains_key(&req.id) {
        return Err(AppError::Conflict(format!("account {} exists", req.id)));
    }
    let acc = Account {
        id: req.id.clone(),
        owner: req.owner,
        balance: req.balance,
    };
    bank.accounts.insert(req.id, acc.clone());
    Ok((StatusCode::CREATED, Json(acc)))
}

async fn get_account(
    State(shared): State<SharedBank>,
    Path(id): Path<String>,
) -> Result<Json<Account>, AppError> {
    let bank = shared.read().unwrap();
    bank.accounts
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or_else(|| AppError::NotFound(format!("account {id} not found")))
}

async fn transfer(
    State(shared): State<SharedBank>,
    Json(req): Json<TransferRequest>,
) -> Result<Response, AppError> {
    if req.transfer_id.trim().is_empty() {
        return Err(AppError::Validation("transfer_id is required".into()));
    }
    if req.amount <= 0 {
        return Err(AppError::Validation("amount must be positive".into()));
    }
    if req.from == req.to {
        return Err(AppError::Validation("from and to must differ".into()));
    }

    // One write lock for the whole check-and-move: the transfer is atomic.
    let mut bank = shared.write().unwrap();

    if let Some(prev) = bank.transfers.get(&req.transfer_id) {
        if prev.from == req.from && prev.to == req.to && prev.amount == req.amount {
            return Ok((StatusCode::OK, Json(prev.clone())).into_response());
        }
        return Err(AppError::Conflict(format!(
            "transfer {} already used with different details",
            req.transfer_id
        )));
    }

    let from_balance = bank
        .accounts
        .get(&req.from)
        .map(|a| a.balance)
        .ok_or_else(|| AppError::NotFound(format!("account {} not found", req.from)))?;
    let to_balance = bank
        .accounts
        .get(&req.to)
        .map(|a| a.balance)
        .ok_or_else(|| AppError::NotFound(format!("account {} not found", req.to)))?;
    if from_balance < req.amount {
        return Err(AppError::Conflict("insufficient funds".into()));
    }

    let new_from = from_balance - req.amount;
    let new_to = to_balance + req.amount;
    bank.accounts.get_mut(&req.from).unwrap().balance = new_from;
    bank.accounts.get_mut(&req.to).unwrap().balance = new_to;

    let t = Transfer {
        transfer_id: req.transfer_id.clone(),
        from: req.from,
        to: req.to,
        amount: req.amount,
        from_balance: new_from,
        to_balance: new_to,
    };
    bank.transfers.insert(req.transfer_id, t.clone());
    Ok((StatusCode::CREATED, Json(t)).into_response())
}

pub fn app() -> Router {
    let bank: SharedBank = Arc::new(RwLock::new(Bank::default()));
    Router::new()
        .route("/accounts", post(create_account))
        .route("/accounts/{id}", get(get_account))
        .route("/transfers", post(transfer))
        .with_state(bank)
}
