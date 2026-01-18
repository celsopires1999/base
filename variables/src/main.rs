#![allow(unused)]

fn main() {
    float();
    decimal();
}

fn float() {
    use std::f32;

    let a: f32 = 1.01;
    let b: f32 = 1.01;
    let c: f32 = 1.01;
    let sum = a + b + c;
    println!("Soma: {:.20}", sum); 
    println!("Total é igual a 3.03? {}", sum == 3.03);
}

fn decimal() {
    use rust_decimal::Decimal;
    
    let a: Decimal = "1.01".parse().unwrap();
    let b: Decimal = "1.01".parse().unwrap();
    let c: Decimal = "1.01".parse().unwrap();
    let result: Decimal = "3.03".parse().unwrap();
    let sum = a + b + c;
    println!("Soma decimal: {}", sum);
    println!("Total é igual a 3.03? {}", sum == result);
}
