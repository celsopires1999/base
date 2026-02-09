#[derive(Debug)]
pub struct Account {
    pub owner: String,
    pub balance: f64,
}

impl Account {
    pub fn new(onwer: &str) -> Self {
        Account { 
            owner: String::from(onwer),
            balance: 0.0,
        }
    }    
}