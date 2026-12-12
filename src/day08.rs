use substring::Substring;

pub struct Input {
    seed: String,
    start: usize,
    len: usize,
}

pub fn day08(input: Input) -> String {
    let expand_until: usize = input.start as usize + input.len as usize;
    let mut s = String::from(input.seed);

    let mut i = 1;
    while s.len() < expand_until {
        let slice_to_reverse: Vec<char> = s.substring(i - 1, i + i - 1).chars().rev().collect();

        for j in slice_to_reverse {
            s.push(j);
        }

        i += 1;
    }

    let result = s.substring(input.start - 1, input.start + input.len - 1);
    return result.to_string();
}

pub fn parse_input(input: &str) -> Input {
    let lines: Vec<&str> = input.lines()
        .map(|x| x.split(": ").nth(1).unwrap())
        .collect();
    return Input {
        seed: String::from(lines[0]),
        start: str::parse(lines[1]).unwrap(),
        len: str::parse(lines[2]).unwrap(),
    };
}