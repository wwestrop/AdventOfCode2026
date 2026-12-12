use std::collections::{HashMap, HashSet};
use std::task::ready;
use crate::util::Point;

#[derive(Clone)]
pub enum Instruction {
    Absolute{name: String, at: Point},
    Relative{name: String, from: String, offset: Point},
    Between{name: String, a: String, b: String},
}

impl Instruction {
    // Rust doesn't seem to allow typescript-style narrowing to a common field (name)
    fn name(&self) -> &str {
        match self {
            Instruction::Absolute { name, .. } => name,
            Instruction::Relative { name, .. } => name,
            Instruction::Between { name, .. } => name,
        }
    }
}

pub fn day07(input: Vec<Instruction>) -> Point {
    let mut resolved: HashMap<String, Point> = HashMap::new();

    resolve_positions_driver(&input, &mut resolved);

    return resolved["SHOVEL"].clone();
}

fn resolve_positions_driver(input: &Vec<Instruction>, resolved: &mut HashMap<String, Point>) {
    let mut num_resolved: usize = 1000000000000;
    while num_resolved != resolved.len() {
        // This is less efficient because the input repeatedly processes instructions it's already done
        // But I've gotten pretty fed up with day 7, lots of sudden complexities that I didn't have on earlier days
        num_resolved = resolved.len();
        resolve_positions(input, resolved);
    }
}

fn resolve_positions(input: &Vec<Instruction>, resolved: &mut HashMap<String, Point>) {
    for instr in input {
        match instr {
            Instruction::Absolute { name, at } => {
                resolved.insert(name.clone(), at.clone());      // TODO avoid the clone() ?
            },
            Instruction::Relative {name, offset, from} => {
                if resolved.contains_key(from) {
                    let r = resolved[from].clone() + offset;
                    resolved.insert(name.clone(), r);
                }
            },
            Instruction::Between {name, a, b} => {
                if resolved.contains_key(a) && resolved.contains_key(b) {
                    let a = resolved[a].clone();
                    let b = resolved[b].clone();
                    resolved.insert(name.clone(), Point::new(a.x() + (b.x() - a.x()) / 2, a.y() + (b.y() - a.y()) / 2));
                }
            }
        }
    }
}

pub fn parse_instruction(input: &str) -> Instruction {
    if input.contains(" is at ") {
        let parts: Vec<&str> = input.split(" is at ").collect();

        return Instruction::Absolute {
            name: String::from(parts[0]),
            at: Point::parse(parts[1])
        };
    }
    else if input.contains(" from ") {
        let parts: Vec<&str> = input.split(" from ").collect();
        let left_parts: Vec<&str> = parts[0].split(" is ").collect();

        return Instruction::Relative {
            name: String::from(left_parts[0]),
            offset: Point::parse(left_parts[1]),
            from: String::from(parts[1]),
        };
    }
    else {
        let parts: Vec<&str> = input.split(" is between ").collect();
        let right_parts: Vec<&str> = parts[1].split(" and ").collect();

        return Instruction::Between {
            name: String::from(parts[0]),
            a: String::from(right_parts[0]),
            b: String::from(right_parts[1]),
        }
    }
}