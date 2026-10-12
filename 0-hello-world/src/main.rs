fn greet(name: String) {
    println!("Hello, {name}!");
}

fn display_number(n: i32) {
    println!("The number is: {n}");
}

fn create_string() -> String {
    String::from("Bob")
}

fn process_text(text: String) -> String {
    text.to_uppercase()
}

fn total_characters(text: String) -> (String, usize) {
    text, 
}

fn main() {
    println!("Hello, world!");
}
