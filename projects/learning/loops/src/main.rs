fn main() {
    // forever loop
    let mut i = 0;
    let result = loop {
        i += 1;
        println!("Print until 5: {i}");
        if i == 5 {
            // The loop will return i as the return value
            break i + 2;
        }
    };

    println!("The loop result is {result}");

    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                // break the 'counting_up loop
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");

    // for loop is used to execute in a collection
    let a = [4, 3, 2, 1];
    for number in 0..=3 {
        println!("Inclusive '3' loop: {}", a[number]);
    }

    for number in 0..3 {
        println!("Exclusive '3' loop: {}", a[number]);
    }

    // while loop
    let mut number = 3;

    while number != 0 {
        println!("{number}!");
        number -= 1;
    }

    println!("LIFTOFF!!!");
}
