use rand::Rng;
use std::io;

/// Number Guessing Game
///
/// - Random number between 1 and 100
/// - Prompts user until they guess correctly
/// - Shows whether guess is "Too small" / "Too big"
/// - Counts attempts and offers to play again
fn main() {
    println!("Welcome to the Number Guessing Game (Rust)!");
    println!("I have chosen a number between 1 and 100. Can you guess it?\n");

    // Outer loop allows replaying the game
    loop {
        run_game();

        // Ask whether user wants to play again
        println!("\nPlay again? (y/n)");

        let mut answer = String::new();
        if let Err(_) = io::stdin().read_line(&mut answer) {
            println!("Failed to read input; exiting. Bye!");
            break;
        }

        let trimmed = answer.trim().to_lowercase();
        if trimmed == "y" || trimmed == "yes" {
            continue;
        } else {
            println!("Thanks for playing — goodbye!");
            break;
        }
    }
}

/// run_game orchestrates a single play-through
fn run_game() {
    // Generate secret number in range 1..=100
    let secret = rand::rng().random_range(1..=100);
    // For debug during development you can uncomment this:
    // eprintln!("(debug) secret = {}", secret);

    let mut attempts: u32 = 0;

    loop {
        attempts += 1;
        println!("Please input your guess (1-100):");

        match read_guess() {
            Ok(guess) => {
                // Compare guess to secret and print a hint
                match compare_guess(guess, secret) {
                    GuessOutcome::Correct => {
                        println!("🎉 Correct! You guessed the number {} in {} attempts.", secret, attempts);
                        break;
                    }
                    GuessOutcome::TooSmall => {
                        println!("Too small! Try a bigger number.");
                    }
                    GuessOutcome::TooBig => {
                        println!("Too big! Try a smaller number.");
                    }
                }
            }
            Err(ReadGuessError::ParseError) => {
                println!("That wasn't a valid integer. Please enter a number between 1 and 100.");
            }
            Err(ReadGuessError::OutOfRange(min, max)) => {
                println!("Please enter a number in range {}–{}.", min, max);
            }
            Err(ReadGuessError::IoError) => {
                println!("I/O error reading your guess. Try again.");
            }
        }
    }
}

/// Possible outcomes comparing a guess to the secret
enum GuessOutcome {
    TooSmall,
    TooBig,
    Correct,
}

/// Compare guess and secret -> GuessOutcome
fn compare_guess(guess: u32, secret: u32) -> GuessOutcome {
    if guess < secret {
        GuessOutcome::TooSmall
    } else if guess > secret {
        GuessOutcome::TooBig
    } else {
        GuessOutcome::Correct
    }
}

/// Errors for read_guess
enum ReadGuessError {
    IoError,
    ParseError,
    OutOfRange(u32, u32),
}

/// Reads a line from stdin and attempts to parse a `u32` in range 1..=100
fn read_guess() -> Result<u32, ReadGuessError> {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|_| ReadGuessError::IoError)?;

    // trim to remove whitespace/newline
    let trimmed = input.trim();

    // attempt parse
    let parsed: u32 = trimmed.parse().map_err(|_| ReadGuessError::ParseError)?;

    // enforce range
    if (1..=100).contains(&parsed) {
        Ok(parsed)
    } else {
        Err(ReadGuessError::OutOfRange(1, 100))
    }
}
