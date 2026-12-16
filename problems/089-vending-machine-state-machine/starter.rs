#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Product {
    Chips,
    Soda,
    Candy,
}

impl Product {
    pub fn price(&self) -> u32 {
        todo!()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Machine {
    Idle,
    Collecting { credit: u32 },
    Dispensing { product: Product, change: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VendError {
    InvalidCoin,
    NoMoney,
    InsufficientCredit,
    Busy,
}

impl Machine {
    pub fn insert_coin(self, cents: u32) -> Result<Machine, (Machine, VendError)> {
        todo!()
    }

    pub fn select(self, product: Product) -> Result<Machine, (Machine, VendError)> {
        todo!()
    }

    pub fn dispense(self) -> (Machine, Option<(Product, u32)>) {
        todo!()
    }

    pub fn refund(self) -> (Machine, u32) {
        todo!()
    }
}
