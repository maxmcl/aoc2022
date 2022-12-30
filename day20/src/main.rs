use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

type ElvishFile = Vec<isize>;

fn prepare() -> ElvishFile {
    let reader = BufReader::new(
        File::open(env::args().nth(1).expect("usage: <bin> <filename>"))
            .expect("Failed to open file"),
    );
    reader
        .lines()
        .filter_map(|line| {
            let line = line.expect("Invalid line");
            if line.is_empty() {
                return None;
            }
            Some(line.parse().expect("Failed to parse number"))
        })
        .collect()
}

// Values are not unique so we need to work for it
#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
struct Value {
    index: usize, // the original index, used to uniquely identify
    value: isize,
}

fn mix(file: ElvishFile) -> ElvishFile {
    const DECRYPTION_KEY: isize = 811589153;
    let file = file
        .into_iter()
        .enumerate()
        .map(|(index, value)| Value {
            index,
            value: value * DECRYPTION_KEY,
        })
        .collect::<Vec<_>>();

    let mut pos_to_value: HashMap<usize, Value> =
        HashMap::from_iter(file.clone().into_iter().map(|value| (value.index, value)));

    let mut value_to_pos: HashMap<Value, usize> = HashMap::from_iter(
        pos_to_value
            .clone()
            .into_iter()
            .map(|(index, value)| (value, index)),
    );
    let input_len = file.len();

    let collect = |pos_to_value: &HashMap<usize, Value>| -> Vec<_> {
        // Create the mixed input by replacing the indices in order
        let mut mixed = vec![];
        for index in 0..input_len {
            mixed.push(pos_to_value[&index].value);
        }

        mixed
    };

    for _ in 0..10 {
        for value in &file {
            // Get the index of the current value in the partially mixed input
            let mixed_index = value_to_pos[&value];

            // Compute the new index from the mixed index and value
            // If the shift is negative, we insert BEFORE new_mixed_index
            let new_mixed_index =
                (mixed_index as isize + value.value).rem_euclid(input_len as isize - 1) as usize;

            let mut range: Box<dyn Iterator<Item = usize>> =
                Box::new(mixed_index + 1..new_mixed_index + 1);
            let mut offset = -1;
            if new_mixed_index < mixed_index {
                range = Box::new((new_mixed_index..mixed_index).rev());
                offset = 1;
            }

            for shifted_index in range {
                let shifted_value = pos_to_value[&shifted_index];
                let shifted_index = (shifted_index as isize + offset) as usize;

                pos_to_value.insert(shifted_index, shifted_value);
                value_to_pos.insert(shifted_value, shifted_index);
            }
            pos_to_value.insert(new_mixed_index, *value);
            value_to_pos.insert(*value, new_mixed_index);
        }
    }

    collect(&pos_to_value)
}

fn main() {
    let mixed_file = mix(prepare());
    let zero_position = mixed_file.iter().position(|value| value == &0).unwrap();

    let get_at_position =
        |position: usize| mixed_file[(position + zero_position) % mixed_file.len()];
    let pos1 = get_at_position(1000);
    let pos2 = get_at_position(2000);
    let pos3 = get_at_position(3000);

    println!("{} + {} + {} = {}", pos1, pos2, pos3, pos1 + pos2 + pos3);
}
