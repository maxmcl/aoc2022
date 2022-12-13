use std::collections::VecDeque;
use std::fmt;
use std::io::{BufRead, Lines};

use super::errors::{InvalidInput, Result};

pub type WorryLevel = u64;
pub type Operation = Box<dyn Fn(WorryLevel) -> WorryLevel>;

type Id = usize;
type Items = VecDeque<WorryLevel>;
type PassTo = Box<dyn Fn(bool) -> Id>;

pub struct Monkey {
    id: Id,
    items: Items,
    operation: Operation,
    test_value: WorryLevel,
    pass_to: PassTo,
    inspection_count: u64,
    normalizer: WorryLevel,
}

impl fmt::Debug for Monkey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Monkey")
            .field("id", &self.id)
            .field("items", &self.items)
            .field("test_value", &self.test_value)
            .field("inspection_count", &self.inspection_count)
            .field("normalizer", &self.normalizer)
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

    pub fn get_inspection_count(&self) -> u64 {
        self.inspection_count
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

        let as_worry_level = |line: &str| line.parse::<WorryLevel>();

        match (params.next(), params.next()) {
            (Some("+"), Some(value)) => {
                let value = as_worry_level(value)?;
                Ok(Box::new(move |level: WorryLevel| level + value))
            }

            (Some("*"), Some(value)) => match as_worry_level(value) {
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

    fn parse_test_value(line: String) -> Result<WorryLevel> {
        const START: &str = "  Test: divisible by ";

        if let Some(line) = line.strip_prefix(START) {
            return line.parse::<WorryLevel>().map_err(|_| InvalidInput.into());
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

    pub fn from(lines: &mut Lines<impl BufRead>) -> Result<Option<Self>> {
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
        let test_value = Self::parse_test_value(get_str(lines.next())?)?;
        let pass_to = Self::parse_pass_to(get_str(lines.next())?, get_str(lines.next())?)?;

        Ok(Some(Self {
            id,
            items,
            operation,
            test_value,
            pass_to,
            inspection_count: 0,
            normalizer: 1,
        }))
    }

    fn inspect_item(&mut self, mut item: WorryLevel) -> ThrownItem {
        self.inspection_count += 1;
        // Normalize by product of test values
        item = (self.operation)(item % self.normalizer);
        let test = item % self.test_value == 0;

        ThrownItem {
            item,
            pass_to_id: (self.pass_to)(test),
        }
    }

    pub fn get_test_value(&self) -> WorryLevel {
        self.test_value
    }

    pub fn set_normalizer(&mut self, normalizer: WorryLevel) {
        self.normalizer = normalizer;
    }

    pub fn receive_item(&mut self, item: WorryLevel) {
        self.items.push_back(item);
    }
}

#[derive(Debug)]
pub struct ThrownItem {
    pub item: WorryLevel,
    pub pass_to_id: Id,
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
