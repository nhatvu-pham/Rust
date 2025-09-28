// use std;
// use std::collections::HashMap;
// use std::fmt::Result;
// use std::io::Result as IoResult;

// nested path
use std::{self, collections::HashMap, fmt::Result, io::Result as IoResult};

fn main() {
    // use the library crate like other external crate
    restaurant::eat_at_restaurant();

    let mut map = HashMap::new();
    map.insert(1, 2);

    // use the re-exporting item
    restaurant::serving::serve_order();
}