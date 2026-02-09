use std::collections::HashMap;

pub fn brown() {
    let mut h: HashMap<char, Vec<usize>> = HashMap::new();
    for (i, c) in "hello!".chars().enumerate() {
        h.entry(c).or_insert(Vec::new()).push(i);
    }
    let mut sum = 0;
    for i in h.get(&'l').unwrap() {
        sum += *i;
    }
    println!("{}", sum);
}

pub fn bob() {
    let mut scores = HashMap::new();
    scores.insert(String::from("Bob"), 37);
    scores.insert(String::from("James"), 40);

    let score = scores.get("Bob").copied().unwrap_or(0);
    dbg!(score);

    for (k, v) in &scores {
        println!("{k}: {v}");
    }
}

pub fn ownership() {
    let name = String::from("Bob");
    let age = 27;

    let mut users: HashMap<String, i32> = HashMap::new();
    users.insert(name, age);
    dbg!(&users);
}

pub fn insert_when_new() {
    let mut items: HashMap<String, i32> = HashMap::new();
    items.insert(String::from("Cup"), 10);
    dbg!(&items);

    let cup = items.entry(String::from("Cup")).or_insert(25);
    dbg!(cup);
    dbg!(&items);

    let spoon = items.entry(String::from("Spoon")).or_insert(25);
    dbg!(spoon);
    dbg!(&items);
}

pub fn update() {
    let mut items: HashMap<String, i32> = HashMap::new();
    items.insert(String::from("Cup"), 10);
    dbg!(&items);

    items.insert(String::from("Cup"), 25);
    dbg!(&items);
}

pub fn word_counter() {
    let text = "Bob says: Bob said that bob said that bob didn't say anything.";

    let to_remove = ['.', ':', ',', '!', '?'];

    let mut map: HashMap<String, i32> = HashMap::new();

    for word in text.split_whitespace() {
        let clean_word: String = word
            .chars()
            .filter(|c| !to_remove.contains(c))
            .collect::<String>()
            .to_lowercase();

        if !clean_word.is_empty() {
            let count = map.entry(word.to_string()).or_insert(0);
            *count += 1;
        }
    }

    dbg!(map);
}
