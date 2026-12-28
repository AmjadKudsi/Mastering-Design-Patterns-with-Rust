fn change(s: &mut String) {
    // Modify the string using a mutable reference
    s.push_str(", world!");
}

fn main() {
    // Declare a mutable string
    let mut s = String::from("Hi");

    // Pass a mutable reference instead of transferring ownership
    change(&mut s);

    // Print the string after mutation
    println!("After mutation: {}", s);
}