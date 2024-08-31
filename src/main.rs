use std::env;
use std::io;
use std::process;
use std::str::Chars;

#[derive(Debug)]
enum Pattern {
    Literal(char),
    Digit,
    Alphanumeric,
    Group(bool, String),
    StartsWith(String),
    EndsWith(String),
    OneOrMore(char),
    ZeroOrMore(char),
    Wildcard,
    // pattern "(cat|dog)" should match "cat" or "dog" not "apple"
    Or(Vec<String>)
}

fn build_patterns(pattern: &str) -> Vec<Pattern> {
    let mut iter = pattern.chars();
    let mut patterns = Vec::new();
    
    // if end of string anchor
    if pattern.ends_with("$") {
        patterns.push(Pattern::EndsWith(pattern[0..pattern.len()-1].to_string()));
        return patterns;
    }

    loop {
        let current = iter.next();
        if current.is_none() {
            break;
        }
        

        let pattern = match current.unwrap() {
            '\\' => {
                let special =  iter.next();
                if special.is_none() {
                    panic!("Incomplete specific character")
                }
                match special.unwrap() {
                    'd' => Pattern::Digit,
                    'w' => Pattern::Alphanumeric,
                    '\\' => Pattern::Literal('\\'),
                    _ => panic!("Invalid special character"),
                }
            }
            '[' => {
                let (positive, group) = build_group_pattern(&mut iter);
                Pattern::Group(positive, group)
            },
            '^' => {
                let starts_with_str = build_starts_with_pattern(&mut iter);
                Pattern::StartsWith(starts_with_str)
            }
            '.' => Pattern::Wildcard,
            '(' => {
                let patterns = build_or_pattern(&mut iter);
                Pattern::Or(patterns)
            },
            l => {
                let next_char = iter.clone().next();
                match next_char {
                    Some(c) => {
                        if c == '+' {
                            iter.next();
                            Pattern::OneOrMore(l)
                        } else if c == '?' {
                            iter.next();
                            Pattern::ZeroOrMore(l)
                        } else {
                            Pattern::Literal(l)
                        }
                    },
                    None => Pattern::Literal(l)
                }
                
            },
        };
        patterns.push(pattern);
    }

    patterns
}

fn build_or_pattern(iter: &mut Chars) -> Vec<String> {
    let mut result = Vec::new();
    let mut pattern_str = String::new();
    loop {
        let c = iter.next();
        if c.is_none() {
            panic!("Incomplete pattern provided")
        }
        let c = c.unwrap();
        if c == ')' {
            result.push(pattern_str);
            break;
        }
        if c == '|' {
            result.push(pattern_str);
            pattern_str = String::new();
            continue;
        }
        pattern_str.push(c);
    }
    return result;
}

fn build_starts_with_pattern(iter: &mut Chars) -> String {
    let mut starts_with_str = String::new();

    loop {
        let c = iter.next();
        if c.is_none() {
            break;
        }
        starts_with_str.push(c.unwrap());
    }
    return starts_with_str;
}


fn build_group_pattern(iter: &mut Chars) -> (bool, String) {
    let mut group = String::new();
    let mut positive = true;

    if iter.clone().next().is_some_and(|c| c == '^') {
        positive = false;
        iter.next();
    }

    loop {
        let member = iter.next();
        if member.is_none() {
            panic!("Incomplete character group");
        }
        let member = member.unwrap();
        if member != ']' {
            group.push(member);
            continue;
        }
        break;
    }

    (positive, group)
}

fn match_pattern(input_line: &str, pattern: &str) -> bool {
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
