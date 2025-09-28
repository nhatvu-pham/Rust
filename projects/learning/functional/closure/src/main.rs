#[derive(Debug, PartialEq, Copy, Clone)]
enum ShirtColor {
    Red,
    Blue,
}

struct Inventory {
    shirts: Vec<ShirtColor>,
}

impl Inventory {
    fn giveaway(&self, user_preference: Option<ShirtColor>) -> ShirtColor {
        user_preference.unwrap_or_else(|| self.most_stocked())
    }

    fn most_stocked(&self) -> ShirtColor {
        let mut num_red = 0;
        let mut num_blue = 0;

        for color in &self.shirts {
            match color {
                ShirtColor::Red => num_red += 1,
                ShirtColor::Blue => num_blue += 1,
            }
        }
        if num_red > num_blue {
            ShirtColor::Red
        } else {
            ShirtColor::Blue
        }
    }
}

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let store = Inventory {
        shirts: vec![ShirtColor::Blue, ShirtColor::Red, ShirtColor::Blue],
    };

    let user_pref1 = Some(ShirtColor::Red);
    let giveaway1 = store.giveaway(user_pref1);
    println!(
        "The user with preference {:?} gets {:?}",
        user_pref1, giveaway1
    );

    let user_pref2 = None;
    let giveaway2 = store.giveaway(user_pref2);
    println!(
        "The user with preference {:?} gets {:?}",
        user_pref2, giveaway2
    );

    let _add_one = |num: u32| -> u32 {
        num + 1
    };

    fn  _add_one_v1   (x: u32) -> u32 { x + 1 }
    let _add_one_v2 = |x: u32| -> u32 { x + 1 };
    let add_one_v3 = |x|             { x + 1 };
    let add_one_v4 = |x|               x + 1  ;

    println!("{}", add_one_v3(4));
    println!("{}", add_one_v4(-1));

    let example_closure = |x| x;
    let _s = example_closure(String::from("hello"));
    // let _n = example_closure(5); Error: only one concrete type for the closure
    let _n = example_closure(String::from("bello"));

    // Immutable references
    let list = vec![1, 2, 3];
    println!("Before defining closure: {:?}", list);

    let only_borrows = || println!("From closure: {:?}", list);

    println!("Before calling closure: {:?}", list);
    only_borrows();
    println!("After calling closure: {:?}", list);

    // Mutable references
    let mut mut_list = vec![1, 2, 3];
    println!("Before defining closure: {:?}", mut_list);

    let mut borrows_mutably = || mut_list.push(7);

    // println!("Before calling closure: {:?}", mut_list); Error: the mutable reference to mut_list is currently capture
    borrows_mutably();
    println!("After calling closure: {:?}", mut_list); // No error: the mutable reference by the closure no longer exists

    use std::thread;

    let list = vec![1, 2, 3];
    println!("Before defining closure: {:?}", list);

    thread::spawn(move || println!("From thread: {:?}", list))
        .join()
        .unwrap();

    // println!("{:?}", list); Error: list has been moved

    // FnMut trait
    let mut list = [
        Rectangle { width: 10, height: 1 },
        Rectangle { width: 3, height: 5 },
        Rectangle { width: 7, height: 12 },
    ];

    // let mut sort_operations:Vec<String> = vec![];
    // let value = String::from("by key called");

    let mut num_sort_operations = 0;
    list.sort_by_key(|r| {
        // sort_operations.push(value); // error: move out the "value" environment variable
        num_sort_operations += 1;
        r.width
    });
    println!("{:#?}, sorted in {num_sort_operations} operations", list);
}