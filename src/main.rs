use rand::Rng;
use std ::io;

///Number Guessing Game

/// - Random number between 1 and 100
/// - Prompts user until they guess correctly
/// - Shows whether guess is "Too small" / "Too big"
/// - Counts attempts and offers to play again

fn main(){
    println!("Welcome to the Number Guessing Game(Rust)!");
    println!("I have chosen a number between 1 and 100. Can you guess it?\n")
}

//Outer loop allows replaying the game
loop {
    run_game ();

    //Ask whether user wants to play again
    println("\nPlay again? (y/n)");

    let mut answer = String::new();
    if let Err(_) = io::stdin().read_line(&mut answer){
        println!("Failed to read input; exiting. Bye!");
        break;
    }

    let trimmed = answer.trim().to_lowercase();
    if trimmed == "y" || trimmed == "yes"{
        continue;
    }
}