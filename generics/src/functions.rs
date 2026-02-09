pub fn get_first<T>(list: &[T]) -> &T {
    &list[0]
}

pub fn largest<T: PartialOrd>(list: &[T]) -> Option<&T> {
    if list.is_empty() {
        return None
    }

    let mut largest = &list[0];

    for item in list.iter() {
        if item > largest {
            largest = item
        }
    }

    Some(largest)
}