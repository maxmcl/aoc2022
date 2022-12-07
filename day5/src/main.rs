use std::env;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::str::{FromStr, Split};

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

#[derive(Debug, Default)]
struct Action {
    n_to_move: usize,
    source: usize,
    destination: usize,
}
impl FromStr for Action {
    type Err = BoxedError;

    fn from_str(line: &str) -> Result<Self> {
        // Format is move <number> from <number> to <number>
        let mut iter = line.split(' ');

        let match_string = |iter: &mut Split<char>, key: &str| -> Result<()> {
            iter.next()
                .map(|value| {
                    if value == key {
                        return Some(());
                    }
                    None
                })
                .ok_or(InvalidInput)?;
            Ok(())
        };

        let get_as_usize = |iter: &mut Split<char>| -> Result<usize> {
            iter.next()
                .ok_or(InvalidInput)?
                .parse::<usize>()
                .map_err(|_| InvalidInput.into())
        };

        match_string(&mut iter, "move")?;

        let n_to_move = get_as_usize(&mut iter)?;

        match_string(&mut iter, "from")?;

        let source = get_as_usize(&mut iter)?
            .checked_sub(1)
            .ok_or(InvalidInput)?;

        match_string(&mut iter, "to")?;

        let destination = get_as_usize(&mut iter)?
            .checked_sub(1)
            .ok_or(InvalidInput)?;

        Ok(Self {
            n_to_move,
            source,
            destination,
        })
    }
}

#[derive(Debug, Default)]
struct CrateStacks {
    stacks: Vec<Vec<char>>,
}

impl CrateStacks {
    pub fn perform_action(&mut self, action: Action) -> Result<()> {
        // Find source stack
        let source_stack = self.stacks.get_mut(action.source).ok_or(InvalidInput)?;
        if source_stack.len() < action.n_to_move {
            return Err(InvalidInput.into());
        }

        // Remove from source stack
        let result: Vec<char> = source_stack
            .drain(source_stack.len() - action.n_to_move..)
            .collect();

        // Write to destination stack
        self.stacks
            .get_mut(action.destination)
            .map(|stack| stack.extend(result))
            .ok_or(InvalidInput)?;

        Ok(())
    }

    pub fn get_tops(&self) -> Vec<char> {
        self.stacks
            .iter()
            .filter_map(|stack| stack.last())
            .copied()
            .collect()
    }
}

impl FromStr for CrateStacks {
    type Err = BoxedError;

    fn from_str(line: &str) -> Result<Self> {
        let mut crate_stacks: CrateStacks = Default::default();
        let mut lines = line.lines().rev();

        let n_cols = lines
            .next()
            .and_then(|line| line.split(' ').max())
            .and_then(|value| value.parse::<usize>().ok())
            .ok_or(InvalidInput)?;

        crate_stacks.stacks.resize(n_cols, Default::default());

        let end_pos = (n_cols - 1) * 4 + 2;
        for line in lines {
            for (index, position) in (1..end_pos).step_by(4).enumerate() {
                let value = line.as_bytes()[position] as char;
                if value != ' ' {
                    crate_stacks.stacks[index].push(value);
                }
            }
        }

        Ok(crate_stacks)
    }
}

fn solve(mut reader: impl std::io::BufRead) -> Result<String> {
    let mut buffer = String::new();
    reader.read_to_string(&mut buffer)?;

    let mut splits = buffer.split("\n\n");

    let mut crate_stacks = CrateStacks::from_str(splits.next().ok_or(InvalidInput)?)?;

    for action in splits
        .next()
        .ok_or(InvalidInput)?
        .lines()
        .map(Action::from_str)
    {
        crate_stacks.perform_action(action?)?;
    }

    Ok(crate_stacks.get_tops().iter().collect::<String>())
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
