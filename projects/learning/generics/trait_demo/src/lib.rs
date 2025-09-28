pub trait Summary {
    fn summarize_author(&self) -> String;

    // default implementation
    fn summarize(&self) -> String {
        format!("(Read more from {}...)", self.summarize_author())
    }
}

pub trait NhatVu {
    fn hello(&self) {
        println!("Hello");
    }
}

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize_author(&self) -> String {
        self.author.clone()
    }

    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

pub struct Tweet {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}

impl Summary for Tweet {
    fn summarize_author(&self) -> String {
        self.username.clone()
    }

    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

impl NhatVu for Tweet {}

pub struct Paper {
    pub field: String,
}

impl Summary for Paper {
    fn summarize_author(&self) -> String {
        String::from("A proficient engineer")
    }
}

impl Paper {
    pub fn clone(&self) -> Paper {
        Paper {
            field: self.field.clone(),
        }
    }
}

impl NhatVu for Paper {}

pub fn notify(item: &(impl Summary + NhatVu)) {
    item.hello();
    println!("Breaking news! {}", item.summarize());
}

// trait bound syntax
pub fn notify_again<T: Summary + NhatVu>(item: &T) {
    item.hello();
    println!("Breaking news again! {}", item.summarize());
}