use std::collections::HashSet;
use substring::Substring;

#[derive(Copy, Clone)]
pub enum MicrowaveButton {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    ToOctal,
    Backspace
}

pub fn day05(input: Vec<MicrowaveButton>) -> u64 {

    // generate every sequence of button pushes (up to 3 buttons)
    let button_sequences = generate_button_sequences(&input);

    // compute the value of each button sequence, take the unique outputs
    let mut outcomes: HashSet<u64> = HashSet::new();
    for s in button_sequences {
        outcomes.insert(compute_value(&s));
    }

    let mut acc = 0;
    for o in outcomes {
        acc += o;
    }
    return acc;
}

fn compute_value(button_sequence: &Vec<MicrowaveButton>) -> u64 {
    let mut acc: u64 = 0;

    for &b in button_sequence {
        acc = match b {
            MicrowaveButton::Append(i) => append(acc, i),
            MicrowaveButton::Multiply(i) => acc * i as u64,
            MicrowaveButton::Divide(i) => acc / i as u64,
            MicrowaveButton::Replace(i, j) => replace(acc, i, j),
            MicrowaveButton::ToOctal => to_octal(acc),
            MicrowaveButton::Backspace => acc / 10,
        }
    }

    return acc;
}

fn to_octal(acc: u64) -> u64 {
    let o = format!("{acc:o}");
    // let p = str::parse::<u64>(&o).unwrap();
    // return p;

    return o.parse().unwrap();
}

fn append(acc: u64, i: u8) -> u64 {
    let mut s = acc.to_string();
    s.push_str(&i.to_string());
    let p = str::parse::<u64>(&s).unwrap();

    return p;
}

fn replace(acc: u64, i: u8, j: u8) -> u64 {
    let mut s = acc.to_string();
    let i = i.to_string();
    let j = j.to_string();

    let r= s.replace(&i, &j);
    let p = str::parse::<u64>(&r).unwrap();

    return p;
}

fn generate_button_sequences(buttons: &Vec<MicrowaveButton>) -> Vec<Vec<MicrowaveButton>> {
    let mut sequences: Vec<Vec<MicrowaveButton>> = vec![];

    // 0 button sequence gives 0 output
    sequences.push(vec![]);

    // return sequences of length 1 (ie return each button)
    for b in buttons {
        sequences.push(vec![b.clone()]);
    }

    // then all of len 2 & len 3
    sequences.extend(generate_button_sequences_of_length_2(&buttons));
    sequences.extend(generate_button_sequences_of_length_3(&buttons));

    // O(n^3), I'm thinking - so clearly part 2 is going to be "now the elves want eleventeen button presses!!!!"

    return sequences;
}

pub fn generate_button_sequences_of_length_2(buttons: &Vec<MicrowaveButton>) -> Vec<Vec<MicrowaveButton>> {
    let mut button_sequences: Vec<Vec<MicrowaveButton>> = vec![];

    for i in 0..buttons.len() {
        for j in 0..buttons.len() {
            button_sequences.push(vec![buttons[i], buttons[j]]);
        }
    }

    return button_sequences;
}

pub fn generate_button_sequences_of_length_3(buttons: &Vec<MicrowaveButton>) -> Vec<Vec<MicrowaveButton>> {
    let mut button_sequences: Vec<Vec<MicrowaveButton>> = vec![];

    for i in 0..buttons.len() {
        for j in 0..buttons.len() {
            for k in 0..buttons.len() {
                button_sequences.push(vec![buttons[i], buttons[j], buttons[k]]);
            }
        }
    }

    return button_sequences;
}

pub fn parse_microwave_buttons(input: &str) -> Vec<MicrowaveButton> {
    return input
        .split(" ")
        .map(|b| b.substring(1, b.len() - 1))
        .map(map_button)
        .collect();
}

fn map_button(input: &str) -> MicrowaveButton {
    return match input.chars().nth(0).unwrap() {
        '*' => MicrowaveButton::Multiply(parse_operand(input)),
        '/' => MicrowaveButton::Divide(parse_operand(input)),
        'o' => MicrowaveButton::ToOctal,
        'b' => MicrowaveButton::Backspace,
        _ => if input.contains("->") {
            return MicrowaveButton::Replace(parse_operands(&input).0, parse_operands(&input).1)     // TODO this a bit ugly
        } else {
            return MicrowaveButton::Append(parse_operand(input))
        }
    }
}

fn parse_operand(input: &str) -> u8 {
    return match input.chars().nth(0).unwrap() {
        '*' => input.substring(1, input.len()).parse().unwrap(),
        '/' => input.substring(1, input.len()).parse().unwrap(),
        _ =>  input.parse().unwrap()
    }
}

fn parse_operands(input: &str) -> (u8, u8) {
    let parts: Vec<&str> = input.split("->").collect();

    return (parts[0].parse().unwrap(), parts[1].parse().unwrap());
}