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
        if qty == 0 {
            return;
        }
        *self.items.entry(item.to_string()).or_insert(0) += qty;
    }

    pub fn remove(&mut self, item: &str, qty: u32) -> Result<u32, InventoryError> {
        let available = match self.items.get(item) {
            Some(&n) => n,
            None => return Err(InventoryError::NotFound(item.to_string())),
        };
        if qty > available {
            return Err(InventoryError::InsufficientStock {
                item: item.to_string(),
                requested: qty,
                available,
            });
        }
        let remaining = available - qty;
        if remaining == 0 {
            self.items.remove(item);
        } else {
            self.items.insert(item.to_string(), remaining);
        }
        Ok(remaining)
    }

    pub fn stock(&self, item: &str) -> Option<u32> {
        self.items.get(item).copied()
    }

    pub fn total_items(&self) -> u32 {
        self.items.values().sum()
    }
}
