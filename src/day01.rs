use std::collections::HashMap;

struct Freqs {
    n: i32,
    frequency: i32,
}

pub fn day01(input: Vec<i32>) -> i32 {
    let mut frequencies: HashMap<i32, i32> = HashMap::new();
    for n in input {
        let new_count = match frequencies.get(&n) {
            Some(c) => c + 1,
            None => 1,
        };

        frequencies.insert(n, new_count);
    }

    let pairs = frequencies.iter().map(|x| Freqs { n: x.0.clone(), frequency: x.1.clone() });

    let mut by_frequency: Vec<Freqs> = pairs.collect();
    by_frequency.sort_by_key(|x| x.frequency);
    by_frequency.reverse();

    let result = by_frequency[0].n * by_frequency[1].n * by_frequency[2].n;

    return result;
}

pub fn day01_part2(input: Vec<i32>) -> i32 {
    let mut frequencies: HashMap<i32, i32> = HashMap::new();
    for n in input {
        let new_count = match frequencies.get(&n) {
            Some(c) => c + 1,
            None => 1,
        };

        frequencies.insert(n, new_count);
    }

    let pairs = frequencies.iter().map(|x| Freqs { n: x.0.clone(), frequency: x.1.clone() });

    let mut by_frequency: Vec<Freqs> = pairs.collect();
    by_frequency.sort_by_key(|x| x.frequency);
    // by_frequency.reverse();      // <---- Literally the only difference

    let result = by_frequency[0].n * by_frequency[1].n * by_frequency[2].n;

    return result;
}

