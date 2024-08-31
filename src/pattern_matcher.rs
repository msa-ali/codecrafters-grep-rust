use std::str::Chars;
use super::{pattern::Pattern, pattern_builder::build_patterns};


pub fn match_pattern(input_line: &str, pattern: &str) -> bool {
    let patterns = build_patterns(pattern);
    // println!("{:#?}", patterns);
    let input_line = input_line.trim_matches('\n');
    
    'input_iter: for i in 0..input_line.len() {
        let input = &input_line[i..];
        
        let mut iter = input.chars();

        for pattern in patterns.iter() {
            match pattern {
                Pattern::Literal(l) => {
                    if !match_literal(&mut iter, *l) {
                        continue 'input_iter;
                    }
                }
                Pattern::Digit => {
                    if !match_digit(&mut iter) {
                        continue 'input_iter;
                    }
                }
                Pattern::Alphanumeric => {
                    if !match_alphanumeric(&mut iter) {
                        continue 'input_iter;
                    }
                }
                Pattern::Group(positive, group) => {
                    if match_group(&mut iter, group) != *positive {
                        continue 'input_iter;
                    }
                }
                Pattern::StartsWith(value) => {
                    if !match_starts_with(input, value) {
                        return false;
                    }
                }
                Pattern::EndsWith(value) => {
                    if !match_ends_with(&mut iter, value) {
                        return false;
                    }
                }
                Pattern::OneOrMore(c) => {
                    if !match_one_or_more(&mut iter, *c) {
                        continue 'input_iter;
                    }
                }
                Pattern::ZeroOrMore(c) => {
                    if !match_zero_or_more(&mut iter, *c) {
                        continue 'input_iter;
                    }
                }
                Pattern::Wildcard => {
                    if !match_wildcard(&mut iter) {
                        continue 'input_iter;
                    }
                }
                Pattern::Or(list) => {
                    if !match_or_either(&mut iter, list) {
                        continue 'input_iter;
                    }
                }
            }
        }
        return true;
    }
    return false;
}

fn match_or_either(chars: &mut Chars, list: &Vec<String>) -> bool {
    for pattern in list {
        let cloned_chars = chars.clone();
        if match_pattern(cloned_chars.as_str(), pattern) {
            *chars = cloned_chars;
            return true;
        }
    }
    return false;
}

fn match_wildcard(chars: &mut Chars) -> bool {
    chars.next().is_some()
}

fn match_literal(chars: &mut Chars, literal: char) -> bool {
    chars.next().is_some_and(|c| c == literal)
}

fn match_digit(chars: &mut Chars) -> bool {
    chars.next().is_some_and(|c| c.is_digit(10))
}

fn match_alphanumeric(chars: &mut Chars) -> bool {
    chars.next().is_some_and(|c| c.is_alphanumeric())
}

fn match_group(chars: &mut Chars, group: &str) -> bool {
    chars.next().is_some_and(|c| group.contains(c))
}

fn match_starts_with(input: &str, val: &str) -> bool {
    input.starts_with(val)
}

fn match_ends_with(chars: &mut Chars, val: &str) -> bool {
    let string_chars = val.chars().rev();
    let mut input = chars.clone();

    for char in string_chars {
        match input.next_back() {
            Some(expected_char) => {
                // println!("char: {}, expected_char: {}", char, expected_char);
                if char != expected_char {
                    return false
                }
            },
            None => return false,
        }
    }
    true
}

fn match_one_or_more(chars: &mut Chars, val: char) -> bool {
    let next_char = chars.next();

    if next_char.is_none() || next_char.unwrap() != val {
        return false;
    }
    // increase iterator pointer until it founds a different char
    let mut cloned_chars = chars.clone();
    loop {
        let next_char = cloned_chars.next();
        if next_char.is_none() || next_char.unwrap() != val {
            break;
        }
        chars.next();
    }
    true
}

fn match_zero_or_more(chars: &mut Chars, val: char) -> bool {
    let mut cloned_chars = chars.clone();
    loop {
        let next_char = cloned_chars.next();
        if next_char.is_none() || next_char.unwrap() != val {
            break;
        }
        chars.next();
    }
    true
}