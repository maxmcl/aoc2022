use std::cell::{RefCell, RefMut};
use std::collections::{HashMap, VecDeque};
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

type Value = u128;
type Id = usize;
type Name = String;

#[derive(Debug, Clone)]
enum Operation {
    Value(Value),
    Plus(Id, Id),
    Minus(Id, Id),
    Multiply(Id, Id),
    Divide(Id, Id),
    Input,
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

    let mut temp: HashMap<Id, RefCell<Monkey>> = reader
        .lines()
        .filter_map(|line| {
            let line = line.expect("Invalid line");
            if line.is_empty() {
                return None;
            }
            let monkey = Monkey::new(line, &mut get_id_for_name);
            Some((monkey.id, RefCell::new(monkey)))
        })
        .collect();

    // Inject human input
    temp.get_mut(&name_to_id["humn"])
        .unwrap()
        .get_mut()
        .operation = Operation::Input;

    temp
}

fn pop_human_input_ids(to_visit: &mut Vec<(Id, Id)>) {
    // We have a user input and a computed value, nothing else we can do
    // We don't want to revisit this node, we need to walk back in the chain
    let mut buffer: VecDeque<(Id, Id)> = Default::default();
    let mut remove = to_visit.pop().unwrap();
    while let Some(previous) = to_visit.pop() {
        // Check if we found the parent node to a user input node
        if previous.1 == remove.0 {
            // Update it, we keep going higher up the chain
            remove = previous;
        } else {
            // Otherwise, we keep those nodes in the stack so that we can explore them
            buffer.push_front(previous);
        }
    }

    to_visit.extend(buffer);
}

fn handle_operation<F: FnMut(Value, Value, RefMut<Monkey>)>(
    id1: Id,
    id2: Id,
    mut f: F,
    id_to_monkey: &HashMap<Id, RefCell<Monkey>>,
    to_visit: &mut Vec<(Id, Id)>,
    monkey: RefMut<Monkey>,
) {
    let id = monkey.id;
    let need1 = id_to_monkey[&id1].borrow();
    let need2 = id_to_monkey[&id2].borrow();
    match (&need1.operation, &need2.operation) {
        (Operation::Value(value1), Operation::Value(value2)) => {
            f(*value1, *value2, monkey);
            to_visit.pop();
        }
        (Operation::Value(_), Operation::Input) => {
            // We don't need to use previous ids but the pattern matching with the 4*2 values gets tedious
            pop_human_input_ids(to_visit);
        }
        (Operation::Input, Operation::Value(_)) => {
            pop_human_input_ids(to_visit);
        }
        (Operation::Input, Operation::Input) => unreachable!("Impossible"),
        (Operation::Value(_), _) => {
            to_visit.push((id, id2));
        }
        (_, Operation::Value(_)) => {
            to_visit.push((id, id1));
        }
        (_, _) => {
            to_visit.push((id, id1));
            to_visit.push((id, id2));
        }
    }
}

fn solve(id_to_monkey: &HashMap<Id, RefCell<Monkey>>, root_id: Id) -> Operation {
    let mut to_visit = vec![(root_id, root_id)];

    while let Some((_, id)) = to_visit.last() {
        let monkey = id_to_monkey[id].borrow_mut();

        match monkey.operation {
            Operation::Plus(id1, id2) => handle_operation(
                id1,
                id2,
                |value1: Value, value2: Value, mut monkey: RefMut<Monkey>| {
                    monkey.operation = Operation::Value(value1 + value2);
                },
                id_to_monkey,
                &mut to_visit,
                monkey,
            ),
            Operation::Minus(id1, id2) => handle_operation(
                id1,
                id2,
                |value1: Value, value2: Value, mut monkey: RefMut<Monkey>| {
                    monkey.operation = Operation::Value(value1 - value2);
                },
                id_to_monkey,
                &mut to_visit,
                monkey,
            ),
            Operation::Multiply(id1, id2) => handle_operation(
                id1,
                id2,
                |value1: Value, value2: Value, mut monkey: RefMut<Monkey>| {
                    monkey.operation = Operation::Value(value1 * value2);
                },
                id_to_monkey,
                &mut to_visit,
                monkey,
            ),
            Operation::Divide(id1, id2) => handle_operation(
                id1,
                id2,
                |value1: Value, value2: Value, mut monkey: RefMut<Monkey>| {
                    monkey.operation = Operation::Value(value1 / value2);
                },
                id_to_monkey,
                &mut to_visit,
                monkey,
            ),
            _ => unreachable!("Impossible"),
        }
    }
    id_to_monkey[&root_id].borrow().operation.clone()
}

