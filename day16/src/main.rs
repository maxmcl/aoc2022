use std::collections::hash_map::Entry::Vacant;
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

type BoxedError = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, BoxedError>;
type Name = String;
type FlowRate = u64;
type Cost = u8;
type Time = u8;

#[derive(Debug, Clone)]
struct Tunnel {
    name: Name,
    cost: Cost,
}

#[derive(Debug, Clone)]
struct Valve {
    flow_rate: FlowRate,
    name: Name,
    leads_to: Vec<Tunnel>,
}

impl Valve {
    fn pop_if_leads_to(&mut self, other: &Valve) -> Option<Tunnel> {
        if let Some(pos) = self
            .leads_to
            .iter()
            .position(|tunnel| tunnel.name == other.name)
        {
            return Some(self.leads_to.swap_remove(pos));
        }
        None
    }
}

impl FromStr for Valve {
    type Err = BoxedError;

    fn from_str(line: &str) -> Result<Self> {
        // Valve AA has flow rate=0; tunnel(s) lead to valve(s) DD, II, BB
        let (first, second) = line.split_once("; ").unwrap();

        let (name, flow_rate) = first
            .strip_prefix("Valve ")
            .unwrap()
            .split_once(" has flow rate=")
            .unwrap();

        let valves: Vec<String> = match second.strip_prefix("tunnels lead to valves ") {
            Some(stripped) => stripped.split(", ").map(|split| split.to_owned()).collect(),
            None => match second.strip_prefix("tunnel leads to valve ") {
                Some(stripped) => vec![stripped.to_owned()],
                None => panic!("Invalid format: {}", second),
            },
        };

        Ok(Self {
            flow_rate: flow_rate.parse()?,
            name: name.to_owned(),
            leads_to: valves
                .into_iter()
                .map(|name| Tunnel { name, cost: 1 })
                .collect(),
        })
    }
}

// TODO: use lifetimes, should be safe since the name_to_value outlives it
#[derive(Debug, Clone)]
struct Solution {
    flow_rate: FlowRate,
    score: FlowRate,
    current_valve: Name,
    time: Time,
    activated: HashSet<Name>,
}

impl Solution {
    fn new(pair: (Name, Cost)) -> Self {
        Self {
            current_valve: pair.0,
            flow_rate: 0,
            score: 0,
            time: pair.1, // we might've moved from the actual start
            activated: Default::default(),
        }
    }

    fn current_is_not_activated(&self) -> bool {
        !self.activated.contains(&self.current_valve)
    }

    fn activate(&mut self, valve: &Valve) {
        self.activated.insert(valve.name.clone());
        self.flow_rate += valve.flow_rate;
        // Activating a valve takes 1 min
        self.time += 1;

        self.update_flow_rate();
    }

    fn is_done(&self) -> bool {
        self.time >= MAX_TIME
    }

    fn visit(&mut self, tunnel: &Tunnel) {
        self.current_valve = tunnel.name.clone();
        for _ in 0..tunnel.cost {
            self.time += 1;
            if !self.update_flow_rate() {
                break;
            }
        }
    }

    fn update_flow_rate(&mut self) -> bool {
        if self.is_done() {
            println!("Done!");
            return false;
        }
        self.score += self.flow_rate;
        println!(
            "Time = {}, score = {}, flow rate = {}",
            self.time, self.score, self.flow_rate
        );
        true
    }

    /** A simple upper bound on the Solution is to assume we can visit all non visited valves in order of decreasing flow rate by moving one
     */
    fn bound(&self, sorted_valves: &Vec<Valve>) -> FlowRate {
        let mut solution = self.clone();
        for valve in sorted_valves {
            if !solution.activated.contains(&valve.name) {
                continue;
            }
            // We're visiting the highest flow rate unactivated valve
            solution.activate(&valve);
            if solution.is_done() {
                break;
            }
            // We move to the next unactivated highest flow rate valve
            solution.time += 1;
            if !solution.update_flow_rate() {
                break;
            }
        }

        // We've "visited" all valves, just wait until the end
        while solution.update_flow_rate() {
            solution.time += 1;
        }

        solution.score
    }

    fn branch(&mut self) {
        todo!()
    }
}

type NameToValve = HashMap<Name, Valve>;

