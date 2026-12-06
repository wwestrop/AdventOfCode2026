use std::str::FromStr;

pub fn linewise_parser<T>(parser: impl Fn(&str) -> T) -> impl Fn(&str) -> Vec<T> {
    // TODO why move?
    move |input: &str| input.lines().filter(|s| !s.is_empty()) .map(&parser).collect()
}

pub fn parse_int(input: &str) -> i32 {
    i32::from_str(input).unwrap()
}

pub fn parse_chars(input: &str) -> Vec<char> {
    return input.chars().collect();
}

pub fn parse_comma_separated<T>(parser: impl Fn(&str) -> T) -> impl Fn(&str) -> Vec<T> {
    move |input: &str| input.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).map(&parser).collect()
}
