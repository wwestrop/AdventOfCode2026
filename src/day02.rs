use std::collections::{HashMap, HashSet};

#[derive(Hash)]
#[derive(Eq)]
#[derive(PartialEq)]
#[derive(Debug)]
struct FromToPair {
    from: char,
    to: char,
}

pub fn day02(input: Vec<char>) -> u64 {
    let mut pointer = 'r';

    let mut cached: HashMap<FromToPair, u8> = HashMap::new();
    let mut acc: u64 = 0;

    for next_waypoint in input {
        let operation = FromToPair {from: pointer, to: next_waypoint};
        let mut dist = 0;
        if cached.contains_key(&operation) {
            dist = cached[&operation];
        } else {
            dist = compute_distance(pointer, next_waypoint);
            cached.insert(operation, dist);
        }

        acc += dist as u64;
        pointer = next_waypoint;
    }

    return acc;
}

fn compute_distance(from: char, to: char) -> u8 {
    let indices = HashMap::<char, u8>::from([
        ('r', 1),
        ('o', 2),
        ('y', 3),
        ('g', 4),
        ('b', 5),
        ('v', 6),
    ]);

    return if from == to {
        6
    } else if indices[&to] > indices[&from] {
        indices[&to] - indices[&from]
    } else {
        6 - (indices[&from] - indices[&to])
    }
}