// TODO: update to use generics
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }

    fn x(&self) -> &T {
        &self.x
    }

    fn y(&self) -> &T {
        &self.y
    }
}

fn main() {
    // TODO: Change IntegerPoint to a generic struct Point<T>
    let integer_point = Point::new(5, 10);

    println!("Integer Point: ({}, {})", integer_point.x(), integer_point.y());

    // TODO: To test the generic struct, try creating points with different data types like floats or strings here
    let float_point = Point::new(5.5, 10.5);
    println!("Float Point: ({}, {})", float_point.x(), float_point.y());

    let string_point = Point::new("Hello", "World");
    println!("String Point: ({}, {})", string_point.x(), string_point.y());
}