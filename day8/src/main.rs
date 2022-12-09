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

/*
enum Direction {
    Up,
    Down,
    Left,
    Right,
}
*/

#[derive(Debug, Default)]
struct Tree {
    height: u8,
    is_visible: bool, // whether the tree can be seen from at least one side
}

impl Tree {
    fn is_taller(&self, tree: &Tree) -> bool {
        self.height > tree.height
    }

    fn new(height: u8) -> Self {
        Self {
            height,
            is_visible: false,
        }
    }

    fn from(value: char) -> Option<Result<Self>> {
        // Only allow digit values
        // Contains is [, [ so we add 1
        const MAX: u8 = b'9' + 1u8;
        const MIN: u8 = b'0';
        let value = value as u8;
        if (MIN..MAX).contains(&value) {
            return Some(Ok(Self {
                height: value - MIN,
                is_visible: false,
            }));
        } else if value == b'\n' {
            // We ignore new lines
            return None;
        }
        // Any other character is unexpected
        Some(Err(InvalidInput.into()))
    }
}

#[derive(Debug, Default)]
struct Forest {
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

    fn count_visible_trees(&self) -> usize {
        self.grid.iter().filter(|tree| tree.is_visible).count()
    }

    fn update_visibility(&mut self, max: &mut Option<Tree>, row: usize, col: usize) -> Result<()> {
        self.get_mut(row, col)
            .map(|tree| {
                match max {
                    Some(max) => {
                        if tree.is_taller(max) {
                            // the tree is visible
                            tree.is_visible = true;
                            // this tree is the new max
                            max.height = tree.height;
                        }
                    }
                    None => {
                        tree.is_visible = true;
                        *max = Some(Tree::new(tree.height));
                    }
                }
            })
            .ok_or(InvalidInput.into())
    }
}

pub fn solve(mut reader: impl std::io::BufRead) -> Result<usize> {
    let mut input = String::new();
    reader.read_to_string(&mut input)?;

    let mut forest = Forest::from(input)?;

    /*
    const DIRECTIONS: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];
    */

    // TODO: use iterators on the direction + position in the side

    let range = 0..forest.size;
    let rev_range = range.clone().rev();

    for row in range.clone() {
        {
            let mut max = None;
            for col in range.clone() {
                forest.update_visibility(&mut max, row, col)?;
            }
        }

        {
            let mut max = None;
            for col in rev_range.clone() {
                forest.update_visibility(&mut max, row, col)?;
            }
        }
    }

    for col in range.clone() {
        {
            let mut max = None;
            for row in range.clone() {
                forest.update_visibility(&mut max, row, col)?;
            }
        }

        {
            let mut max = None;
            for row in rev_range.clone() {
                forest.update_visibility(&mut max, row, col)?;
            }
        }
    }

    Ok(forest.count_visible_trees())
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
