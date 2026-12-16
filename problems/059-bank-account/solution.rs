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
        if amount == 0 {
            return Err(BankError::InvalidAmount);
        }
        self.balance += amount;
        Ok(())
    }

    pub fn withdraw(&mut self, amount: u64) -> Result<(), BankError> {
        if amount == 0 {
            return Err(BankError::InvalidAmount);
        }
        if amount > self.balance {
            return Err(BankError::InsufficientFunds {
                requested: amount,
                available: self.balance,
            });
        }
        self.balance -= amount;
        Ok(())
    }
}

pub fn transfer(from: &mut Account, to: &mut Account, amount: u64) -> Result<(), BankError> {
    from.withdraw(amount)?;
    to.deposit(amount)
}
