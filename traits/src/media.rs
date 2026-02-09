use std::fmt::Display;

pub trait Sumarizable {
    fn sumarize(&self) -> String;
}

pub struct Tweet {
    pub content: String,
    pub username: String,
}

impl Sumarizable for Tweet {
    fn sumarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

pub trait Summary {
    fn sumarize(&self) -> String {
        String::from("(Read more...)")
    }

    fn say_something(&self) -> String {
        String::from("I am a default method.")
    }
}

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

pub struct SocialPost {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub repost: bool,
}

impl Summary for NewsArticle {
    fn sumarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

impl Display for NewsArticle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "News Article {} by {}", self.headline, self.author)
    }
}

impl Summary for SocialPost {
    fn sumarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}
impl Display for SocialPost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Social Post {} by {}", self.content, self.username)
    }
}
