fn transform_numbers(numbers: &mut Vec<i32>) {
    // Use a mutable iterator to modify each number.
    for num in numbers.iter_mut() {
        *num += 10;
    }
}

fn main() {
    // Declare the vector as mutable to allow modifications.
    let mut numbers = vec![1, 2, 3, 4, 5];

    // Pass a mutable reference to avoid transferring ownership.
    transform_numbers(&mut numbers);

    // Iterate over the transformed numbers and print each value.
    for num in numbers.iter() {
        println!("{}", num);
    }
}