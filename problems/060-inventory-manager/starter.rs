use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub enum InventoryError {
    NotFound(String),
    InsufficientStock { item: String, requested: u32, available: u32 },
}

#[derive(Debug, Default)]
pub struct Inventory {
    items: HashMap<String, u32>,
}

impl Inventory {
    pub fn new() -> Self {
        Inventory { items: HashMap::new() }
    }

    pub fn add(&mut self, item: &str, qty: u32) {
        todo!()
    }

    pub fn remove(&mut self, item: &str, qty: u32) -> Result<u32, InventoryError> {
        todo!()
    }

    pub fn stock(&self, item: &str) -> Option<u32> {
        todo!()
    }

    pub fn total_items(&self) -> u32 {
        todo!()
    }
}
