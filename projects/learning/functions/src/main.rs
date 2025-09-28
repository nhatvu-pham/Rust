fn main() {
    let y = {
        let x = 3;
        // A statement
        x + 1;
        // An expression 
        x + 5 
    };

    println!("The value of y is: {y}");
    maina();
}   

fn maina() {
    println!("Hello, world!");

    another_function(5);

    print!("Character A is {}", character_a());
}

fn another_function(x: i32) {
    println!("Another function {x}");
}

fn character_a() -> char {
    'a'
}
