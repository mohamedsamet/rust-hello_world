use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number");
    let secret: u32= rand::random_range(1..=100);

    loop {
        let mut guess = String::new();
        io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

        let guess: u32 = match guess
        .trim()
        .parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Not a valid Number Try Again ...");
                continue;
            },
        };
        
        match &guess.cmp(&secret) {
            Ordering::Less => println!("small Guess again"),
            Ordering::Greater => println!("big Guess again"),
            Ordering::Equal => {
                println!("You win !!");
                break;
            }
        }
    }


}
