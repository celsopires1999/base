use crate::bank::accounts::Account;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TransactionError {
    #[error("[TRANSACTION] ERROR: amount is greather than balance")]
    InsufficientFunds,
    #[error("[TRANSACTION] ERROR: amount of ${0} is invalid")]
    InvalidAmount(f64),
}

pub struct Transaction;

impl Transaction {
    pub fn deposit(acc: &mut Account, amount: f64) {
        acc.balance += amount;
        println!(
            "[TRANSACTION] Deposited ${}. New balance: ${}",
            amount,
            acc.balance()
        )
    }

    pub fn withdraw(acc: &mut Account, amount: f64) -> Result<String, TransactionError> {
        if amount <= 0.0 {
            return Err(TransactionError::InvalidAmount(amount));
        }

        if amount > acc.balance() {
            return Err(TransactionError::InsufficientFunds);
        }

        acc.balance -= amount;

        Ok(String::from(format!(
            "[TRANSACTION] Withdrew ${}. New balance: ${}",
            amount,
            acc.balance()
        )))
    }
}
