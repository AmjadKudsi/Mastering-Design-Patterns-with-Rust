// TODO: Define a struct named 'Book' with fields 'title', 'author' (both String), and 'pages' (i32)
struct Book {
    title: String,
    author: String,
    pages: i32,
}

// TODO: Implement methods for 'Book'
impl Book {
    // TODO: Define an associated function 'new' that takes title, author, and pages parameters and returns an instance of 'Book'
    fn new(title: String, author: String, pages: i32) -> Self {
        Self {
            title,
            author,
            pages,
        }
    }

    // TODO: Define 'reading_time' method that calculates reading time using the formula: pages / 50.0
    fn reading_time(&self) -> f64 {
        self.pages as f64 / 50.0
    }
}

fn main() {
    // Creating an instance of 'Book' using 'new' associated function
    let book = Book::new(String::from("Rust Programming"), String::from("John Doe"), 200);
    // Printing the estimated reading time
    println!("Estimated reading time: {} hours", book.reading_time());
}