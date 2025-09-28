use std::fmt::Display;

// fn longest(x: &str, y: &str) -> &str {
//     if x.len() > y.len() {
//         x
//     } else {
//         y
//     }
// }

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// fn longest_error<'a>(x: &str, y: &str) -> &'a str {
//     let result = String::from("really long string");
//     result.as_str()
// }

fn longest_error_fix(x: &str, y: &str) -> String {
    let result = String::from("really long string");
    result
}

#[derive(Debug)]
struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    pub fn level(&self) -> i32 {
        3
    }
}

impl<'a> ImportantExcerpt<'a> {
    pub fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {}", announcement);
        self.part
    }
}

// Combination of generic types, traits, and lifetime annotations.
fn longest_with_an_announcement<'a, T>(
    x: &'a str,
    y: &'a str,
    ann: T,
) -> &'a str
where
    T: Display,
{
    println!("Announcement! {}", ann);
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    // Error
    // let mut r = "1234";

    // {
    //     let x = String::from("123");
    //     r = longest(&x, r);
    // }

    // println!("r: {}", r);

    println!("{}", longest_error_fix("123", "456"));

    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("Could not find a '.'");
    let i = ImportantExcerpt {
        part: first_sentence,
    };
    println!("{:?}", i);
    println!("{}", i.level());
    println!("{}", i.announce_and_return_part("hi"));

    let s: &'static str = "I have a static lifetime.";
    println!("{}", longest_with_an_announcement("PhamVan", "NhatVu", 3.14));
}