/** Collapse zero valued flow rates into valves with a higher cost to reach
 */
fn prune(mut name_to_valve: NameToValve, first: Name) -> (NameToValve, Vec<Solution>) {
    let keys_to_prune = name_to_valve
        .iter()
        .filter_map(|(key, valve)| {
            if valve.flow_rate == 0 {
                return Some(key.clone());
            }
            None
        })
        .collect::<Vec<String>>();

    let mut start_to_cost: HashMap<Name, Cost> = Default::default();
    start_to_cost.insert(first, 0);

    for key_to_prune in keys_to_prune {
        let valve_to_prune = name_to_valve.remove(&key_to_prune).unwrap();
        // Find all valves leading to prune valve and update them
        for valve in name_to_valve.values_mut() {
            if let Some(popped_tunnel) = valve.pop_if_leads_to(&valve_to_prune) {
                // Replaced prune valve by its lead to, with an incremented cost
                let mut temp = valve_to_prune
                    .leads_to
                    .iter()
                    .filter(|tunnel| {
                        // A valve can't lead to itself and we dont add valves that can already be visited
                        tunnel.name != valve.name
                            && !valve
                                .leads_to
                                .iter()
                                .any(|existing_tunnel| existing_tunnel.name == tunnel.name)
                    })
                    .cloned()
                    .collect::<Vec<Tunnel>>();
                temp.iter_mut()
                    .for_each(|tunnel| tunnel.cost += popped_tunnel.cost);
                valve.leads_to.extend(temp);
            }
        }

        // Make sure the list of start_to_cost solutions is also updated accordingly
        if let Some(cost) = start_to_cost.remove(&key_to_prune) {
            // Replace the popped valve by where it leads to
            valve_to_prune.leads_to.into_iter().for_each(|lead_to| {
                if let Vacant(entry) = start_to_cost.entry(lead_to.name) {
                    entry.insert(cost + lead_to.cost);
                }
            });
        }
    }

    (
        name_to_valve,
        start_to_cost.into_iter().map(Solution::new).collect(),
    )
}

const MAX_TIME: Time = 30;

/** To get an initial bound that makes sense, we implement a basic strategy where we turn on every valve we reach until we run out of time
 */
fn get_initial_solution(name_to_valve: &NameToValve, mut solution: Solution) -> FlowRate {
    while !solution.is_done() {
        let valve = &name_to_valve[&solution.current_valve];
        if solution.current_is_not_activated() {
            // We activate the valve, increasing the solution's flow rate
            solution.activate(valve);
        } else {
            // Move to any unactivated valve, otherwise move to the first valve
            let tunnel = valve
                .leads_to
                .iter()
                .find(|tunnel| !solution.activated.contains(&tunnel.name))
                .or(valve.leads_to.first())
                .unwrap();
            solution.visit(tunnel);
        }
    }
    solution.score
}

fn branch_and_bound(
    name_to_valve: &NameToValve,
    sorted_valves: &Vec<&Valve>,
    mut best_solution: FlowRate,
    mut solutions: Vec<Solution>,
) {
    todo!()
}

fn main() -> Result<()> {
    let reader = BufReader::new(File::open(
        env::args().nth(1).expect("usage: <bin> <filename>"),
    )?);

    let mut lines = reader.lines();

    // Keep track of the starting point
    let first = Valve::from_str(&lines.next().unwrap()?)?;

    let mut name_to_valve = lines
        .map(|line| {
            let valve = Valve::from_str(&line.expect("Invalid line")).expect("Invalid Valve");
            (valve.name.clone(), valve)
        })
        .collect::<NameToValve>();

    let first_name = first.name.clone();
    name_to_valve.insert(first_name.clone(), first);

    let solutions: Vec<Solution>;
    (name_to_valve, solutions) = prune(name_to_valve, first_name);

    let mut best_solution: FlowRate =
        get_initial_solution(&name_to_valve, solutions.first().unwrap().clone());
    println!("{}", best_solution);

    let mut sorted_valves = name_to_valve.values().collect::<Vec<_>>();
    sorted_valves.sort_by_key(|valve| std::cmp::Reverse(valve.flow_rate));

    dbg!(&sorted_valves);

    branch_and_bound(&name_to_valve, &sorted_valves, best_solution, solutions);

    Ok(())
}
