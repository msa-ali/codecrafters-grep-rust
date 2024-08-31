use std::str::Chars;
use super::pattern::Pattern;

pub fn build_patterns(pattern: &str) -> Vec<Pattern> {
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