use std::collections::hash_map::Entry::Vacant;
use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

type BoxedError = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, BoxedError>;
type Id = usize;
type FlowRate = u64;
type BitMask = u64;
type Cost = u8;
type Time = u8;
const MAX_TIME: Time = 30;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Tunnel {
    id: Id,
    cost: Cost,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Valve {
    flow_rate: FlowRate,
    id: Id,
    tunnels: Vec<Tunnel>,
}

impl Valve {
    fn pop_if_has_tunnel_to(&mut self, other: &Valve) -> Option<Tunnel> {
        if let Some(pos) = self.tunnels.iter().position(|tunnel| tunnel.id == other.id) {
            return Some(self.tunnels.swap_remove(pos));
        }
        None
    }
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

fn prepare() -> Result<(HashMap<Id, Valve>, VecDeque<Solution>)> {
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

    let mut valves = temp_valves
        .iter()
        .map(|temp_valve| {
            let tunnels = temp_valve
                .tunnels
                .iter()
                .map(|name| Tunnel {
                    id: name_to_position[name.as_str()],
                    cost: 1,
                })
                .collect::<Vec<Tunnel>>();
            Valve {
                flow_rate: temp_valve.flow_rate,
                id: name_to_position[temp_valve.name.as_str()],
                tunnels,
            }
        })
        .collect::<Vec<_>>();

    // Prune 0 flow rate valves
    let mut start_id_to_cost: HashMap<Id, Cost> = Default::default();
    start_id_to_cost.insert(valves.first().unwrap().id, 0);

    for pruned_id in valves
        .iter()
        .filter_map(|valve| {
            if valve.flow_rate == 0 {
                return Some(valve.id);
            }
            None
        })
        .collect::<HashSet<_>>()
    {
        let pruned_valve = valves.remove(
            valves
                .iter()
                .position(|valve| valve.id == pruned_id)
                .unwrap(),
        );

        for valve in &mut valves {
            if let Some(popped_tunnel) = valve.pop_if_has_tunnel_to(&pruned_valve) {
                let mut temp = pruned_valve
                    .tunnels
                    .iter()
                    .filter(|tunnel| {
                        // A valve can't lead to itself and we dont add valves that can already be visited
                        tunnel.id != valve.id
                            && !valve
                                .tunnels
                                .iter()
                                .any(|existing_tunnel| &existing_tunnel == tunnel)
                    })
                    .cloned()
                    .collect::<Vec<Tunnel>>();
                temp.iter_mut()
                    .for_each(|tunnel| tunnel.cost += popped_tunnel.cost);
                valve.tunnels.extend(temp);
            }
        }

        if let Some(cost) = start_id_to_cost.remove(&pruned_valve.id) {
            pruned_valve.tunnels.into_iter().for_each(|tunnel| {
                if let Vacant(entry) = start_id_to_cost.entry(tunnel.id) {
                    entry.insert(cost + tunnel.cost);
                }
            });
        }
    }

    Ok((
        valves.into_iter().map(|valve| (valve.id, valve)).collect(),
        start_id_to_cost.into_iter().map(Solution::new).collect(),
    ))
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Solution {
    flow_rate: FlowRate,
    time: Time,
    score: FlowRate,
    current_valve: Id,
    // Solution will get cloned a lot, we don't want to store a HashSet as it's heap allocated
    activated_valves: BitMask,
}

impl Solution {
    fn new(pair: (Id, Cost)) -> Self {
        Self {
            current_valve: pair.0,
            time: pair.1,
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

        println!("{:?} {:?}", self, next);

        next
    }

    /** Create a Solution from the valves it can visit
     */
    fn explore<'a>(
        &'a self,
        id_to_valve: &'a HashMap<Id, Valve>,
    ) -> impl Iterator<Item = Self> + 'a {
        let valve = &id_to_valve[&self.current_valve];
        valve.tunnels.iter().map(|tunnel| {
            let mut next = self.clone();
            next.current_valve = valve.id;
            next.time += tunnel.cost;
            next
        })
    }

    fn update_score(&mut self) {
        self.score += self.flow_rate;
    }

    fn is_done(&mut self) -> bool {
        self.time >= MAX_TIME - 1
    }
}

fn main() -> Result<()> {
    let (id_to_valve, mut solutions) = prepare()?;

    let mut seen_solutions: HashSet<_> = Default::default();
    let mut push_if_unseen = |next: Solution, solutions: &mut VecDeque<Solution>| {
        if seen_solutions.insert((next.current_valve, next.score, next.activated_valves)) {
            solutions.push_back(next);
        }
    };
    let mut best_score = 0;

    while let Some(mut solution) = solutions.pop_front() {
        dbg!(&solution);
        solution.update_score();

        if solution.is_done() {
            // All actions take 1 minute, the score can't change after this point
            best_score = std::cmp::max(best_score, solution.score);
            continue;
        }

        let valve = &id_to_valve[&solution.current_valve];

        if solution.has_not_activated(valve) {
            push_if_unseen(solution.activate(valve), &mut solutions);
        }

        for next in solution.explore(&id_to_valve) {
            push_if_unseen(next, &mut solutions);
        }
    }

    println!("Best: {}", best_score);

    Ok(())
}
