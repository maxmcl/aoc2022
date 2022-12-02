use std::collections::BinaryHeap;
use std::env;
use std::fs::File;
use std::io::BufReader;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn find_max_calories(reader: impl std::io::BufRead, n_largest: usize) -> Result<i64> {
    let mut current_total = 0i64;
    let mut max_calories = BinaryHeap::with_capacity(n_largest + 1);

    for line in reader.lines() {
        let line = line?;

        if line.is_empty() {
            // Max heap, push the -value to pop the min out
            max_calories.push(-current_total);
            current_total = 0;
            if max_calories.len() > n_largest {
                // We stored n_largest + 1, pop the smallest value
                max_calories.pop();
            }
        } else {
            current_total += line.parse::<i64>()?;
        }
    }

    // Revert to a positive value
    Ok(-(max_calories.into_iter().sum::<i64>()))
}

pub fn solve(filename: String, n_largest: usize) -> Result<i64> {
    find_max_calories(BufReader::new(File::open(filename)?), n_largest)
}

fn main() -> Result<()> {
    println!(
        "{}",
        solve(env::args().nth(1).expect("usage: <bin> <filename>"), 3)?
    );
    Ok(())
}
