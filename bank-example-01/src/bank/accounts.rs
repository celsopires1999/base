#[derive(Debug)]
pub struct Account {
    pub owner: String,
    pub balance: f64,
}

impl Account {
    pub fn new(owner: &str) -> Self {
        Account {
            owner: String::from(owner),
            balance: 0.0,
        }
    }

    pub fn balance(&self) -> f64 {
        self.balance
    }
}
