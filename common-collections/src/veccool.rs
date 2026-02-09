#[derive(Debug)]
pub enum Values {
    Int(i32),
    Float(f64),
    String(String),
}

pub fn show() {
    let mut values = vec![
        Values::Int(32),
        Values::Float(3.14),
        Values::String("Bob".into()),
    ];

    values.push(Values::String("Sandra".into()));

    for v in &values {
        match v {
            Values::Int(v) => println!("int value is {}", v),
            Values::Float(v) => println!("float value is {}", v),
            Values::String(v) => println!("string value is {}", v),
        }
    }
}
