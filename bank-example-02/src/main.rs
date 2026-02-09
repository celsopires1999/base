use bank_example_02::banking as bank;

fn handle_transaction<F, E>(mut f: F)
where
    F: FnMut() -> Result<(), E>,
    E: std::fmt::Display,
{
    if let Err(e) = f() {
        println!("{e}");
    }
}

fn main() {
    let mut james = bank::Account::open_account(1001);
    let mut bob = bank::Account::open_account(1002);

    handle_transaction(|| bank::Transaction::deposit(&mut james, 200.0));
    handle_transaction(|| bank::Transaction::withdraw(&mut james, 20.0));
    handle_transaction(|| bank::Transaction::transfer(&mut james, &mut bob, 100.0));
    handle_transaction(|| bank::Transaction::transfer(&mut james, &mut bob, 100.0));
    let _ =
        bank::Transaction::transfer(&mut james, &mut bob, 100.0).inspect_err(|e| println!("{e}"));
}
