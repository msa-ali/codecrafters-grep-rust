use std::env;
use std::io;
use std::process;
use pattern_matcher::match_pattern;

mod pattern;
mod pattern_builder;
mod pattern_matcher;

// Usage: echo <input_text> | your_program.sh -E <pattern>
fn main() {
    if env::args().nth(1).unwrap() != "-E" {
        println!("Expected first argument to be '-E'");
        process::exit(1);
    }

    let pattern = env::args().nth(2).unwrap();
    let mut input_line = String::new();

    io::stdin().read_line(&mut input_line).unwrap();

    // Uncomment this block to pass the first stage
    if match_pattern(&input_line, &pattern) {
        println!("Matched!!");
        process::exit(0)
    } else {
        println!("Oops not matched!!");
        process::exit(1)
    }
}
