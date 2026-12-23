// TODO: Define a generic struct `Coordinate` with fields `latitude` of type T and `longitude` of type U
struct Coordinate<T, U> {
    latitude: T,
    longitude: U,
}

// TODO: Implement methods on the generic struct
impl<T, U> Coordinate<T, U> {

    // TODO: Implement a method `new` to create a new instance of Coordinate
    fn new(latitude: T, longitude: U) -> Self {
        Self { latitude, longitude }
    }

    // TODO: Implement a method `latitude` to return a reference to the latitude field
    fn latitude(&self) -> &T {
        &self.latitude
    }

    // TODO: Implement a method `longitude` to return a reference to the longitude field
    fn longitude(&self) -> &U {
        &self.longitude
    }
}

fn main() {
    // Create a new Coordinate with different types
    let location = Coordinate::new(51.5074, "North");

    // Access the fields using the methods
    println!("Latitude: {}", location.latitude());
    println!("Longitude: {}", location.longitude());
}