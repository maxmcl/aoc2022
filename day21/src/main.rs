use std::cell::{RefCell, RefMut};
use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

type Value = u128;
type Id = usize;
type Name = String;

#[derive(Debug, Clone)]
enum Operation {
    Bool(bool),
    Value(Value),
    Plus(Id, Id),
    Minus(Id, Id),
    Multiply(Id, Id),
    Divide(Id, Id),
    Equal(Id, Id),
}

#[derive(Debug, Clone)]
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

fn handle_operation<F: FnMut(Value, Value, RefMut<Monkey>)>(
    id1: Id,
    id2: Id,
    mut f: F,
    id_to_monkey: &HashMap<Id, RefCell<Monkey>>,
    to_visit: &mut Vec<Id>,
    monkey: RefMut<Monkey>,
) {
    let need1 = id_to_monkey[&id1].borrow();
    let need2 = id_to_monkey[&id2].borrow();
    match (&need1.operation, &need2.operation) {
        (Operation::Value(value1), Operation::Value(value2)) => {
            f(*value1, *value2, monkey);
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

fn solve(mut id_to_monkey: HashMap<Id, RefCell<Monkey>>, root_id: Id, value: Value) -> bool {
    let mut to_visit = vec![root_id];

    let human = id_to_monkey
        .values_mut()
        .find(|human| human.borrow().name == "humn")
        .unwrap();
    human.get_mut().operation = Operation::Value(value);

    while let Some(id) = to_visit.last() {
        let monkey = id_to_monkey[id].borrow_mut();

        match monkey.operation {
            Operation::Plus(id1, id2) => handle_operation(
                id1,
                id2,
                |value1: Value, value2: Value, mut monkey: RefMut<Monkey>| {
                    monkey.operation = Operation::Value(value1 + value2);
                },
                &id_to_monkey,
                &mut to_visit,
                monkey,
            ),
            Operation::Minus(id1, id2) => handle_operation(
                id1,
                id2,
                |value1: Value, value2: Value, mut monkey: RefMut<Monkey>| {
                    // TODO: this could break everything
                    monkey.operation = Operation::Value(value1.saturating_sub(value2));
                },
                &id_to_monkey,
                &mut to_visit,
                monkey,
            ),
            Operation::Multiply(id1, id2) => handle_operation(
                id1,
                id2,
                |value1: Value, value2: Value, mut monkey: RefMut<Monkey>| {
                    monkey.operation = Operation::Value(value1 * value2);
                },
                &id_to_monkey,
                &mut to_visit,
                monkey,
            ),
            Operation::Divide(id1, id2) => handle_operation(
                id1,
                id2,
                |value1: Value, value2: Value, mut monkey: RefMut<Monkey>| {
                    monkey.operation = Operation::Value(value1 / value2);
                },
                &id_to_monkey,
                &mut to_visit,
                monkey,
            ),
            Operation::Equal(id1, id2) => handle_operation(
                id1,
                id2,
                |value1: Value, value2: Value, mut monkey: RefMut<Monkey>| {
                    monkey.operation = Operation::Bool(value1 == value2);
                },
                &id_to_monkey,
                &mut to_visit,
                monkey,
            ),
            _ => unreachable!("Shouldn't hit Operation::Value"),
        }
    }
    if let Operation::Bool(value) = id_to_monkey[&root_id].borrow().operation {
        return value;
    }
    false
}

fn main() {
    let id_to_monkey = prepare();

    let root_id = id_to_monkey
        .values()
        .find(|monkey| monkey.borrow().name == "root")
        .unwrap()
        .borrow()
        .id;

    for value in 0..100000000 {
        println!("{}", value);
        if solve(id_to_monkey.clone(), root_id, value) {
            println!("{}", value);
            return;
        }
    }
    panic!("Failed to find value");
}
