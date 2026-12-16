use std::sync::Arc;

use axum::{
    extract::{Query, State},
    http::StatusCode,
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

const MAX_PER_PAGE: u32 = 20;

fn product(id: u32, name: &str, category: &str, price: u32) -> Product {
    Product {
        id,
        name: name.to_string(),
        category: category.to_string(),
        price,
    }
}

fn seed() -> Vec<Product> {
    vec![
        product(1, "Keyboard", "electronics", 4500),
        product(2, "Mouse", "electronics", 1200),
        product(3, "Desk Lamp", "home", 800),
        product(4, "Notebook", "office", 150),
        product(5, "Pen Set", "office", 300),
        product(6, "Office Chair", "home", 6500),
        product(7, "Monitor", "electronics", 9900),
        product(8, "Stapler", "office", 250),
    ]
}

async fn list_products(
    State(state): State<AppState>,
    Query(params): Query<ListQuery>,
) -> Result<Json<Page<Product>>, StatusCode> {
    if params.page == 0 || params.per_page == 0 {
        return Err(StatusCode::BAD_REQUEST);
    }
    let per_page = params.per_page.min(MAX_PER_PAGE);

    let mut items: Vec<Product> = state
        .products
        .iter()
        .filter(|p| {
            params
                .q
                .as_ref()
                .map_or(true, |needle| p.name.to_lowercase().contains(&needle.to_lowercase()))
        })
        .filter(|p| params.category.as_ref().map_or(true, |c| &p.category == c))
        .cloned()
        .collect();

    match params.sort.as_deref() {
        None => {} // seed is already in id order
        Some("name") => items.sort_by(|a, b| a.name.cmp(&b.name)),
        Some("-name") => items.sort_by(|a, b| b.name.cmp(&a.name)),
        Some("price") => items.sort_by_key(|p| p.price),
        Some("-price") => items.sort_by(|a, b| b.price.cmp(&a.price)),
        Some(_) => return Err(StatusCode::BAD_REQUEST),
    }

    let total = items.len();
    let start = ((params.page - 1) as usize).saturating_mul(per_page as usize);
    let page_items: Vec<Product> = items
        .into_iter()
        .skip(start)
        .take(per_page as usize)
        .collect();

    Ok(Json(Page {
        page: params.page,
        per_page,
        total,
        items: page_items,
    }))
}

pub fn app() -> Router {
    let state = AppState {
        products: Arc::new(seed()),
    };
    Router::new()
        .route("/products", get(list_products))
        .with_state(state)
}
