use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

type BoxedError = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, BoxedError>;
type Id = usize;
type FlowRate = u16;
type BitMask = u64;
type Time = u8;
const MAX_TIME: Time = 30;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Valve {
    flow_rate: FlowRate,
    id: Id,
    tunnels: Vec<Id>,
}

struct TempValve {
    flow_rate: FlowRate,
    name: String,
    tunnels: Vec<String>,
}

impl FromStr for TempValve {
    type Err = BoxedError;

    fn from_str(line: &str) -> Result<Self> {
        // Valve AA has flow rate=0; tunnel(s) lead to valve(s) DD, II, BB
        let (first, second) = line.split_once("; ").unwrap();

        let (name, flow_rate) = first
            .strip_prefix("Valve ")
            .unwrap()
            .split_once(" has flow rate=")
            .unwrap();

        let tunnels: Vec<String> = match second.strip_prefix("tunnels lead to valves ") {
            Some(stripped) => stripped.split(", ").map(|split| split.to_owned()).collect(),
            None => match second.strip_prefix("tunnel leads to valve ") {
                Some(stripped) => vec![stripped.to_owned()],
                None => panic!("Invalid format: {}", second),
            },
        };

        Ok(Self {
            flow_rate: flow_rate.parse()?,
            name: name.to_owned(),
            tunnels,
        })
    }
}

fn prepare() -> Result<(Vec<Valve>, VecDeque<Solution>)> {
    let reader = BufReader::new(File::open(
        env::args().nth(1).expect("usage: <bin> <filename>"),
    )?);

    let temp_valves: Vec<TempValve> = reader
        .lines()
        .map(|line| TempValve::from_str(&line.expect("Invalid line")).expect("Invalid Valve"))
        .collect();

    let name_to_position: HashMap<&str, Id> = temp_valves
        .iter()
        .enumerate()
        .map(|(ind, temp_valve)| (temp_valve.name.as_str(), ind))
        .collect();

    let valves = temp_valves
        .iter()
        .map(|temp_valve| {
            let tunnels = temp_valve
                .tunnels
                .iter()
                .map(|name| name_to_position[name.as_str()])
                .collect::<Vec<_>>();
            Valve {
                flow_rate: temp_valve.flow_rate,
                id: name_to_position[temp_valve.name.as_str()],
                tunnels,
            }
        })
        .collect::<Vec<_>>();

    // We start at AA...
    let aa_position = *name_to_position
        .iter()
        .find(|(name, _)| name == &&"AA")
        .unwrap()
        .1;
    let mut solutions = VecDeque::default();
    solutions.push_back(Solution::new(valves[aa_position].id));

    Ok((valves, solutions))
}

#[derive(Debug, Clone)]
struct Solution {
    flow_rate: FlowRate,
    time: Time,
    score: FlowRate,
    current_valve: Id,
    // Solution will get cloned a lot, we don't want to store a HashSet as it's heap allocated
    activated_valves: BitMask,
}

impl Solution {
    fn new(id: Id) -> Self {
        Self {
            current_valve: id,
            time: 1,
            flow_rate: 0,
            score: 0,
            activated_valves: 0,
        }
    }

    fn has_not_activated(&self, valve: &Valve) -> bool {
        self.activated_valves & (1 << valve.id) == 0
    }

    /** Create a Solution that activates a valve
     */
    fn activate(&self, valve: &Valve) -> Self {
        let mut next = self.clone();
        next.flow_rate += valve.flow_rate;
        next.activated_valves |= 1 << valve.id;
        next.time += 1;

        next
    }

    /** Create a Solution from the valves it can visit
     */
    fn explore<'a>(&'a self, valve: &'a Valve) -> impl Iterator<Item = Self> + 'a {
        valve.tunnels.iter().map(|tunnel| {
            let mut next = self.clone();
            next.current_valve = *tunnel;
            next.time += 1;

            next
        })
    }

    fn update_score(&mut self) {
        self.score += self.flow_rate;
    }

    fn is_done(&mut self) -> bool {
        self.time >= MAX_TIME
    }
}

fn main() -> Result<()> {
    let (valves, mut solutions) = prepare()?;

    let mut seen_solutions: HashSet<_> = HashSet::from_iter(solutions.iter().map(|solution| {
        (
            solution.current_valve,
            solution.score,
            solution.activated_valves,
        )
    }));

    let mut push_if_unseen = |next: Solution, solutions: &mut VecDeque<Solution>| {
        if seen_solutions.insert((next.current_valve, next.score, next.activated_valves)) {
            solutions.push_back(next);
        }
    };
    let mut best_score = 0;
    let mut best_scores = BinaryHeap::default();
    const CACHE_SIZE: usize = 1000;

    while let Some(mut solution) = solutions.pop_front() {
        solution.update_score();

        if solution.is_done() {
            best_score = std::cmp::max(best_score, solution.score);
            continue;
        }

        if best_scores.len() < CACHE_SIZE {
            // NOTE: Rust has a max heap, we want to pop the min so store Reverse
            best_scores.push(std::cmp::Reverse(solution.score));
        } else {
            let smallest_best = best_scores.peek().unwrap();
            if solution.score > smallest_best.0 {
                best_scores.pop();
                best_scores.push(std::cmp::Reverse(solution.score));
            } else {
                // Discard solution
                continue;
            }
        }

        let valve = &valves[solution.current_valve];

        if solution.has_not_activated(valve) && valve.flow_rate > 0 {
            push_if_unseen(solution.activate(valve), &mut solutions);
        }

        for next in solution.explore(valve) {
            push_if_unseen(next, &mut solutions);
        }
    }

    println!("Best: {}", best_score);
    Ok(())
}
