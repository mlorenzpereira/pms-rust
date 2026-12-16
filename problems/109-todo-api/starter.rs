use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use axum::{routing::get, Router};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Todo {
    pub id: u64,
    pub title: String,
    pub done: bool,
}

#[derive(Debug, Deserialize)]
pub struct TodoInput {
    pub title: String,
    #[serde(default)]
    pub done: bool,
}

#[derive(Default)]
pub struct Store {
    pub next_id: u64,
    pub todos: HashMap<u64, Todo>,
}

pub type Db = Arc<Mutex<Store>>;

pub fn app() -> Router {
    todo!()
}
