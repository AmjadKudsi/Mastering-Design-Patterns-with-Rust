// TODO: Define a function `takes_ownership` that takes ownership of a String
fn takes_ownership(s: String) {
    println!("{}", s);
}

// TODO: Define a function `calculate_length` that borrows a String reference
fn calculate_length(s: &String) -> usize {
    s.len()
}

// TODO: Define a function `change` that mutably borrows a String and changes it
fn change(s: &mut String) {
    s.push_str(", world!");
}

fn main() {
    // TODO: Create a String variable `s` and call `takes_ownership` passing `s`
    let s = String::from("Hello");
    takes_ownership(s);

    // TODO: Create a String variable `s1` and call `calculate_length`, printing the result
    let s1 = String::from("Hello");
    let length = calculate_length(&s1);
    println!("Length of '{}': {}", s1, length);

    // TODO: Create a mutable String variable `s2`, call `change` on `s2`, and print the result
    let mut s2 = String::from("Hello");
    change(&mut s2);
    println!("{}", s2);
}