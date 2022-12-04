use std::env;
use std::fs::File;
use std::io::BufReader;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn char_to_priotity(item: char) -> u64 {
    /* Priorities go from a-z to A-Z from 1 to 57. First check the case, then compute the relative offset of the
      the letter to its corresponding A (a and A have the smallest ASCII values), then add the offset to the
      respective priority
    */
    let item = item as u8;
    if item.is_ascii_uppercase() {
        const A_PRIORITY: u64 = 27;
        const A: u8 = b'A';
        assert!(item >= A);
        A_PRIORITY + (item - A) as u64
    } else {
        const A_PRIORITY: u64 = 1;
        const A: u8 = b'a';
        assert!(item >= A);
        A_PRIORITY + (item - A) as u64
    }
}

pub fn find_group_priority(rucksack: String, other_rucksacks: &[String]) -> u64 {
    /* To find the group priority, we must find the common value in all rucksacks and return its priority
     */
    for item in rucksack.chars() {
        let mut item_matched = false;
        for rucksack in other_rucksacks {
            item_matched = false;
            for other_item in rucksack.chars() {
                if item == other_item {
                    item_matched = true;
                    break;
                }
            }

            if !item_matched {
                // item was not found in rucksack, check next item
                break;
            }
        }
        if item_matched {
            dbg!(&item, rucksack, other_rucksacks);
            return char_to_priotity(item);
        }
    }
    0u64
}

pub fn find_priorities(reader: impl std::io::BufRead) -> Result<u64> {
    let mut priority_total = 0u64;
    const CHUNK_SIZE: usize = 3 - 1;
    // Store GROUP_SIZE - 1 lines in a chunk
    let mut chunk: [String; CHUNK_SIZE] = Default::default();
    let mut current_index = 0;

    for line in reader.lines() {
        if current_index == CHUNK_SIZE {
            // We've buffered CHUNK_SIZE lines, we can parse the group
            priority_total += find_group_priority(line?, &chunk[..]);
            current_index = 0;
        } else {
            chunk[current_index] = line?;
            current_index += 1;
        }
    }
    Ok(priority_total)
}

pub fn solve(filename: String) -> Result<u64> {
    find_priorities(BufReader::new(File::open(filename)?))
}

fn main() -> Result<()> {
    println!(
        "{}",
        solve(env::args().nth(1).expect("usage: <bin> <filename>"))?
    );
    Ok(())
}
