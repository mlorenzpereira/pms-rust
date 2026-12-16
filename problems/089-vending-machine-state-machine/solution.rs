#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Product {
    Chips,
    Soda,
    Candy,
}

impl Product {
    pub fn price(&self) -> u32 {
        match self {
            Product::Chips => 150,
            Product::Soda => 125,
            Product::Candy => 100,
        }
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

const VALID_COINS: [u32; 4] = [5, 10, 25, 100];

impl Machine {
    pub fn insert_coin(self, cents: u32) -> Result<Machine, (Machine, VendError)> {
        if !VALID_COINS.contains(&cents) {
            return Err((self, VendError::InvalidCoin));
        }
        match self {
            Machine::Idle => Ok(Machine::Collecting { credit: cents }),
            Machine::Collecting { credit } => Ok(Machine::Collecting { credit: credit + cents }),
            other => Err((other, VendError::Busy)),
        }
    }

    pub fn select(self, product: Product) -> Result<Machine, (Machine, VendError)> {
        match self {
            Machine::Idle => Err((Machine::Idle, VendError::NoMoney)),
            Machine::Collecting { credit } => {
                let price = product.price();
                if credit < price {
                    Err((Machine::Collecting { credit }, VendError::InsufficientCredit))
                } else {
                    Ok(Machine::Dispensing { product, change: credit - price })
                }
            }
            other => Err((other, VendError::Busy)),
        }
    }

    pub fn dispense(self) -> (Machine, Option<(Product, u32)>) {
        match self {
            Machine::Dispensing { product, change } => (Machine::Idle, Some((product, change))),
            other => (other, None),
        }
    }

    pub fn refund(self) -> (Machine, u32) {
        match self {
            Machine::Collecting { credit } => (Machine::Idle, credit),
            other => (other, 0),
        }
    }
}
