fn main() {
    let mut _s = String::new();

    // UTF-8 encoding
    let mut s = "Xin chào thế giới".to_string();
    println!("{}", s);

    let of_me = " của tôi";
    s.push_str(of_me);
    println!("{}", s);
    println!("of_me is{}", of_me);
    s.push('!');
    println!("{}", s);

    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let s3 = s1 + &s2; // note s1 has been moved here and can no longer be used
    println!("{s3}");

    let s4 = format!("{s3}----{s2}");
    println!("{s4}");

    let hello = String::from("नमस्ते");
    println!("{}", hello.len()); // 18-len string

    // scalar values
    for c in hello.chars() {
        println!("{}", c);
    }

    // raw bytes
    for b in hello.bytes() {
        println!("{}", b);
    }
}
