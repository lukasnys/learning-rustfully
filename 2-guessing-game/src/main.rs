use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!");

    let secret_number: u32 = rand::random_range(1..=100);
    let mut number_of_guesses = 0;

    loop {
        println!("Input your guess");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = guess.trim().parse().expect("Please type a valid number!");

        println!("Your guess was: {}", guess);
        number_of_guesses += 1;

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small"),
            Ordering::Greater => println!("Too big"),
            Ordering::Equal => {
                println!("You guessed correctly in {} tries!", number_of_guesses);
                break;
            }
        }
    }
}
