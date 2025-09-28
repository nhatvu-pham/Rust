//fn main() {
//    let s = String::from("Hello");
//    let s1 = s;
//    let s2 = s1.clone();
//    println!("{s1}{s2}");
//}

fn main() {
    let mut s1 = String::from("hello");
    // push a string to the end of s1
    s1.push_str(", world");
    let s2 = s1.clone();
    println!("s1: {s1}");
    println!("s2: {s2}");

    let s3 = s2;
    println!("s3: {s3}");
    // Error because s2 is moved to s3 => "Drop" trait
    // println!("s2: {s2}");

    // Stack-only assignments have Copy trait
    let i3 = 5;
    let i4 = i3;
    println!("i3: {i3}");
    // i3 is copied rather than moved to i4
    println!("i4: {i4}");

    let len = calculate_length(&s1);
    println!("The length of '{}' is {}.", s1, len);

    let len = push_and_calculate_length(&mut s1);
    println!("The length of '{}' is {}.", s1, len);

    // mutable reference
    // Error: can not create a mutable reference of a immutable owner
    // let s4 = &mut s3;
    let mut s4 = String::from("bye bye");
    let s5 = &s4;
    let s6 = &s4; // multiple immutable reference is allowed
    println!("s5: {s5}");
    println!("s6: {s6}");

    let s7 = &mut s4;
    let s8 = &mut s4;
    // let s5 = &s4; // error: cannot have a mutable reference while we have an immutable one to the same value.
    println!("s8: {s8}"); // no problem because the scope of s7 is end at the last time it is used
    // println!("s7: {s7}"); // error: multiple mutable reference is not allowed

    let s9 = String::from("hi");
    let s10 = &s9;
    let s11 = s9;
    // Error because s10 is a reference to s9, not to the string "hi"
    // print!("{}", s10);
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn push_and_calculate_length(s: &mut String) -> usize {
    s.push_str(" again!");
    s.len()
}

