use my_macros::Identifier;

trait Identify {
    fn type_name(&self) -> &'static str;
    fn friendly_type_name(&self) -> &'static str;
}

#[derive(Identifier)]
#[friendly_name("foo type :)")]
struct FooType;

#[derive(Identifier)]
#[friendly_name("bart type :D")]
struct BarType;

// impl Identify for FooType {
//     fn type_name(&self) -> &'static str {
//         "FooType"
//     }
// }

// impl Identify for BarType {
//     fn type_name(&self) -> &'static str {
//         "BarType"
//     }
// }

fn main() {
    let my_foo = FooType;
    let my_bar = BarType;

    println!("{}", my_foo.type_name());
    println!("{}", my_bar.type_name());
    println!("{}", my_foo.friendly_type_name());
    println!("{}", my_bar.friendly_type_name());
}
