use std::env;
use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader, Lines};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, Clone)]
struct InvalidInput;

impl fmt::Display for InvalidInput {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Invalid input")
    }
}

impl std::error::Error for InvalidInput {}

pub trait HasSize {
    fn size(&self) -> u64;
}

impl fmt::Debug for dyn HasSize {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "HasSize: {}", self.size())
    }
}

type SizedContent = Box<dyn HasSize>;

#[derive(Debug, Default)]
struct ElvishFolder {
    name: String,
    contents: Vec<SizedContent>,
}

impl HasSize for ElvishFolder {
    fn size(&self) -> u64 {
        self.contents.iter().map(|content| content.size()).sum()
    }
}

impl ElvishFolder {
    fn new(name: &str) -> Self {
        let temp = Self {
            name: name.to_owned(),
            contents: Default::default(),
        };
        dbg!(&temp);
        temp
    }

    fn find_dirs_larger_than(&self, size: u64) -> Vec<SizedContent> {
        Default::default()
    }

    fn add(&mut self, content: impl HasSize + 'static) {
        self.contents.push(Box::new(content));
    }
}

fn parse(lines: &mut Lines<impl BufRead>) -> Result<Vec<ElvishFolder>> {
    let mut stack: Vec<ElvishFolder> = Default::default();

    // TODO: rewrite with object methods?
    for line in lines {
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
                            let folder_to_add = stack.pop().ok_or(InvalidInput)?;
                            // Add folder_to_add to the last folder on the stack
                            stack
                                .last_mut()
                                .map(|folder| folder.add(folder_to_add))
                                .ok_or(InvalidInput)?;
                        }

                        Some(name) => {
                            // Enter new directory
                            stack.push(ElvishFolder::new(name));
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
                splits
                    .next()
                    .and_then(|name| {
                        stack
                            .last_mut()
                            .map(|folder| folder.add(ElvishFile::new(name, size)))
                    })
                    .ok_or(InvalidInput)?
            }

            _ => return Err(InvalidInput.into()),
        }
    }

    dbg!(&stack);
    Ok(stack)
}

#[derive(Debug)]
struct ElvishFile {
    name: String,
    size: u64,
}

impl HasSize for ElvishFile {
    fn size(&self) -> u64 {
        self.size
    }
}

impl ElvishFile {
    fn new(name: &str, size: u64) -> Self {
        let temp = Self {
            name: name.to_owned(),
            size,
        };
        dbg!(&temp);
        temp
    }
}

pub fn solve(reader: impl std::io::BufRead, size: u64) -> Result<u64> {
    Ok(parse(&mut reader.lines())?
        .first()
        .ok_or(InvalidInput)?
        .find_dirs_larger_than(size)
        .iter()
        .map(|sized| sized.size())
        .sum())
}

fn main() -> Result<()> {
    println!(
        "{}",
        solve(
            BufReader::new(File::open(
                env::args().nth(1).expect("usage: <bin> <filename>")
            )?),
            10000
        )?
    );
    Ok(())
}
