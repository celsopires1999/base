fn get_or_default(arg: &Option<String>) -> String {
    match arg {
        None => String::new(),
        Some(s) => s.clone()
    }
}

fn main() {
    let arg = Some("Teste Teste".into());
    // println!("{}", get_or_default(&arg));
    // get_or_default(&arg);

    // let arg = None;
    println!("{}", get_or_default(&arg));

    println!("{:?}", arg);
}
