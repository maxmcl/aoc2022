use std::collections::HashSet;
use std::env;
use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::Index;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, Clone)]
struct InvalidInput;

impl fmt::Display for InvalidInput {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Invalid input")
    }
}

impl std::error::Error for InvalidInput {}

#[derive(Debug)]
struct Grid {
    buffer: Vec<u8>,
    start: usize,
    end: usize,
    n_cols: usize,
}

impl Grid {
    fn new(mut reader: impl BufRead) -> Result<Self> {
        let mut buf = String::new();
        reader.read_to_string(&mut buf)?;

        let grid: Vec<Vec<char>> = buf
            .split('\n')
            .filter_map(|line| {
                let line = line.chars().collect::<Vec<char>>();
                if line.is_empty() {
                    return None;
                }
                Some(line)
            })
            .collect::<Vec<_>>();

        if grid.is_empty() {
            return Err(InvalidInput.into());
        }

        let n_rows = grid.len();
        let n_cols = grid.index(0).len();
        if !grid
            .iter()
            .map(|cols| cols.len())
            .all(|n_col| n_col == n_cols)
        {
            return Err(InvalidInput.into());
        }
        // The grid is square

        // Convert chars to u8, looking for the start and end
        let mut buffer: Vec<u8> = Vec::with_capacity(n_rows * n_cols);
        let mut start = None;
        let mut end = None;
        let push_as_u8 = |value: char, buffer: &mut Vec<u8>| buffer.push(value as u8 - b'a' + 1);
        for row in grid.into_iter() {
            for value in row.into_iter() {
                match value {
                    'S' => {
                        if start.is_some() {
                            panic!("Found start 'S' value more than once");
                        }
                        // Index is one before the len
                        start = Some(buffer.len());
                        push_as_u8('a', &mut buffer);
                    }
                    'E' => {
                        if end.is_some() {
                            panic!("Found end 'E' value more than once");
                        }
                        end = Some(buffer.len());
                        push_as_u8('z', &mut buffer);
                    }
                    'a'..='z' => push_as_u8(value, &mut buffer),
                    _ => panic!("Invalid value: {}", value),
                }
            }
        }

        Ok(Self {
            buffer,
            start: start.ok_or(InvalidInput)?,
            end: end.ok_or(InvalidInput)?,
            n_cols,
        })
    }

    /** Construct a new position located at a direction of an existing position. Returns None if the position is not valid in the Grid
     */
    fn get_neighbor(&self, position: &Position, direction: Direction) -> Option<Position> {
        let mut position = position.clone();
        let position = match direction {
            Direction::Up => match position.row.checked_sub(1) {
                Some(row) => {
                    position.row = row;
                    Some(position)
                }
                _ => None,
            },
            Direction::Down => match position.row.checked_add(1) {
                Some(row) => {
                    position.row = row;
                    Some(position)
                }
                _ => None,
            },
            Direction::Left => match position.col.checked_sub(1) {
                Some(col) => {
                    position.col = col;
                    Some(position)
                }
                _ => None,
            },
            Direction::Right => match position.col.checked_add(1) {
                Some(col) => {
                    position.col = col;
                    Some(position)
                }
                _ => None,
            },
        };

        position.and_then(
            |mut position| match self.index(position.row, position.col) {
                Some(height) => {
                    position.height = height;
                    Some(position)
                }
                _ => None,
            },
        )
    }

    fn index(&self, row: usize, col: usize) -> Option<u8> {
        self.buffer.get(row * self.n_cols + col).copied()
    }

    fn get_from_index(&self, index: usize) -> Position {
        let row = index / self.n_cols;
        let col = index % self.n_cols;
        Position {
            row,
            col,
            height: self.index(row, col).unwrap(),
        }
    }

    fn get_end(&self) -> Position {
        self.get_from_index(self.end)
    }

    fn get_lowest_positions(&self) -> Vec<Position> {
        let smallest = self.buffer[self.start];
        self.buffer
            .iter()
            .enumerate()
            .filter_map(|(index, value)| {
                if *value == smallest {
                    return Some(index);
                }
                None
            })
            .map(|index| self.get_from_index(index))
            .collect()
    }
}

#[derive(Debug, Eq, PartialEq, Clone, Hash)]
struct Position {
    row: usize,
    col: usize,
    height: u8,
}

impl Position {
    fn can_access(&self, position: &Position) -> bool {
        self.height + 1 >= position.height
    }
}

type Length = u64;

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
struct Path {
    position: Position,
    length: Length,
}

impl Path {
    fn new(position: Position) -> Self {
        Self {
            position,
            length: 0,
        }
    }

    fn new_from_neighbor(&mut self, neighbor: Position) -> Self {
        let mut new = self.clone();
        new.length += 1;
        new.position = neighbor;
        new
    }
}

enum Direction {
    Up,
    Down,
    Left,
    Right,
}

fn solve(reader: impl BufRead) -> Result<u64> {
    let grid = Grid::new(reader)?;
    let mut to_visit = grid
        .get_lowest_positions()
        .into_iter()
        .map(Path::new)
        .collect::<HashSet<Path>>();
    let end = grid.get_end();
    let mut current_best = grid.buffer.len() as u64;

    let mut visited: HashSet<Position> = Default::default();

    const DIRECTIONS: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    while !to_visit.is_empty() {
        let mut to_visit_next: HashSet<Path> = Default::default();
        // Do a breadth-first-search
        for mut path in to_visit {
            if path.position == end {
                println!("Found solution {}", path.length);
                current_best = std::cmp::min(current_best, path.length);
            }

            for direction in DIRECTIONS {
                if let Some(neighbor) = grid.get_neighbor(&path.position, direction) {
                    if path.position.can_access(&neighbor) && !visited.contains(&neighbor) {
                        to_visit_next.insert(path.new_from_neighbor(neighbor));
                    }
                }
            }

            visited.insert(path.position);
        }

        to_visit = to_visit_next;
    }

    Ok(current_best)
}

fn main() -> Result<()> {
    println!(
        "{}",
        solve(BufReader::new(File::open(
            env::args().nth(1).expect("usage: <bin> <filename>"),
        )?))?
    );
    Ok(())
}
