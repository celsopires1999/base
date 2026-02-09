use super::accounts::Account;
use thiserror::Error as ThisError;

#[derive(ThisError, Debug)]
pub enum TransactionError {
    #[error(
        "[TRANSACTION] ERROR: Insufficient funds: Tried to withdraw ${0:.2} from Account {1} with balance ${2:.2}."
    )]
    InsufficientFunds(f64, u32, f64),
    #[error("[TRANSACTION] ERROR: amount of ${0:.2} is invalid")]
    InvalidAmount(f64),
}

pub struct Transaction;

impl Transaction {
    pub fn deposit(account: &mut Account, amount: f64) -> Result<(), TransactionError> {
        if amount < 0.0 {
            return Err(TransactionError::InvalidAmount(amount));
        }

        account.credit(amount);
        println!(
            "Deposited ${:.2} into Account {}. New balance: #{:.2}",
            amount,
            account.account_number(),
            account.balance()
        );

        Ok(())
    }

    pub fn withdraw(account: &mut Account, amount: f64) -> Result<(), TransactionError> {
        if amount < 0.0 {
            return Err(TransactionError::InvalidAmount(amount));
        }

        if !account.has_funds(amount) {
            return Err(TransactionError::InsufficientFunds(
                amount,
                account.account_number(),
                account.balance(),
            ));
        }

        account.debit(amount);

        println!(
            "Withdraw ${:.2} from Account {}. New balance ${:.2}",
            amount,
            account.account_number(),
            account.balance()
        );

        Ok(())
    }

    pub fn transfer(
        from: &mut Account,
        to: &mut Account,
        amount: f64,
    ) -> Result<(), TransactionError> {
        if !from.has_funds(amount) {
            return Err(TransactionError::InsufficientFunds(
                amount,
                from.account_number(),
                from.balance(),
            ));
        }

        from.debit(amount);
        to.credit(amount);

        println!(
            "Transferred ${:.2} from Account {} to Account {}.",
            amount,
            from.account_number(),
            to.account_number()
        );

        Ok(())
    }
}
