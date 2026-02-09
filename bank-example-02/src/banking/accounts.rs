type AccountNumber = u32;
type Balance = f64;
type Amount = f64;



#[derive(Debug)]
pub struct Account {
    account_number: AccountNumber,
    balance: Balance,
}

impl Account {
    pub fn open_account(id: u32) -> Account {
        println!("Account {} opened!", id);
        Account {
            account_number: id,
            balance: 0.0,
        }
    }

    pub fn account_number(&self) -> AccountNumber {
        self.account_number
    }

    pub fn balance(&self) -> Balance {
        self.balance
    }

    pub fn debit(&mut self, amount: Amount) {
        self.balance -= amount;
    }

    pub fn credit(&mut self, amount: Amount) {
        self.balance += amount;
    }

    pub fn has_funds(&self, amount: Amount) -> bool {
        !(self.balance < amount)
    }

    #[allow(dead_code)]
    fn close_account(&mut self) {
        println!("Account {} closed.", self.account_number);
        self.balance = 0.0;
    }
}
