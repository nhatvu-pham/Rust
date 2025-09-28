fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

#[derive(Debug)]
struct DiffPoint<T, U> {
    x: T,
    y: U,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

impl Point<i32> {
    fn i32x(&self) -> i32 {
        &self.x + 2
    }
}

fn main() {
    let number_list = vec![34, 50, 25, 100, 65];

    let result = largest(&number_list);
    println!("The largest number is {}", result);

    let char_list = vec!['y', 'm', 'a', 'q'];

    let result = largest(&char_list);
    println!("The largest char is {}", result);

    let integer = Point { x: 5, y: 10 };
    let float = Point { x: 1.0, y: 4.0 };
    // let wont_work = Point { x: 5, y: 4.0 }; x and y must have the same type "T"
    let will_work = Point { x: 5 as f32, y: 4.0 };
    let will_also_work = DiffPoint { x: String::from("123"), y: 4.0 };
    println!("{:?}\n{:?}\n{:?}\n{:?}", integer, float, will_work, will_also_work);

    println!("integer x = {}", integer.x());
    println!("integer x (i32) = {}", integer.i32x());
}