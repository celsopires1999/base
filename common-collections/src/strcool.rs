pub fn show() {
    first_letter();
    chines();
    slices();
}

#[allow(dead_code)]
fn first_letter() {
    let name = String::from("Bob");
    let first_letter = name.chars().nth(0);
    dbg!(first_letter);
}

#[allow(dead_code)]
fn chines() {
    let greetings = String::from("你好");

    let bytes = greetings.as_bytes();
    dbg!(bytes);

    let unicode_scalars: Vec<char> = greetings.chars().collect();
    dbg!(unicode_scalars);

    print!("Bytes: ");
    for b in greetings.bytes() {
        print!("{:X} ", b); // Exibe em Hexadecimal
    }

    println!("\nCaracteres:");
    for (i, c) in greetings.chars().enumerate() {
        println!("{}: {}", i, c)
    }
}

#[allow(dead_code)]
fn slices() {
    let greetings = String::from("Hallã");
    dbg!(greetings.len());
    let s = &greetings[4..6];
    dbg!(s);

    println!("Iterando na string. Ela não é consumida");
    for c in greetings.chars() {
        dbg!(c);
    }
    dbg!(&greetings);
}
