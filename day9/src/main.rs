use std::cell::RefCell;
use std::collections::HashSet;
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

#[derive(Debug, Clone)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl FromStr for Direction {
    type Err = BoxedError;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "U" => Ok(Direction::Up),
            "D" => Ok(Direction::Down),
            "L" => Ok(Direction::Left),
            "R" => Ok(Direction::Right),
            _ => Err(InvalidInput.into()),
        }
    }
}

struct Moves {
    direction: Direction,
    value: i64,
}

impl FromStr for Moves {
    type Err = BoxedError;

    fn from_str(line: &str) -> Result<Self> {
        let mut splits = line.split(' ');

        let direction = Direction::from_str(splits.next().ok_or(InvalidInput)?)?;
        let value = splits
            .next()
            .and_then(|value| value.parse::<i64>().ok())
            .ok_or(InvalidInput)?;

        Ok(Self { direction, value })
    }
}
impl Iterator for Moves {
    // We can refer to this type using Self::Item
    type Item = Direction;

    fn next(&mut self) -> Option<Self::Item> {
        if self.value == 0 {
            return None;
        }
        self.value -= 1;
        Some(self.direction.clone())
    }
}

#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]
struct Coord {
    x: i64,
    y: i64,
}

impl Coord {
    fn new() -> Self {
        Self { x: 0, y: 0 }
    }

    fn apply_move(&mut self, direction: Direction) {
        match direction {
            Direction::Up => self.y += 1,
            Direction::Down => self.y -= 1,
            Direction::Left => self.x -= 1,
            Direction::Right => self.x += 1,
        }
    }

    fn update_x(&mut self, head: &Coord) {
        if head.x > self.x {
            // Head is to the right
            self.x = head.x - 1;
        } else {
            // Head is to the left
            self.x = head.x + 1;
        }
    }

    fn update_y(&mut self, head: &Coord) {
        if head.y > self.y {
            // Head is above
            self.y = head.y - 1;
        } else {
            // Head is below
            self.y = head.y + 1;
        }
    }

    /* This method should only be called on the "tail" object. After the head has moved, the tail follows.
     */
    fn follow(&mut self, head: &Coord) {
        let distance = |v1: &i64, v2: &i64| v1.abs_diff(*v2);
        let is_x_too_far = distance(&self.x, &head.x) > 1;
        let is_y_too_far = distance(&self.y, &head.y) > 1;
        match (is_x_too_far, is_y_too_far) {
            (true, true) => {
                // Both x and y are too far, move diagonally
                self.update_x(head);
                self.update_y(head);
            }
            (true, false) => {
                /* The head is too far horizontally
                  H.T => HT.
                  T.. => ...
                  ..H    .TH

                  the tail moves to one position behind the head horizontally
                */
                self.update_x(head);
                self.y = head.y;
            }
            (false, true) => {
                /* The head is too far vertically
                  H    H
                  . => T
                  T    .

                  T.    ..
                  .. => .T
                  .H    .H

                  the tail moves to one position behind the head vertically
                */
                self.update_y(head);
                self.x = head.x;
            }
            _ => (),
        }
    }
}

pub fn solve(reader: impl std::io::BufRead) -> Result<usize> {
    const ROPE_LENGTH: usize = 10;
    let mut rope = vec![RefCell::new(Coord::new()); ROPE_LENGTH];

    let follow_range = 1..ROPE_LENGTH;

    let mut positions: HashSet<Coord> = Default::default();

    for line in reader.lines() {
        for direction in Moves::from_str(&line?)? {
            rope[0].get_mut().apply_move(direction);
            // Every knot follows the previous one
            for index in follow_range.clone() {
                rope[index].borrow_mut().follow(&rope[index - 1].borrow());
            }
            positions.insert(*rope.last().unwrap().borrow());
        }
    }

    Ok(positions.len())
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
