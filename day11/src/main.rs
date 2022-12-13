mod lib;

use crate::lib::errors::{InvalidInput, Result};
use crate::lib::monkey::{Monkey, WorryLevel};
use std::cell::RefCell;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve(reader: impl BufRead, n_rounds: u16) -> Result<u64> {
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

    // The test will keep passing if we divide by the product of all normalizers (it's a common denominator).
    // The worry levels wont be the same but the inspection counts will.
    // Whatever.
    let normalizer: WorryLevel = monkeys
        .iter()
        .map(|monkey| monkey.borrow().get_test_value())
        .product();

    for monkey in monkeys.iter_mut() {
        monkey.get_mut().set_normalizer(normalizer);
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
    dbg!(&monkeys);

    let mut counts = monkeys
        .iter()
        .map(|monkey| monkey.borrow().get_inspection_count())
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
            10000
        )?
    );
    Ok(())
}
