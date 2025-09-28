fn main() {
    let s = String::from("hello world");
    // string slices
    let hello = &s[..5]; // exclusive
    let world = &s[6..];
    println!("hello {hello}, world {world}");

    let ss = String::from("world hello");
    // String slides are immutable reference
    let word = first_word(&ss);
    println!("hello {word}");

    // Array slides
    let dob = [2, 5, 1, 2, 2, 0, 0, 3];
    let month_and_day = get_month_and_day(&dob);
    for e in month_and_day {
        print!("{e}");
    }
    println!("");
}

// The string slide type is written as "&str"
fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    //entire string s
    &s[..]
}

fn get_month_and_day(a: &[i32; 8]) -> &[i32] {
    &a[..=3]
}

