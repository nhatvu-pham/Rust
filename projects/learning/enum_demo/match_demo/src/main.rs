#[derive(Debug)] // so we can inspect the state in a minute
enum UsState {
    Alabama,
    Alaska,
    // --snip--
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn main() {
    println!("{}", value_in_cents(Coin::Penny));
    println!("{}", value_in_cents(Coin::Nickel));
    println!("{}", value_in_cents(Coin::Dime));
    println!("{}", value_in_cents(Coin::Quarter(UsState::Alabama)));

    let five = Some(5);
    let six = plus_one(five);
    let seven = plus_one(six);
    let none = plus_one(None);

    let dice_roll = 9;
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        other => move_player(other),
    }

    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        _ => (),
    }

    let alaska_quarter = Coin::Quarter(UsState::Alaska);
    if let Coin::Quarter(state) = alaska_quarter {
        println!("if let: quarter from {:?} state", state);
    } else {
        println!("if let: not a quarter");
    }
}

fn add_fancy_hat() {
    println!("Fancy hat");
}
fn remove_fancy_hat() {
    println!("No fancy hat");
}
fn move_player(num_spaces: u8) {
    println!("Move {num_spaces}");
}

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => {
            println!("This have a concrete value: {}", i);
            Some(i + 1)
        }
    }
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => {
            print!("This is a penny: ");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            print!("State quarter from {:#?}: ", state);
            25
        }
    }
}
