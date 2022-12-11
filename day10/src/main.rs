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
    cycle: usize,
    value: i64,
}

impl Command {
    fn noop() -> Self {
        Self { cycle: 1, value: 0 }
    }

    fn addx(value: i64) -> Self {
        Self { cycle: 2, value }
    }
}

impl Iterator for Command {
    type Item = Option<i64>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.cycle {
            0 => None,
            1 => {
                self.cycle -= 1;
                Some(Some(self.value))
            }
            _ => {
                self.cycle -= 1;
                Some(None)
            }
        }
    }
}

impl FromStr for Command {
    type Err = BoxedError;

    fn from_str(line: &str) -> Result<Self> {
        dbg!(&line);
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
    cycle: usize,
}

const WIDTH: usize = 40;
const HEIGHT: usize = 6;
const SCREEN_SIZE: usize = WIDTH * HEIGHT;

impl Cpu {
    fn new() -> Self {
        Self {
            register: 1,
            cycle: 1,
        }
    }
    fn update_register(&mut self, value: i64) {
        self.register += value
    }

    fn increment_cycle(&mut self) {
        self.cycle += 1;
    }

    fn should_draw(&self) -> bool {
        (self.register - 1..self.register + 2).contains(&(((self.cycle - 1) % WIDTH) as i64))
    }
}

fn solve(reader: impl std::io::BufRead) -> Result<()> {
    let mut cpu = Cpu::new();
    let mut screen = [" "; SCREEN_SIZE];

    for line in reader.lines() {
        let command = Command::from_str(&line?)?;
        let value = command.value;
        for _ in command {
            println!("{:?}", cpu);
            if cpu.should_draw() {
                println!("Draw: {:?}", cpu);
                screen[cpu.cycle] = "#";
            }
            cpu.increment_cycle();
        }
        cpu.update_register(value);
        println!("After update: {:?}", cpu);
    }
    if cpu.should_draw() {
        dbg!(&cpu.register);
        screen[cpu.cycle] = "#";
    }

    for (index, value) in screen.into_iter().enumerate() {
        print!("{}", value);
        if index % WIDTH == 0 {
            println!();
        }
    }

    Ok(())
}

fn main() -> Result<()> {
    solve(BufReader::new(File::open(
        env::args().nth(1).expect("usage: <bin> <filename>"),
    )?))
}
