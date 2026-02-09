use std::collections::HashSet;

pub fn numbers() {
    let mut numbers = HashSet::from([1, 2, 2, 2, 3, 3, 3]);

    dbg!(&numbers.len());
    dbg!(&numbers.is_empty());
    dbg!(&numbers);
    dbg!(&numbers.contains(&2));

    numbers.remove(&2);
    dbg!(&numbers);

    let was_present = numbers.remove(&1);
    dbg!(was_present);

    let was_present = numbers.remove(&99);
    dbg!(was_present);

    numbers.clear();
    dbg!(&numbers);

    numbers.extend([1, 2, 2, 3, 3, 3]);
    dbg!(&numbers);

    let drained: Vec<i32> = numbers.drain().collect();
    dbg!(&drained, &numbers);
}

pub fn strings() {
    let mut users: HashSet<String> = HashSet::new();
    users.insert(String::from("Bob"));
    users.insert(String::from("Jane"));
    dbg!(users.contains("Bob"));
}

pub fn users() {
    let users = HashSet::from(["Bob", "James", "Sandra"]);

    for user in users {
        println!("Hello, {user}!");
    }
}

pub fn operations() {
    let hs1 = HashSet::from([1, 2, 3]);
    let hs2 = HashSet::from([2, 3, 4]);

    let result: HashSet<&i32> = hs1.union(&hs2).collect();
    dbg!(result);

    let result: HashSet<&i32> = hs1.intersection(&hs2).collect();
    dbg!(result);

    let result: HashSet<&i32> = hs1.difference(&hs2).collect();
    dbg!(result);

    let result: HashSet<&i32> = hs1.symmetric_difference(&hs2).collect();
    dbg!(result);
}
