use std::env;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::str::FromStr;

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
        Ok(Default::default())
    }
}

#[derive(Debug, Default)]
struct CrateStacks {
    stacks: Vec<Vec<char>>,
}

impl CrateStacks {
    pub fn perform_action(&mut self, action: Action) -> Result<()> {
        let result: Vec<char> = Default::default();
        {
            let source_stack = self.stacks.get_mut(action.source).ok_or(InvalidInput)?;
            if source_stack.len() < action.n_to_move {
                return Err(InvalidInput.into());
            }

            result = source_stack[source_stack.len() - action.n_to_move..]
                .iter()
                .cloned()
                .rev()
                .collect();
        }

        {
            self.stacks.get_mut(action.destination).ok_or(|stack| {
                stack.extend(result);
                Some(())
            });
        }

        {
            // Remove from source stack
        }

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
        let mut lines = line.lines();
        let n_cols = lines
            .next()
            .and_then(|line| line.split(" ").max())
            .and_then(|value| value.parse::<usize>().ok())
            .ok_or(InvalidInput)?;
        crate_stacks.stacks.reserve(n_cols);

        let end_pos = (n_cols - 1) * 4 + 2;
        for line in lines {
            for (index, position) in (1..end_pos).step_by(4).enumerate() {
                crate_stacks.stacks[index].push(line.as_bytes()[position] as char);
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
    dbg!(&crate_stacks);

    for action in splits
        .next()
        .ok_or(InvalidInput)?
        .lines()
        .map(Action::from_str)
    {
        dbg!(&action);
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
