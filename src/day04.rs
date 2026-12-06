use std::cmp::min;
use substring::Substring;

pub fn day04(input: Vec<String>) -> u16 {
    let mut acc = 0;

    for barcode in input {
        acc += get_shortest_repeatable_instruction(&barcode).len() as u16;
    }

    return acc;
}

pub fn day04_part2(input: Vec<String>) -> u16 {
    let s = input.join("");

    return get_shortest_repeatable_instruction(&s).len() as u16;
}

fn get_shortest_repeatable_instruction(barcode: &str) -> String {
    for i in 0..barcode.len() - 1 {
        let prefix = barcode.substring(0, i + 1);

        if is_repeatable(barcode, i + 1) {
            return prefix.to_string();
        }
        // let repeatable_prefix = get_repeatable_prefix(&barcode, &prefix);
        // if repeatable_prefix.is_some() {
        //     return repeatable_prefix.unwrap().to_string();      // TODO be nice if flow analysis could see that .is_some() was checked for
        // }
    }

    // once we reach the halfway point, there's nothing to repeat, the minimum length is the same length as the whole barcode
    return barcode.to_string();
}

// TODO explain to me how all these references work.
// TODO         I am passed a string reference
// TODO         I chunk it, again, returning references into that original string
// TODO         How do we know, that the owned String underlying those references is still in scope?
fn is_repeatable(barcode: &str, prefix_size: usize) -> bool {
    let chunks = chunk_string(barcode, prefix_size);

    // for each position in the prefix.....
    for i in 0..prefix_size {
        // check if all chunks contain the same letter in that position (? excepted)
        // OR, the chunk does not contain that offset (the final chunk may be smaller)
        if !all_match_at_offset(&chunks, i) {
            return false;
        }

        // TODO why is `c` a double refernce &&
        // TODO when it can be written out long-hand in all_match_at_offset
        // if !chunks.iter().all(|c| c == '?' || c == prefix.chars().nth(i)) {
        //     return false
        // }
    }

    return true;
}

fn all_match_at_offset(chunks: &Vec<&str>, offset: usize) -> bool {
    let mut character_to_match = chunks[0].chars().nth(offset).unwrap();
    for chunk in chunks {
        if offset > chunk.len() - 1 {
            // this chunk isn't that big, therefore this will get truncated and doesn't count towards the final barcode
            continue;
        }

        let this_chunk_char = chunk.chars().nth(offset).unwrap();
        if character_to_match == '?' {
            character_to_match = this_chunk_char;
        }

        if this_chunk_char != '?' && this_chunk_char != character_to_match {
            return false;
        }
    }

    return true;
}

fn chunk_string(s: &str, chunk_size: usize) -> Vec<&str> {
    let mut result = vec![];

    let mut start_index = 0;
    let mut end_index = chunk_size;
    while start_index < s.len() {
        result.push(s.substring(start_index, min(end_index, s.len())));

        start_index += chunk_size;
        end_index += chunk_size;
    }

    return result;
}