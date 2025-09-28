#[derive(Debug)] // needed for "{:?}" format and dbg! macro
struct Rectangle {
    width: u32,
    height: u32,
}

#[derive(Debug)]
struct Triangle {
    base: u32,
    height: u32,
}

//Syntax method
impl Triangle {
    fn increase_base_and_area(& mut self) -> f32 {
        self.base += 1;
        self.base as f32 * self.height as f32 * 0.5
    }
}

impl Rectangle {
    fn width(&self) -> bool {
        self.width > 0
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn square(size: u32) -> Self { // Self keyword is an aliases for Rectangle
        Self {
            width: size,
            height: size,
        }
    }
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!(
        "The area of the rectangle is {} square pixels.",
        area(&rect1)
    );
    
    // Error: because rust doesn’t know how to print rect1
    // println!("{}", rect1);
    println!("{:#?}", rect1);

    let rect2 = dbg!(rect1);
    dbg!(&rect2);

    let mut tri1 = Triangle {
        base: 35,
        height: 45,
    };

    println!(
        "The area of the triangle is {}.",
        tri1.increase_base_and_area()
    );

    let rect3 = Rectangle {
        width: 0,
        height: 100,
    };
    if rect3.width() {
        println!("The rectangle has a nonzero width; it is {}", rect3.width);
    } else {
        println!("The rectangle has a zero width");
    }

    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    let rect2 = Rectangle {
        width: 10,
        height: 40,
    };
    let rect3 = Rectangle {
        width: 60,
        height: 45,
    };

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));

    let square = Rectangle::square(3);
    dbg!(&square);
}

fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}