fn handle_reverse_operation<F1: FnMut(Value), F2: FnMut(Value)>(
    id1: Id,
    id2: Id,
    mut f1: F1,
    mut f2: F2,
    id_to_monkey: &HashMap<Id, RefCell<Monkey>>,
    to_visit: &mut Vec<Id>,
) {
    let monkey1 = &id_to_monkey[&id1];
    let monkey2 = &id_to_monkey[&id2];
    // Check which one doesn't have a Value. It means it holds the user input and we have to keep moving in that direction
    match (&monkey1.borrow().operation, &monkey2.borrow().operation) {
        (Operation::Value(value1), _) => {
            f1(*value1);
            to_visit.push(id2);
        }
        (_, Operation::Value(value2)) => {
            f2(*value2);
            to_visit.push(id1);
        }
        _ => panic!("Impossible"),
    }
}

fn reverse_solve(
    id_to_monkey: &HashMap<Id, RefCell<Monkey>>,
    value: RefCell<Value>,
    id: Id,
) -> Operation {
    let mut to_visit = vec![id];

    while let Some(id) = to_visit.pop() {
        let monkey = &id_to_monkey[&id];

        // The reverse operations are different depending if it's the first or second argument
        match monkey.borrow().operation {
            Operation::Plus(id1, id2) => handle_reverse_operation(
                id1,
                id2,
                // next = value1 + value2
                |value1: Value| *value.borrow_mut() -= value1,
                |value2: Value| *value.borrow_mut() -= value2,
                id_to_monkey,
                &mut to_visit,
            ),
            Operation::Minus(id1, id2) => handle_reverse_operation(
                id1,
                id2,
                // next = value1 - value2
                |value1: Value| {
                    let temp = value1 - *value.borrow_mut();
                    *value.borrow_mut() = temp;
                },
                |value2: Value| *value.borrow_mut() += value2,
                id_to_monkey,
                &mut to_visit,
            ),
            Operation::Multiply(id1, id2) => handle_reverse_operation(
                id1,
                id2,
                // next = value1 * value2
                |value1: Value| *value.borrow_mut() /= value1,
                |value2: Value| *value.borrow_mut() /= value2,
                id_to_monkey,
                &mut to_visit,
            ),
            Operation::Divide(id1, id2) => handle_reverse_operation(
                id1,
                id2,
                // next = value1 / value2
                |value1: Value| {
                    let temp = value1 / *value.borrow_mut();
                    *value.borrow_mut() = temp;
                },
                |value2: Value| *value.borrow_mut() *= value2,
                id_to_monkey,
                &mut to_visit,
            ),
            Operation::Input => break,
            _ => panic!("Impossible"),
        }
    }

    Operation::Value(value.into_inner())
}

fn main() {
    let mut id_to_monkey = prepare();

    let root_id = id_to_monkey
        .values()
        .find(|monkey| monkey.borrow().name == "root")
        .unwrap()
        .borrow()
        .id;

    let id1: Id;
    let id2: Id;
    if let Operation::Plus(root_id1, root_id2) = id_to_monkey[&root_id].borrow().operation {
        id1 = root_id1;
        id2 = root_id2;
    } else {
        unreachable!("Root has equal operation");
    }
    solve(&id_to_monkey, id1);
    // The id2 branch doesn't depend on the user
    let value: RefCell<Value>;
    if let Operation::Value(solve_value) = solve(&id_to_monkey, id2) {
        dbg!(&solve_value);
        value = RefCell::new(solve_value);
    } else {
        panic!("The id2 branch didn't provide a solution");
    }

    // We need to reverse the graph! We start from value, go to id2, all the way to the user input
    if let Operation::Value(solve_value) = reverse_solve(&id_to_monkey, value, id1) {
        println!("{}", solve_value);

        {
            let mut human = id_to_monkey
                .values_mut()
                .find(|monkey| monkey.borrow().name == "humn")
                .unwrap()
                .borrow_mut();
            human.operation = Operation::Value(solve_value);
        }

        dbg!(solve(&id_to_monkey, id1));

        return;
    }
    panic!("Failed to solve the reverse graph");
}
