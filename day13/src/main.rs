use std::cmp::Ordering;
use std::env;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::str::FromStr;

type BoxedError = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, BoxedError>;

#[derive(Debug, Clone)]
enum Data {
    Integer(u8),
    List(Vec<Data>),
}

#[derive(Debug, Clone)]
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

fn is_in_right_order(left: &[Data], right: &[Data]) -> Ordering {
    let mut right_iter = right.iter();
    for left_value in left.iter() {
        match right_iter.next() {
            Some(right_value) => match (left_value, right_value) {
                (Data::Integer(left_integer), Data::Integer(right_integer)) => {
                    if right_integer == left_integer {
                        continue;
                    }
                    return match left_integer < right_integer {
                        true => Ordering::Less,
                        false => Ordering::Greater,
                    };
                }
                (Data::List(left_list), Data::List(right_list)) => {
                    match is_in_right_order(left_list, right_list) {
                        Ordering::Equal => continue,
                        value => return value,
                    }
                }
                (Data::List(left_list), Data::Integer(right_value)) => {
                    match is_in_right_order(left_list, &[Data::Integer(*right_value)]) {
                        Ordering::Equal => continue,
                        value => return value,
                    }
                }
                (Data::Integer(left_value), Data::List(right_list)) => {
                    match is_in_right_order(&[Data::Integer(*left_value)], right_list) {
                        Ordering::Equal => continue,
                        value => return value,
                    }
                }
            },
            None => return Ordering::Greater,
        }
    }

    match right_iter.next() {
        Some(_) => Ordering::Less,
        _ => Ordering::Equal,
    }
}

impl PartialEq for Packet {
    fn eq(&self, other: &Self) -> bool {
        is_in_right_order(&self.data, &other.data) == Ordering::Equal
    }
}

impl Eq for Packet {}

impl PartialOrd for Packet {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(is_in_right_order(&self.data, &other.data))
    }
}

impl Ord for Packet {
    fn cmp(&self, other: &Self) -> Ordering {
        is_in_right_order(&self.data, &other.data)
    }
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

    let mut packets: Vec<Packet> = buffer
        .split('\n')
        .filter_map(|line| {
            if !line.is_empty() {
                return Packet::from_str(line).ok();
            }
            None
        })
        .collect();

    let two = Packet {
        data: vec![Data::Integer(2)],
    };
    let six = Packet {
        data: vec![Data::Integer(6)],
    };

    packets.push(two.clone());
    packets.push(six.clone());

    packets.sort();

    let mut product = 1;
    for value in [two, six] {
        product *= packets
            .iter()
            .enumerate()
            .find(|(_, packet)| packet == &&value)
            .map(|(index, _)| index + 1)
            .unwrap();
    }

    Ok(product)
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
