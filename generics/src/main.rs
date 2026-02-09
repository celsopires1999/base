use generics::functions;
use generics::structs;

fn main() {
    dbg!(functions::get_first(&vec![1, 2, 3]));
    dbg!(functions::get_first(&vec!['b', 'o', 'o', 'k']));

    dbg!(functions::largest(&vec![1, 2, 3]));
    dbg!(functions::largest(&vec!['b', 'o', 'o', 'k']));

    let p1 = structs::Point { x: 1, y: 2 };
    let p2 = structs::Point { x: 1.1, y: 2.1 };
    dbg!(&p1, &p2);
    dbg!(p1.coordinates(), p2.coordinates());

    let p1 = structs::EnhancedPoint { x: 1, y: 2.1 };
    let p2 = structs::EnhancedPoint { x: 1.1, y: 2 };
    dbg!(p1, p2);

    let p1 = structs::SmarterPoint { x: 1, y: 2.1 };
    let p2 = structs::SmarterPoint { x: 1.1, y: 2 };
    dbg!(p1, p2);
}
