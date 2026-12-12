struct Point {
    x: i32,
    y: i32,
}

impl Point {
    // Associated function (constructor)
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    // TODO: Change this method to calculate the Manhattan distance from origin instead of the Euclidean distance
    fn distance_from_origin(&self) -> f64 {
        (self.x as f64).abs() + (self.y as f64).abs()
    }
}

fn main() {
    let point = Point::new(3, 4);
    println!("Distance from origin: {}", point.distance_from_origin());
}