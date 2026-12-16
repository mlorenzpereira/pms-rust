use axum::{extract::Path, http::StatusCode, routing::get, Json, Router};
use serde::Serialize;

#[derive(Serialize)]
struct Health {
    status: &'static str,
    #[serde(rename = "serviceName")]
    service_name: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    id: u32,
    name: String,
    price_cents: u32,
}

fn catalog() -> Vec<Item> {
    vec![
        Item { id: 1, name: "Notebook".to_string(), price_cents: 450 },
        Item { id: 2, name: "Pen".to_string(), price_cents: 120 },
    ]
}

async fn health() -> Json<Health> {
    Json(Health { status: "ok", service_name: "pms-axum" })
}

async fn list_items() -> Json<Vec<Item>> {
    Json(catalog())
}

async fn get_item(Path(id): Path<u32>) -> Result<Json<Item>, StatusCode> {
    catalog()
        .into_iter()
        .find(|item| item.id == id)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

pub fn app() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/items", get(list_items))
        .route("/items/{id}", get(get_item))
}
