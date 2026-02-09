mod bank;
use bank::*;

fn handle_withdraw(acc: &mut Account, amount: f64) {
    match Transaction::withdraw(acc, amount) {
        Ok(m) => println!("{m}"),
        Err(e) => println!("{e}"),
    }
}

fn main() {
    let mut acc = Account::new("Bob");
    println!(
        "[ACCOUNT] Created: Account owner: {}, balance: {}",
        acc.owner,
        acc.balance()
    );

    Transaction::deposit(&mut acc, 150.00);

    handle_withdraw(&mut acc, 110.00);
    handle_withdraw(&mut acc, 110.00);
    handle_withdraw(&mut acc, -110.00);

    println!("[ACCOUNT] Final state: {:?}", acc);

    announce("Maintenance at 01:30pm!");
}
