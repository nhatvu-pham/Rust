// define a struct
struct User {
    active: bool,
    username: String,
    email: String,
    // Error: Rust doesn’t allow us to mark only certain fields as mutable
    // account: mut u64, 
    sign_in_count: u64,
}

// tuple structs
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

// unit-like structs
struct AlwayEquals;

// A struct containing reference to data owned by something else
// Error: lack of lifetime specifiers
// struct SlicedUser {
//     active: bool,
//     username: &str,
//     email: &str,
//     sign_in_count: u64,
// }

fn main() {
    // create an instance
    let user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };
    // Error: user 1 is an immutable instance
    // user1.email = String::from("invalid@statment.com");

    let mut user2 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };
    
    user2.email = String::from("anotheremail@example.com");
    println!("{}", user2.email);

    let user3 = build_user(String::from("pvannvu2512@gmail.com"), String::from("pvannvu2512"));
    println!("{}", user3.username);

    // use info of user1 ordinary
    let user2 = User {
        active: user1.active,
        username: user1.username,
        email: String::from("another@example.com"),
        sign_in_count: user1.sign_in_count,
    };
    println!("user2's email: {}", user2.email);

    // struct update syntax
    // Error: Drop trait attribute of user1 (username) has been moved to user2 => user1 as a whole no longer valid
    // let user2 = User {
    //     email: String::from("example@another.com"),
    //     ..user1 // user2 has the same value of user1, except for the above email
    // };
    // println!("user2's email: {}", user2.email);

    let user3 = User {
        active: user1.active,
        // error: user1's username no longer valid
        // username: user1.username,
        username: user2.username,
        email: String::from("another@example.com"),
        sign_in_count: user1.sign_in_count,
    };
    println!("user3's email: {}, user3's name: {}", user3.email, user3.username);

    let user4 = User {
        email: String::from("user4@gmail.com"),
        ..user3 // user4 has the same value of user3, except for the above email
    };
    println!("user4's email: {}, user4's name: {}", user4.email, user4.username);

    let user5 = User {
        email: String::from("user5@gmail.com"),
        username: String::from("user5"),
        ..user4
    };
    println!("user5's email: {}, user5's name: {}", user5.email, user5.username);

    let user6 = User {
        username: String::from("user6"),
        ..user4 // no problem, because the field used in struct update syntax of user4 to user5 have Copy trait
    };
    println!("user6's email: {}, user6's name: {}", user6.email, user6.username);

    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
    println!("origin's y value is: {}", get_y_value(origin));
    // Error: black and origin have different types
    // println!("black's y value is: {}", get_y_value(black));

    let subject = AlwayEquals;
}

// Error, the parameter must be indentical to the field name to use the field init shorthand
// fn build_user(email: String, myname: String) -> User {
//     User {
//         active: true,
//         myname,
//         email,
//         sign_in_count: 1,
//     }
// }

fn build_user(email: String, myname: String) -> User {
    User {
        active: true,
        username: myname,
        email,
        sign_in_count: 1,
    }
}

fn get_y_value(point: Point) -> i32 {
    point.2
}
