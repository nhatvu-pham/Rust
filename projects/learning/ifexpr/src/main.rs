fn main() {
    let number = -1;
    // condition must be a bool
    let value = if number < 5 {
        // This is an "arm"
        println!("condition was true");
        4
    }else {
        10
    };
    println!("Hello, world with {value}");
}
