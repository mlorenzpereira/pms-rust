use std::sync::Arc;

use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct Product {
    pub id: u32,
    pub name: String,
    pub category: String,
    pub price: u32,
}

#[derive(Debug, Serialize)]
pub struct Page<T> {
    pub page: u32,
    pub per_page: u32,
    pub total: usize,
    pub items: Vec<T>,
}

#[derive(Clone)]
pub struct AppState {
    pub products: Arc<Vec<Product>>,
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_per_page")]
    pub per_page: u32,
    pub q: Option<String>,
    pub category: Option<String>,
    pub sort: Option<String>,
}

fn default_page() -> u32 {
    1
}

fn default_per_page() -> u32 {
    5
}

pub fn app() -> Router {
    todo!()
}
