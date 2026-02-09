use crate::bank::accounts::Account;

pub fn deposit(acc: &mut Account, amount: f64) {
    acc.balance += amount;
    println!(
        "[TRANSACTION] Deposited ${}. New balance: ${}",
        amount, acc.balance
    )
}

pub fn withdraw(acc: &mut Account, amount: f64) {
    if amount > acc.balance {
        println!(
            "[TRANSACTION] ERROR: Insufficient funds for ${} withdrawal.",
            amount
        );
        return;
    }

    acc.balance -= amount;

    println!(
        "[TRANSACTION] Withdrew ${}. New balance: ${}",
        amount, acc.balance
    )
}
