use std::env;
use std::io;
use std::process;

fn match_character_groups(input_line: &str, pattern: &str) -> bool {
    let mut pat_text = &pattern[1..pattern.len()-1];
    let is_negative_groups = pat_text.starts_with("^");
    if is_negative_groups {
        pat_text = &pattern[1..];
        return input_line.bytes().all(|c| pat_text.bytes().all(|p| c != p));
    } else {
        return input_line.bytes().any(|c| pat_text.bytes().any(|p| c == p));
    }
}

fn match_pattern(input_line: &str, pattern: &str) -> bool {
    if pattern.chars().count() == 1 {
        return input_line.contains(pattern);
    } else if pattern == "\\d" {
        return input_line.contains(|c: char| c.is_digit(10));
    } else if pattern == "\\w" {
        return input_line.contains(|c: char| c.is_alphanumeric());
    } else if pattern.starts_with("[") & pattern.ends_with("]") {
        return match_character_groups(input_line, pattern);
    } else {
        panic!("Unhandled pattern: {}", pattern)
    }
}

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
        process::exit(0)
    } else {
        process::exit(1)
    }
}
