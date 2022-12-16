use std::env;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::str::FromStr;

type BoxedError = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, BoxedError>;

#[derive(Debug)]
enum Data {
    Integer(u8),
    List(Vec<Data>),
}

#[derive(Debug)]
struct Packet {
    data: Vec<Data>,
}

impl FromStr for Packet {
    type Err = BoxedError;
    fn from_str(line: &str) -> Result<Self> {
        // Make sure the line is a list
        let line = line
            .strip_prefix('[')
            .and_then(|line| line.strip_suffix(']'))
            .ok_or(InvalidInput)?;

        let mut stack = vec![Data::List(Default::default())];
        let mut buffer = String::new();

        let push_buffer = |stack: &mut Vec<_>, buffer: &mut String| {
            if !buffer.is_empty() {
                // Push a value in the last Data::List as u8
                match stack.last_mut().unwrap() {
                    Data::List(list) => list.push(Data::Integer(
                        buffer.parse::<u8>().expect("Failed to parse as u8"),
                    )),
                    _ => panic!("Can't insert Integer in Integer"),
                }
                buffer.clear();
            }
        };

        let chars = line.chars();
        for current_char in chars {
            match current_char {
                '[' => {
                    // Found start of list, push a Data::List on the stack
                    stack.push(Data::List(Default::default()));
                }
                ']' => {
                    push_buffer(&mut stack, &mut buffer);
                    // Found end of list, pop the stack and nest it into previous value.
                    let child_list = stack.pop().unwrap();
                    match stack.last_mut().unwrap() {
                        Data::List(list) => list.push(child_list),
                        _ => panic!("Can't insert List in Integer"),
                    }
                    // NOTE: we'd actually need to use custom handlers based on the last match
                    // character, but it only matters if we expect invalid inputs (e.g. no comma
                    // after this ']'). Here we can
                    // assume it's well behaved.
                }
                ',' => {
                    push_buffer(&mut stack, &mut buffer);
                }
                '0'..='9' => {
                    // Found part of a value, push to buffer
                    buffer.push(current_char);
                }
                _ => panic!("Invalid current char: {}", current_char),
            }
        }
        push_buffer(&mut stack, &mut buffer);

        Ok(Packet {
            data: match stack.into_iter().next().ok_or(InvalidInput)? {
                Data::List(list) => list,
                _ => panic!("Stack should containt list"),
            },
        })
    }
}

fn is_in_right_order(left: Vec<Data>, right: Vec<Data>) -> Option<bool> {
    let left_iter = left.into_iter();
    let mut right_iter = right.into_iter();
    for left_value in left_iter {
        match right_iter.next() {
            Some(right_value) => match (left_value, right_value) {
                (Data::Integer(left_integer), Data::Integer(right_integer)) => {
                    if right_integer == left_integer {
                        continue;
                    }
                    return Some(left_integer < right_integer);
                }
                (Data::List(left_list), Data::List(right_list)) => {
                    match is_in_right_order(left_list, right_list) {
                        None => continue,
                        value => return value,
                    }
                }
                (Data::List(left_list), Data::Integer(right_value)) => {
                    match is_in_right_order(left_list, vec![Data::Integer(right_value)]) {
                        None => continue,
                        value => return value,
                    }
                }
                (Data::Integer(left_value), Data::List(right_list)) => {
                    match is_in_right_order(vec![Data::Integer(left_value)], right_list) {
                        None => continue,
                        value => return value,
                    }
                }
            },
            None => return Some(false),
        }
    }

    right_iter.next().map(|_| true)
}

#[derive(Debug, Clone)]
struct InvalidInput;

impl fmt::Display for InvalidInput {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Invalid input")
    }
}

impl std::error::Error for InvalidInput {}

pub fn solve(mut reader: impl std::io::BufRead) -> Result<usize> {
    let mut buffer = String::new();
    reader.read_to_string(&mut buffer)?;
    let mut sum_of_indices = 0;
    for (index, pair_lines) in buffer.split("\n\n").enumerate() {
        let mut lines = pair_lines.split('\n');
        let left = Packet::from_str(lines.next().ok_or(InvalidInput)?)?;
        let right = Packet::from_str(lines.next().ok_or(InvalidInput)?)?;

        if is_in_right_order(left.data, right.data).unwrap() {
            sum_of_indices += index + 1;
        }
    }

    Ok(sum_of_indices)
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
