mod bank;

fn main() {
    let mut acc = bank::accounts::Account::new("Bob");
    println!("[ACCOUNT] Created: {:?}", acc);

    bank::transactions::deposit(&mut acc, 150.00);
    bank::transactions::withdraw(&mut acc, 20.00);

    println!("[ACCOUNT] Final state: {:?}", acc);

    bank::announce("Maintenance at 01:30pm!");

}
