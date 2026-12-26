use std::fmt;

struct Vehicle {
    make: String,
    model: String,
    year: u32,
}

// TODO: Implement the fmt::Display trait for the Vehicle struct
impl fmt::Display for Vehicle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.make, self.model, self.year)
    }
}

fn main() {
    let vehicle = Vehicle {
        make: String::from("Toyota"),
        model: String::from("Corolla"),
        year: 2020,
    };

    println!("{}", vehicle);
}