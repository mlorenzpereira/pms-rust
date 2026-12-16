use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, PartialEq)]
pub struct Account {
    pub owner: String,
    pub balance: i64,
}

pub type SharedAccount = Rc<RefCell<Account>>;

pub fn new_account(owner: &str, balance: i64) -> SharedAccount {
    Rc::new(RefCell::new(Account {
        owner: owner.to_string(),
        balance,
    }))
}

pub fn balance(acc: &SharedAccount) -> i64 {
    acc.borrow().balance
}

pub fn share_count(acc: &SharedAccount) -> usize {
    Rc::strong_count(acc)
}

pub fn transfer(from: &SharedAccount, to: &SharedAccount, amount: i64) -> Result<(), String> {
    if Rc::ptr_eq(from, to) {
        return Err("cannot transfer to same account".to_string());
    }
    if amount <= 0 {
        return Err("amount must be positive".to_string());
    }
    let mut src = from.borrow_mut();
    if src.balance < amount {
        return Err(format!(
            "insufficient funds: have {}, need {}",
            src.balance, amount
        ));
    }
    src.balance -= amount;
    to.borrow_mut().balance += amount;
    Ok(())
}
