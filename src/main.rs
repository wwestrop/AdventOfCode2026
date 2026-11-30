use std::fs;
use pad::{Alignment, PadStr};
use crate::parser::{linewise_parser, parse_comma_separated, parse_int};

mod parser;
mod day01;

fn main() {
    println!("\n    ___         ______  ___   ____ ___   _____
   /   | ____  / ____/ |__ \\ / __ \\__ \\ / ___/
  / /| |/ __ \\/ /      __/ // / / /_/ // __ \\
 / ___ / /_/ / /___   / __// /_/ / __// /_/ /
/_/  |_\\____/\\____/  /____/\\____/____/\\____/\n\n\n");

    run_day(1, linewise_parser(parse_comma_separated(parse_int)), day01::day01);
}

fn run_day<T, U>(day: u8, parser: impl Fn(&str) -> T, solution: fn (T) -> U) {
    let dir_suffix = day.to_string().pad(2, '0', Alignment::Right, false);

    let file_path = fs::canonicalize(format!("input/day{dir_suffix}/part1.txt")).unwrap();
    let raw_input = fs::read_to_string(file_path).unwrap();

    let input = parser(&raw_input);

    print!("Day {dir_suffix}  ->  ");
    let output = solution(input);
    println!();
}
