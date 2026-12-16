#[derive(Debug, PartialEq)]
pub enum BankError {
    InvalidAmount,
    InsufficientFunds { requested: u64, available: u64 },
}

pub struct Account {
    id: u32,
    balance: u64,
}

impl Account {
    pub fn new(id: u32) -> Self {
        Account { id, balance: 0 }
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn balance(&self) -> u64 {
        self.balance
    }

    pub fn deposit(&mut self, amount: u64) -> Result<(), BankError> {
        todo!()
    }

    pub fn withdraw(&mut self, amount: u64) -> Result<(), BankError> {
        todo!()
    }
}

pub fn transfer(from: &mut Account, to: &mut Account, amount: u64) -> Result<(), BankError> {
    todo!()
}
