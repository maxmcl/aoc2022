use std::cell::RefCell;
use std::collections::VecDeque;
use std::env;
use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader, Lines};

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

type Id = usize;
type WorryLevel = u64;
type Items = VecDeque<WorryLevel>;
type Operation = Box<dyn Fn(WorryLevel) -> WorryLevel>;
type Test = Box<dyn Fn(WorryLevel) -> bool>;
type PassTo = Box<dyn Fn(bool) -> Id>;

struct Monkey {
    id: Id,
    items: Items,
    operation: Operation,
    test: Test,
    pass_to: PassTo,
    inspection_count: u64,
}

impl fmt::Debug for Monkey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Monkey")
            .field("id", &self.id)
            .field("items", &self.items)
            .field("inspection_count", &self.inspection_count)
            .finish()
    }
}

impl Monkey {
    fn parse_id(line: String) -> Result<Id> {
        if let Some(value) = line.strip_prefix("Monkey ") {
            if let Some(value) = value.strip_suffix(':') {
                return value.parse::<Id>().map_err(|_| InvalidInput.into());
            }
        }
        Err(InvalidInput.into())
    }

    fn parse_items(line: String) -> Result<Items> {
        const START: &str = "  Starting items: ";

        if let Some(line) = line.strip_prefix(START) {
            return line
                .split(", ")
                .map(|value| value.parse::<WorryLevel>().map_err(|_| InvalidInput.into()))
                .collect();
        }

        Err(InvalidInput.into())
    }

    fn parse_operation(line: String) -> Result<Operation> {
        // new = old <*||+> <value>
        let line = line.strip_prefix("  Operation: ");
        if line.is_none() {
            return Err(InvalidInput.into());
        }

        let line = line.unwrap();
        let mut params = line.split(' ').skip(3).take(2);

        let as_u64 = |line: &str| line.parse::<u64>();

        match (params.next(), params.next()) {
            (Some("+"), Some(value)) => {
                let value = as_u64(value)?;
                Ok(Box::new(move |level: WorryLevel| level + value))
            }

            (Some("*"), Some(value)) => match as_u64(value) {
                Ok(value) => Ok(Box::new(move |level: WorryLevel| level * value)),

                _ => {
                    if value == "old" {
                        return Ok(Box::new(move |level: WorryLevel| level * level));
                    }
                    Err(InvalidInput.into())
                }
            },

            _ => Err(InvalidInput.into()),
        }
    }

    fn parse_test(line: String) -> Result<Test> {
        const START: &str = "  Test: divisible by ";

        if let Some(line) = line.strip_prefix(START) {
            let value = line.parse::<WorryLevel>()?;
            return Ok(Box::new(move |level: WorryLevel| level % value == 0));
        }

        Err(InvalidInput.into())
    }

    fn parse_pass_to(line_true: String, line_false: String) -> Result<PassTo> {
        let inner = |line: String, value: &str| match line
            .strip_prefix(&format!("    If {}: throw to monkey ", value))
        {
            Some(value) => value.parse::<Id>().map_err(|_| InvalidInput),
            _ => Err(InvalidInput),
        };

        let true_id = inner(line_true, "true")?;
        let false_id = inner(line_false, "false")?;

        Ok(Box::new(move |test: bool| match test {
            true => true_id,
            false => false_id,
        }))
    }

    fn from(lines: &mut Lines<impl BufRead>) -> Result<Option<Self>> {
        let get_str = |line| match line {
            Some(value) => match value {
                Ok(value) => Ok(value),
                _ => Err(Box::new(InvalidInput)),
            },
            _ => Err(InvalidInput.into()),
        };

        let id = Self::parse_id(get_str(lines.next())?)?;
        let items = Self::parse_items(get_str(lines.next())?)?;
        let operation = Self::parse_operation(get_str(lines.next())?)?;
        let test = Self::parse_test(get_str(lines.next())?)?;
        let pass_to = Self::parse_pass_to(get_str(lines.next())?, get_str(lines.next())?)?;

        Ok(Some(Self {
            id,
            items,
            operation,
            test,
            pass_to,
            inspection_count: 0,
        }))
    }

    fn inspect_item(&mut self, mut item: WorryLevel) -> ThrownItem {
        self.inspection_count += 1;
        item = (self.operation)(item) / 3;

        ThrownItem {
            item,
            pass_to_id: (self.pass_to)((self.test)(item)),
        }
    }

    fn receive_item(&mut self, item: WorryLevel) {
        self.items.push_back(item);
    }
}

#[derive(Debug)]
struct ThrownItem {
    item: WorryLevel,
    pass_to_id: Id,
}

impl Iterator for &mut Monkey {
    type Item = ThrownItem;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(item) = self.items.pop_front() {
            return Some(self.inspect_item(item));
        }
        None
    }
}

pub fn solve(reader: impl BufRead, n_rounds: u8) -> Result<u64> {
    let mut lines = reader.lines();
    let mut monkeys: Vec<RefCell<Monkey>> = Default::default();

    while let Some(monkey) = Monkey::from(&mut lines)? {
        monkeys.push(RefCell::new(monkey));
        match lines.next() {
            Some(Ok(value)) => {
                if value.is_empty() {
                    continue;
                }
                // TODO
                panic!("Expected empty line, got {}", value);
            }
            Some(Err(_)) => {
                panic!("Failed to read line");
            }
            None => {
                break;
            }
        }
    }

    // Iterate for a number of rounds
    for _ in 1..n_rounds + 1 {
        for monkey in monkeys.iter() {
            for thrown_item in &mut *monkey.borrow_mut() {
                monkeys
                    .get(thrown_item.pass_to_id)
                    .ok_or(InvalidInput)?
                    .borrow_mut()
                    .receive_item(thrown_item.item);
            }
        }
    }

    let mut counts = monkeys
        .iter()
        .map(|monkey| monkey.borrow().inspection_count)
        .collect::<Vec<u64>>();
    counts.sort();
    counts
        .pop()
        .and_then(|max| counts.pop().map(|max2| max * max2))
        .ok_or(InvalidInput.into())
}

fn main() -> Result<()> {
    println!(
        "{}",
        solve(
            BufReader::new(File::open(
                env::args().nth(1).expect("usage: <bin> <filename>")
            )?),
            20
        )?
    );
    Ok(())
}
