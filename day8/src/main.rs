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

#[derive(Clone)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Debug, Default)]
struct Tree {
    height: u8,
    scores: [Option<usize>; 4],
}

impl Tree {
    fn is_taller(&self, tree: &Tree) -> bool {
        self.height > tree.height
    }

    fn get_total_score(&self) -> usize {
        self.scores
            .iter()
            .map(|value| match value {
                Some(value) => *value,
                None => 0,
            })
            .product()
    }

    fn increment_score(&mut self, direction: Direction) {
        let set_score = |value: &mut Option<usize>| {
            *value = match value.take() {
                Some(value) => Some(value + 1),
                None => Some(1),
            }
        };
        match direction {
            Direction::Up => set_score(&mut self.scores[0]),
            Direction::Down => set_score(&mut self.scores[1]),
            Direction::Left => set_score(&mut self.scores[2]),
            Direction::Right => set_score(&mut self.scores[3]),
        };
    }

    fn new(height: u8) -> Self {
        Self {
            height,
            scores: Default::default(),
        }
    }

    fn from(value: char) -> Option<Result<Self>> {
        // Only allow digit values
        // Contains is [, [ so we add 1
        const MAX: u8 = b'9' + 1u8;
        const MIN: u8 = b'0';
        let value = value as u8;
        if (MIN..MAX).contains(&value) {
            return Some(Ok(Self::new(value - MIN)));
        } else if value == b'\n' {
            // We ignore new lines
            return None;
        }
        // Any other character is unexpected
        Some(Err(InvalidInput.into()))
    }
}

#[derive(Debug, Default)]
pub struct Forest {
    grid: Vec<Tree>,
    size: usize, // the size of the grid's sides
}

impl Forest {
    fn from(input: String) -> Result<Self> {
        // Make sure the input is a grid
        let row_col_size = input
            .split('\n')
            .filter_map(|line| {
                if line.is_empty() {
                    return None;
                }
                Some(line.len())
            })
            .collect::<Vec<usize>>();

        let size = row_col_size.len();

        if !row_col_size.into_iter().all(|col_size| col_size == size) {
            return Err(InvalidInput.into());
        }

        let grid = input
            .chars()
            .into_iter()
            .filter_map(Tree::from)
            .collect::<Result<Vec<_>>>()?;

        Ok(Self { grid, size })
    }

    // Access an element from the grid
    fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut Tree> {
        self.grid.get_mut(row * self.size + col)
    }

    fn get(&self, row: usize, col: usize) -> Option<&Tree> {
        self.grid.get(row * self.size + col)
    }
}

pub fn get_score(forest: &mut Forest, row: usize, col: usize) -> usize {
    let tree = forest.get(row, col).cloned();
    if tree.is_none() {
        return 0;
    }

    let mut tree = tree.unwrap();

    let mut update_score = |row: usize, col: usize, direction: Direction| {
        if let Some(neighbor) = forest.get(row, col) {
            tree.increment_score(direction);
            if !tree.is_taller(neighbor) {
                return false;
            }
            // Could use the neighbor's score in that direction to skip some trees
        }
        true
    };

    // Left score
    for neighbor_col in (0..col).rev() {
        if !update_score(row, neighbor_col, Direction::Left) {
            break;
        }
    }

    // Right score
    for neighbor_col in col + 1..forest.size {
        if !update_score(row, neighbor_col, Direction::Right) {
            break;
        }
    }

    // Up score
    for neighbor_row in (0..row).rev() {
        if !update_score(neighbor_row, col, Direction::Up) {
            break;
        }
    }

    // Down score
    for neighbor_row in row + 1..forest.size {
        if !update_score(neighbor_row, col, Direction::Down) {
            break;
        }
    }

    let curr_tree = forest.get_mut(row, col).unwrap();
    *curr_tree = tree;
    curr_tree.get_total_score()
}

pub fn solve(mut reader: impl std::io::BufRead) -> Result<usize> {
    let mut input = String::new();
    reader.read_to_string(&mut input)?;

    let mut forest = Forest::from(input)?;

    let range = 0..forest.size;
    range
        .clone()
        .filter_map(|row| {
            range
                .clone()
                .map(|col| get_score(&mut forest, row, col))
                .max()
        })
        .max()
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
