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

#[derive(Debug, Default)]
pub struct ElvishFolder {
    size: u64,
}

impl ElvishFolder {
    fn add_size(&mut self, size: u64) {
        self.size += size;
    }
}

pub fn parse(reader: impl std::io::BufRead) -> Result<Vec<ElvishFolder>> {
    let mut stack: Vec<ElvishFolder> = Default::default();
    let mut folders: Vec<ElvishFolder> = Default::default();

    // TODO: rewrite with object methods?
    for line in reader.lines() {
        let line = line?;
        let mut splits = line.split(' ');
        match splits.next() {
            Some("$") => {
                // shell command
                match splits.next() {
                    Some("ls") => (),

                    Some("cd") => match splits.next() {
                        Some("..") => {
                            // Go back
                            let child_folder = stack.pop().ok_or(InvalidInput)?;
                            // Add child_folder to the last folder on the stack
                            stack
                                .last_mut()
                                .map(|folder| folder.add_size(child_folder.size))
                                .ok_or(InvalidInput)?;
                            folders.push(child_folder)
                        }

                        Some(_) => {
                            // Enter new directory
                            stack.push(Default::default());
                        }

                        // TODO: error reason
                        _ => return Err(InvalidInput.into()),
                    },

                    _ => return Err(InvalidInput.into()),
                }
            }

            Some("dir") => {}

            Some(size) => {
                let size = size.parse::<u64>()?;
                stack
                    .last_mut()
                    .map(|folder| folder.add_size(size))
                    .ok_or(InvalidInput)?;
            }

            _ => return Err(InvalidInput.into()),
        }
    }

    // It's not guaranteed we cd back to the root, so we collapse the stack into the root
    while let Some(child_folder) = stack.pop() {
        if let Some(folder) = stack.last_mut() {
            folder.add_size(child_folder.size);
        }
        folders.push(child_folder);
    }

    Ok(folders)
}

pub fn solve(reader: impl std::io::BufRead) -> Result<u64> {
    const SYSTEM_SIZE: u64 = 70000000;
    const UPDATE_SIZE: u64 = 30000000;
    let folders = parse(reader)?;

    let used_size: u64 = folders.last().ok_or(InvalidInput)?.size;
    let free_size = SYSTEM_SIZE.checked_sub(used_size).ok_or(InvalidInput)?;
    let min_delete_size = UPDATE_SIZE.checked_sub(free_size);

    if min_delete_size.is_none() {
        return Ok(0u64);
    }

    let min_delete_size = min_delete_size.unwrap();

    folders
        .iter()
        .filter_map(|folder| {
            if folder.size >= min_delete_size {
                return Some(folder.size);
            }
            None
        })
        .min()
        .ok_or(InvalidInput.into())
}

fn main() -> Result<()> {
    println!(
        "{}",
        solve(BufReader::new(File::open(
            env::args().nth(1).expect("usage: <bin> <filename>")
        )?),)?
    );
    Ok(())
}
