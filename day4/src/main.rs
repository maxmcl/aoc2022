use std::env;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::str::FromStr;

type BoxedError = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, BoxedError>;

struct Assignment {
    start: u16,
    end: u16,
}

impl Assignment {
    pub fn contains(&self, other: &Self) -> bool {
        self.start <= other.start && self.end >= other.end
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        !(self.end < other.start || other.end < self.start)
    }
}

impl FromStr for Assignment {
    type Err = BoxedError;

    fn from_str(line: &str) -> Result<Self> {
        /* Format is {number}-{number}
         */
        match line.find('-') {
            Some(index) => Ok(Self {
                start: line[..index].parse::<u16>()?,
                end: line[index + 1..].parse::<u16>()?,
            }),
            _ => Err(InvalidAssignmentPair.into()),
        }
    }
}

#[derive(Debug, Clone)]
struct InvalidAssignmentPair;

impl fmt::Display for InvalidAssignmentPair {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Invalid assignment pair format")
    }
}

impl std::error::Error for InvalidAssignmentPair {}

struct AssignmentPair {
    first: Assignment,
    last: Assignment,
}

impl AssignmentPair {
    pub fn has_contained_assignment(&self) -> bool {
        self.first.contains(&self.last) || self.last.contains(&self.first)
    }

    pub fn has_overlapping_assignments(&self) -> bool {
        self.first.overlaps(&self.last)
    }
}

impl FromStr for AssignmentPair {
    type Err = BoxedError;

    fn from_str(line: &str) -> Result<Self> {
        /* Format is {assignment},{assignment}
         */
        match line.find(',') {
            Some(index) => Ok(Self {
                first: Assignment::from_str(&line[..index])?,
                last: Assignment::from_str(&line[index + 1..])?,
            }),
            _ => Err(InvalidAssignmentPair.into()),
        }
    }
}

fn solve(reader: impl std::io::BufRead) -> Result<usize> {
    Ok(reader
        .lines()
        .filter_map(|line| match line {
            Ok(line) => AssignmentPair::from_str(&line).ok(),
            _ => None,
        })
        .filter(|pair| pair.has_overlapping_assignments())
        .count())
}

fn main() -> Result<()> {
    println!(
        "{}",
        solve(BufReader::new(File::open(
            env::args().nth(1).expect("usage: <bin> <filename>")
        )?))?
    );
    Ok(())
}
