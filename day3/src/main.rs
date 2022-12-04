use std::collections::HashSet;
use std::env;
use std::fs::File;
use std::io::BufReader;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Rucksack = HashSet<char>;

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

pub fn find_priorities(reader: impl std::io::BufRead) -> Result<u64> {
    let mut priority_total = 0u64;
    const GROUP_SIZE: usize = 3;
    let mut current_size = 1;
    let mut group_intersection = Rucksack::default();

    // No method to read in a hash set?
    for line in reader.lines() {
        // The current rucksack
        let rucksack = Rucksack::from_iter(line?.chars());

        if group_intersection.is_empty() {
            // Initialize from the first line of the group
            group_intersection = rucksack;
        } else {
            // Only keep items found in the current rucksack
            group_intersection.retain(|e| rucksack.contains(e));
        }

        if current_size == GROUP_SIZE {
            // We have parsed a group, check if we have exactly one item
            priority_total += group_intersection
                .drain()
                .next()
                .map_or(0, char_to_priotity);
            current_size = 0;
        }
        current_size += 1;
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
