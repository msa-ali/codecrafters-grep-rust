#[derive(Debug)]
pub enum Pattern {
    Literal(char),
    Digit,
    Alphanumeric,
    Group(bool, String),
    StartsWith(String),
    EndsWith(String),
    OneOrMore(char),
    ZeroOrMore(char),
    Wildcard,
    Or(Vec<String>)
}