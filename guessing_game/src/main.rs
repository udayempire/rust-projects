use std::cmp::Ordering;
use std::io; //input output library

use rand::Rng;
fn main() {
    println!("Guess the number!");
    let secret_number = rand::thread_rng().gen_range(1..=10);

    loop {
        println!("Please input your guess");
        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read the line");
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue, // continue tells rust to move back if input is not num and start the loop again && "_" This is a catch-all for the error type.
        };
        println!("You guessed: {guess}");
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small like your gf said"),
            Ordering::Greater => println!("Too Big👄"),
            Ordering::Equal => {
                println!("You win 😘");
                break;
            }
        }
    }
}
