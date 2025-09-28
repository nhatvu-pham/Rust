fn main() {
    let _v: Vec<i64> = Vec::new();
    let mut _v = vec![1, 2, 3];
    let mut v = Vec::new();
    v.push(5);
    v.push(6);
    v.push(7);

    let third: &i32 = &v[2];
    println!("The third element is {third}");

    let fourth: Option<&i32> = v.get(3);
    match fourth {
        Some(fourth) => println!("The fourth element is {fourth}"),
        None => println!("There is no fourth element."),
    }

    // A mutable reference
    let first = &v[0];

    // Another mutable reference
    v.push(6);

    // Scope of the "first" mutable reference continue to this statement => Error
    // println!("The first element is: {first}");

    for i in &mut v {
        *i *= 10;
    };

    for i in & v {
        println!("{i}");
    }

    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }
    
    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];

    for element in &row {
      match element {
        SpreadsheetCell::Int(n) => println!("Integer: {n}"),
        SpreadsheetCell::Text(str) => println!("Text: {str}"),
        SpreadsheetCell::Float(f) => println!("Floating point number: {f}"),
      }  
    };
}
