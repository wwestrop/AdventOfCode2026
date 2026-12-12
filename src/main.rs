extern crate core;

use std::fmt::Display;
use std::fs;
use std::path::PathBuf;
use pad::{Alignment, PadStr};
use crate::parser::{linewise_parser, parse_chars, parse_int};
use crate::util::grid::Grid;

mod parser;
mod day01;
mod day02;
mod day03;
mod util;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;

fn main() {
    println!("\n    ___         ______  ___   ____ ___   _____
   /   | ____  / ____/ |__ \\ / __ \\__ \\ / ___/
  / /| |/ __ \\/ /      __/ // / / /_/ // __ \\
 / ___ / /_/ / /___   / __// /_/ / __// /_/ /
/_/  |_\\____/\\____/  /____/\\____/____/\\____/\n\n");

    run_day(1, linewise_parser(parse_int), day01::day01, Some(day01::day01_part2));
    run_day(2, parse_chars, day02::day02, None);
    run_day(3, Grid::parse, day03::day03, None);
    run_day(4, linewise_parser(|s| s.to_string()), day04::day04, Some(day04::day04_part2));     // TODO to_string() is duplicating up the memory
    run_day(5, day05::parse_microwave_buttons, day05::day05, None);
    run_day(6, linewise_parser(day06::parse_graph_edges), day06::day06, None);
    run_day(7, linewise_parser(day07::parse_instruction), day07::day07, None);
    run_day(8, day08::parse_input, day08::day08, None);
}

fn run_day<T, U: Display>(day: u8, parser: impl Fn(&str) -> T, solution: fn (T) -> U, solution2: Option<fn (T) -> U>) {
    let day = day.to_string().pad(2, '0', Alignment::Right, false);

    run_day_part(&day, "sample", "sample", &parser, solution);
    run_day_part(&day, "part 1", "input", &parser, solution);

    if solution2.is_some() {
        run_day_part(&day, "part 2", "input", &parser, solution2.unwrap());
    }

    println!("\n-----------------------");
}

// TODO raw_input is String, but I return &str - how does this not get free'd
fn get_input<T>(day: &str, file: &str, parser: impl Fn(&str) -> T) -> T {
    let file_path = get_file_path(&day, file);
    let raw_input = fs::read_to_string(file_path).unwrap();

    if raw_input.trim().ends_with("min") {
        panic!("You have copied the reading time overlay into your puzzle input");        // This catches me out once or twice every year
    }

    let input = parser(&raw_input);

    return input;
}

fn run_day_part<T, U: Display>(day: &str, part: &str, file: &str, parser: impl Fn(&str) -> T, solution: fn (T) -> U) -> U {
    let input = get_input(day, file, parser);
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
