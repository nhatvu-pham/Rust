fn main() {
    let tup = (500, 6.4, 1);

    let (x, y, z) = tup;

    println!("The value of y is: {y}");

    let five_hundred = tup.0;

    let six_point_four = tup.1;

    let one = tup.2;

    let a: [f64; 3] = [1.4, 2.3, 5.6];
    println!("The second element of a is: {}", a[1]);

    // array with the identical elements
    let same_element_a = [2; 7];
    println!("The seventh element of same_element_a is: {}", same_element_a[6]);

    // "panic"
    println!("Pancking because out of bound: {}", same_element_a[7]);
}