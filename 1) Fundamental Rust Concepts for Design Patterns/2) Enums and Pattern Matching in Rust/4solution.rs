// TODO: Define an enum named Message with three variants: Quit, Move{x, y}, and Write
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

// TODO: Implement the function process_message that takes a Message type and uses pattern matching to handle each variant.
fn process_message(msg: Message) {
    match msg {
        // Match on Message::Quit to print "Quit message received."
        Message::Quit => println!("Quit message received."),

        // Match on Message::Move to print the coordinates in the format "Move to coordinates (x, y)."
        Message::Move { x, y } => println!("Move to coordinates ({}, {}).", x, y),

        // Match on Message::Write to print the text message prefixed with "Message: "
        Message::Write(text) => println!("Message: {}", text),
    }
}

fn main() {
    // TODO: Create an instance msg1 of the Move variant with values x=10 and y=20
    let msg1 = Message::Move { x: 10, y: 20 };

    // TODO: Create an instance msg2 of the Write variant with the text "Hello, Rust!"
    let msg2 = Message::Write(String::from("Hello, Rust!"));

    // TODO: Use the process_message function to process msg1
    process_message(msg1);

    // TODO: Use the process_message function to process msg2
    process_message(msg2);
}