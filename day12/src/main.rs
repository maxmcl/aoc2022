use std::env;
use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::Index;

type BoxedError = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, BoxedError>;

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
    n_rows: usize,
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
        let push_as_u8 = |value: char, buffer: &mut Vec<u8>| buffer.push(value as u8);
        for row in grid.into_iter() {
            for value in row.into_iter() {
                match value {
                    'S' => {
                        if start.is_some() {
                            panic!("Found start 'S' value more than once");
                        }
                        // Index is one before the len
                        start = Some(buffer.len());
                        push_as_u8(value, &mut buffer);
                    }
                    'E' => {
                        if end.is_some() {
                            panic!("Found end 'E' value more than once");
                        }
                        end = Some(buffer.len());
                        push_as_u8(value, &mut buffer);
                    }
                    _ => push_as_u8(value, &mut buffer),
                }
            }
        }

        Ok(Self {
            buffer,
            start: start.ok_or(InvalidInput)?,
            end: end.ok_or(InvalidInput)?,
            n_rows,
            n_cols,
        })
    }
}

fn solve(reader: impl BufRead) -> Result<()> {
    let grid = Grid::new(reader)?;
    dbg!(&grid);
    Ok(())
}

fn main() -> Result<()> {
    solve(BufReader::new(File::open(
        env::args().nth(1).expect("usage: <bin> <filename>"),
    )?))
}
