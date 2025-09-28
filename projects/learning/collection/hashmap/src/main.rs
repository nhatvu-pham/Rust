fn main() {
    use std::collections::HashMap;

    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    // There is no values for "Red" key => print "3"
    let score = scores.get(&String::from("Red")).copied().unwrap_or(-10);
    println!("Red: {}", score);

    for (key, value) in &scores {
        println!("{key}: {value}");
    }

    // Overwrite the "Blue" key
    scores.insert(String::from("Blue"), 25);
    println!("{:?}", scores);

    // Adding new values for a key only if the key has not already been used
    scores.insert(String::from("Blue"), 10);

    // Return an Entry enum variable
    let yellow_entry = scores.entry(String::from("Yellow"));
    println!("{:?}", yellow_entry);
    println!("{}", yellow_entry.or_insert(10)); // "Yellow" is already occupied => return 50
    println!("{:?}", scores);

    println!("{}", scores.entry(String::from("Red")).or_insert(10)); // "Red" is not already occupied yet => return 10
    println!("{:?}", scores);

    // Updating a value based on the old value
    let text = "hello world bad world world";
    let mut map = HashMap::new();

    for word in text.split_whitespace() { // return an iterator over sub-slices, separated by white spaces
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{:?}", map);

    // Ownership of the HashMap
    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");

    let mut map: HashMap<String, String> = HashMap::new();
    map.insert(field_name, field_value);
    // field_name and field_value are invalid at this point, try using them and
    // see what compiler error you get!
}
