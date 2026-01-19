fn main() {
    // let name = String::from("Celso Antero Pires");
    let name = String::from("José😂lito Carlos Oliveira");

    let fw = first_word(&name);

    println!("{}", fw);
    println!("{}", name);
}

fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}
