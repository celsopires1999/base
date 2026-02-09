struct ImportantExcerpt<'a> {
    part: &'a str,
}

fn longest<'a>(x: &'a str, y: &'a str, user: &str) -> &'a str {
    println!("{}", user);
    if x.len() > y.len() { x } else { y }
}

fn first_word_bytes(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

fn first_word_chars(s: &str) -> &str {
    match s.find(" ") {
        Some(index) => &s[..index],
        None => s,
    }
}

pub fn uc1() {
    let s1 = "string 1";
    let s2 = "string 22";

    dbg!(longest(s1, s2, "celso"));
}

pub fn uc2() {
    let novel = String::from("Call me Ishmael. Some year ago...");
    let first_sentence = novel.split(".").next().unwrap();

    let i = ImportantExcerpt {
        part: first_sentence,
    };

    println!("Excerpt: {}", i.part);
}

pub fn uc3() {
    let text = String::from("hello world");
    let word = first_word_bytes(&text);
    println!("First word bytes: {}", word);

    let text = String::from("hello world");
    let word = first_word_chars(&text);
    println!("First word chars: {}", word);
}
