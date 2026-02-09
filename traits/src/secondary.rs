use super::blank::Describe;
use super::media::*;
use super::pair::Pair;
use std::fmt::Display;

fn notify(item: &(impl Summary + Display)) {
    println!("{}", item.sumarize());
    println!("{}", item);
}

fn notify_long_form<T: Summary + Display>(item: &T) {
    println!("{}", item.sumarize());
    println!("{}", item);
}

pub fn first_use_case() {
    let article = NewsArticle {
        headline: String::from("Pinguins win Stanley Cup Championship!"),
        location: String::from("Pittsburgh, PA, USA"),
        author: String::from("Iceburg"),
        content: String::from(
            "The Pittsburgh Penguins once again are the best hockey team in the NHL.",
        ),
    };

    let post = SocialPost {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        repost: false,
    };

    println!("Parte 1");
    println!("{}", article.sumarize());
    println!("{}", article.say_something());
    println!("{}", post.sumarize());
    println!("{}", post.say_something());

    println!("Parte 2");
    notify(&article);
    notify(&post);

    println!("Parte 3");
    notify_long_form(&article);
    notify_long_form(&post);
}

pub fn returns_sumarizable() -> impl Sumarizable {
    Tweet {
        username: String::from("Maria Nega"),
        content: String::from("Gosto de comer ovo no meu café da manhã."),
    }
}

pub fn second_use_case() {
    let item = returns_sumarizable();
    println!("{}", item.sumarize());
}

pub fn third_use_case() {
    let pair = Pair::new(String::from("A"), String::from("B"));
    pair.cmp_display();

    let pair = Pair::new(5, 10);
    pair.cmp_display();

    let pair = Pair::new(15.1, 10.1);
    pair.cmp_display();
}

pub fn fourth_use_case() {
    let num: i32 = 42;
    println!("{}", num.describe())
}
