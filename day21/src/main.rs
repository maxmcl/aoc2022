use std::cell::RefCell;
use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

type Value = u128;
type Id = usize;
type Name = String;

#[derive(Debug)]
enum Operation {
    Value(Value),
    Plus(Id, Id),
    Minus(Id, Id),
    Multiply(Id, Id),
    Divide(Id, Id),
    Equal(Id, Id),
}

#[derive(Debug)]
struct Monkey {
    id: Id,
    name: String,
    operation: Operation,
}

impl Monkey {
    fn new<IdGetter: FnMut(Name) -> Id>(line: String, getter: &mut IdGetter) -> Self {
        // root: pppw + sjmn
        let (name, line) = line.split_once(": ").unwrap();
        let name = name.to_owned();

        let id = getter(name.clone());
        if let Ok(value) = line.parse::<Value>() {
            return Self {
                id,
                name,
                operation: Operation::Value(value),
            };
        }

        let mut splits = line.split(' ');
        let id1 = getter(splits.next().unwrap().to_owned());
        let operation = splits.next().unwrap();
        let id2 = getter(splits.next().unwrap().to_owned());

        let operation = match operation {
            "+" => Operation::Plus(id1, id2),
            "-" => Operation::Minus(id1, id2),
            "*" => Operation::Multiply(id1, id2),
            "/" => Operation::Divide(id1, id2),
            "=" => Operation::Equal(id1, id2),
            _ => panic!("Invalid character {}", operation),
        };

        Self {
            id,
            name,
            operation,
        }
    }
}

fn prepare() -> HashMap<Id, RefCell<Monkey>> {
    let reader = BufReader::new(
        File::open(env::args().nth(1).expect("usage: <bin> <filename>"))
            .expect("Failed to open file"),
    );

    let mut id = 0;
    let mut name_to_id: HashMap<Name, Id> = HashMap::default();
    let mut get_id_for_name = |name: String| {
        use std::collections::hash_map::Entry;
        match name_to_id.entry(name) {
            Entry::Occupied(entry) => *entry.get(),
            Entry::Vacant(entry) => {
                let value = entry.insert(id);
                id += 1;
                *value
            }
        }
    };

    reader
        .lines()
        .filter_map(|line| {
            let line = line.expect("Invalid line");
            if line.is_empty() {
                return None;
            }
            let monkey = Monkey::new(line, &mut get_id_for_name);
            Some((monkey.id, RefCell::new(monkey)))
        })
        .collect()
}

fn handle_operation<F: Fn(Value, Value) -> Value>(
    id1: Id,
    id2: Id,
    f: F,
    id_to_monkey: &HashMap<Id, RefCell<Monkey>>,
    to_visit: &mut Vec<Id>,
    mut monkey: std::cell::RefMut<Monkey>,
) {
    let need1 = id_to_monkey[&id1].borrow();
    let need2 = id_to_monkey[&id2].borrow();
    match (&need1.operation, &need2.operation) {
        (Operation::Value(value1), Operation::Value(value2)) => {
            monkey.operation = Operation::Value(f(*value1, *value2));
            to_visit.pop();
        }
        (Operation::Value(_), _) => {
            to_visit.push(id2);
        }
        (_, Operation::Value(_)) => {
            to_visit.push(id1);
        }
        (_, _) => {
            to_visit.push(id1);
            to_visit.push(id2);
        }
    }
}

fn main() {
    let id_to_monkey = prepare();
    dbg!(&id_to_monkey);

    let root_id = id_to_monkey
        .values()
        .find(|monkey| monkey.borrow().name == "root")
        .unwrap()
        .borrow()
        .id;

    dbg!(&root_id);

    let mut to_visit = vec![root_id];

    while let Some(id) = to_visit.last() {
        let monkey = id_to_monkey[id].borrow_mut();
        println!("{} | {}", monkey.id, monkey.name);

        match monkey.operation {
            Operation::Plus(id1, id2) => handle_operation(
                id1,
                id2,
                |value1: Value, value2: Value| value1 + value2,
                &id_to_monkey,
                &mut to_visit,
                monkey,
            ),
            Operation::Minus(id1, id2) => handle_operation(
                id1,
                id2,
                |value1: Value, value2: Value| value1 - value2,
                &id_to_monkey,
                &mut to_visit,
                monkey,
            ),
            Operation::Multiply(id1, id2) => handle_operation(
                id1,
                id2,
                |value1: Value, value2: Value| value1 * value2,
                &id_to_monkey,
                &mut to_visit,
                monkey,
            ),
            Operation::Divide(id1, id2) => handle_operation(
                id1,
                id2,
                |value1: Value, value2: Value| value1 / value2,
                &id_to_monkey,
                &mut to_visit,
                monkey,
            ),
            Operation::Equal(id1, id2) => {
            }
            _ => unreachable!("Shouldn't hit Operation::Value"),
        }
    }
    if let Operation::Value(value) = id_to_monkey[&root_id].borrow().operation {
        println!("{}", value);
        return;
    }
    panic!("Failed to compute root");
}
