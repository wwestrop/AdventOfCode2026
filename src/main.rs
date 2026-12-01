extern crate core;

use std::fmt::Display;
use std::fs;
use std::path::PathBuf;
use pad::{Alignment, PadStr};
use crate::parser::{linewise_parser, parse_int};

mod parser;
mod day01;

fn main() {
    println!("\n    ___         ______  ___   ____ ___   _____
   /   | ____  / ____/ |__ \\ / __ \\__ \\ / ___/
  / /| |/ __ \\/ /      __/ // / / /_/ // __ \\
 / ___ / /_/ / /___   / __// /_/ / __// /_/ /
/_/  |_\\____/\\____/  /____/\\____/____/\\____/\n\n\n");

    run_day(1, linewise_parser(parse_int), day01::day01);
}

fn run_day<T, U: Display>(day: u8, parser: impl Fn(&str) -> T, solution: fn (T) -> U) {
    let day = day.to_string().pad(2, '0', Alignment::Right, false);

    run_day_part(&day, "sample", &parser, solution);
    run_day_part(&day, "part 1", &parser, solution);

    print!("\n-----------------------");
}

fn run_day_part<T, U: Display>(day: &str, part: &str, parser: impl Fn(&str) -> T, solution: fn (T) -> U) -> U {
    let file_path = get_file_path(&day, part);
    let raw_input = fs::read_to_string(file_path).unwrap();
    let input = parser(&raw_input);
    let output = solution(input);

    print!("Day {day}, {part}  ->  ");
    println!("{output}");

    return output;
}

fn get_file_path(day: &str, file: &str) -> PathBuf {
    let dir_suffix = day.to_string().pad(2, '0', Alignment::Right, false);

    let file_path = fs::canonicalize(format!("input/day{dir_suffix}/{file}.txt")).unwrap();
    return file_path;
}
