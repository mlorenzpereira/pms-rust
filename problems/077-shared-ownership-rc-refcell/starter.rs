use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, PartialEq)]
pub struct Account {
    pub owner: String,
    pub balance: i64,
}

pub type SharedAccount = Rc<RefCell<Account>>;

pub fn new_account(owner: &str, balance: i64) -> SharedAccount {
    todo!()
}

pub fn balance(acc: &SharedAccount) -> i64 {
    todo!()
}

pub fn share_count(acc: &SharedAccount) -> usize {
    todo!()
}

pub fn transfer(from: &SharedAccount, to: &SharedAccount, amount: i64) -> Result<(), String> {
    todo!()
}
