use trait_demo::{Summary, Tweet, Paper};

use std::fmt::Display;

struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("The largest member is x = {}", self.x);
        } else {
            println!("The largest member is y = {}", self.y);
        }
    }
}

fn main() {
    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from(
            "of course, as you probably already know, people",
        ),
        reply: false,
        retweet: false,
    };

    let paper = Paper {
        field: String::from("Computer Engineering"),
    };

    println!("1 new tweet: {}", tweet.summarize());
    println!("1 new paper: {}", paper.summarize());
    trait_demo::notify(&paper);
    trait_demo::notify_again(&tweet);

    let i_pair = Pair::new(1, 2);
    i_pair.cmp_display();

    let paper_pair = Pair::new(paper.clone(), paper.clone());
    // paper_pair.cmp_display(); // compile error: paper does not satisfy the required traits
}
