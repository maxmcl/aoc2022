use std::collections::HashSet;
use std::env;
use std::fmt;
use std::fs::File;
use std::io::BufReader;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, Clone)]
struct InvalidInput;

impl fmt::Display for InvalidInput {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Invalid input")
    }
}

impl std::error::Error for InvalidInput {}

pub fn solve(mut reader: impl std::io::BufRead, key_size: usize) -> Result<usize> {
    let mut input = String::new();
    reader.read_to_string(&mut input)?;
    let bytes = input.as_bytes();

    if bytes.is_empty() {
        return Err(InvalidInput.into());
    }

    let mut unique = HashSet::with_capacity(key_size);
    let mut start = 0usize;
    let mut end = start;

    while end < bytes.len() {
        while unique.contains(&(bytes[end] as char)) && start <= end {
            // We need to find key_size unique values. We are sitting on a duplicate key. While one
            // of the previous keys is still in the slice, we won't have a solution
            unique.remove(&(bytes[start] as char));
            start += 1;
        }

        unique.insert(bytes[end] as char);

        if end - start == key_size - 1 {
            // By construction, if our slice is key_size long we found the solution
            break;
        } else {
            // Our slice is smaller than key_size, expand it
            end += 1
        }
    }
    if unique.len() == key_size {
        // Do not forget that pesky +1 offset to map from index to position
        return Ok(end + 1);
    }
    Err(InvalidInput.into())
}

fn main() -> Result<()> {
    println!(
        "{}",
        solve(
            BufReader::new(File::open(
                env::args().nth(1).expect("usage: <bin> <filename>")
            )?),
            14
        )?
    );
    Ok(())
}
