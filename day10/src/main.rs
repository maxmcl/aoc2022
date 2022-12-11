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
struct Command {
    cycles: u64,
    value: i64,
}

impl Command {
    fn noop() -> Self {
        Self {
            cycles: 1,
            value: 0,
        }
    }

    fn addx(value: i64) -> Self {
        Self { cycles: 2, value }
    }
}

impl Iterator for Command {
    type Item = Option<i64>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.cycles {
            0 => None,
            1 => {
                self.cycles -= 1;
                Some(Some(self.value))
            }
            _ => {
                self.cycles -= 1;
                Some(None)
            }
        }
    }
}

impl FromStr for Command {
    type Err = BoxedError;

    fn from_str(line: &str) -> Result<Self> {
        let mut splits = line.split(' ');
        match splits.next() {
            Some("noop") => Ok(Command::noop()),
            Some("addx") => match splits.next() {
                Some(value) => Ok(Command::addx(value.parse::<i64>()?)),
                _ => Err(InvalidInput.into()),
            },
            _ => Err(InvalidInput.into()),
        }
    }
}

#[derive(Debug)]
struct Cpu {
    register: i64,
    cycles: u64,
}

impl Cpu {
    fn new() -> Self {
        Self {
            register: 1,
            cycles: 1,
        }
    }
    fn update_value(&mut self, value: i64) {
        self.register += value
    }

    fn get_signal_strength(&self) -> i64 {
        self.register * self.cycles as i64
    }

    fn increment_cycles(&mut self) {
        self.cycles += 1;
    }
}

fn solve(reader: impl std::io::BufRead) -> Result<i64> {
    let mut cpu = Cpu::new();
    let mut signals: Vec<i64> = Default::default();

    for line in reader.lines() {
        let command = Command::from_str(&line?)?;
        let value = command.value;
        for _ in command {
            signals.push(cpu.get_signal_strength());
            cpu.increment_cycles();
        }
        cpu.update_value(value);
    }
    signals.push(cpu.get_signal_strength());

    Ok(signals[20 - 1]
        + signals[60 - 1]
        + signals[100 - 1]
        + signals[140 - 1]
        + signals[180 - 1]
        + signals[220 - 1])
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
