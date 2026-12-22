// TODO: Define the Rectangle<T> struct with generic parameters for width and height
struct Rectangle<T> {
    width: T,
    height: T,
}

// TODO: Implement methods on the Rectangle<T> generic type
// Include a constructor method `new` and an `area` method
impl<T> Rectangle<T>
where
    T: Copy + std::ops::Mul<Output = T>,
{
    fn new(width: T, height: T) -> Self {
        Self { width, height }
    }

    fn area(&self) -> T {
        self.width * self.height
    }
}

fn main() {
    // TODO: Create instances of Rectangle with different numeric types
    let rect1 = Rectangle::new(5i32, 10i32);
    let rect2 = Rectangle::new(4.5f64, 3.2f64);
    let rect3 = Rectangle::new(6u32, 8u32);

    // TODO: Display the area of each rectangle
    println!("Area of rect1: {}", rect1.area());
    println!("Area of rect2: {}", rect2.area());
    println!("Area of rect3: {}", rect3.area());
}