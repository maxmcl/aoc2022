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
const MAX_TIME: Time = 26;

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

type Player = usize;
const N_PLAYERS: usize = 2;

#[derive(Debug, Clone)]
struct Solution {
    flow_rate: FlowRate,
    time: Time,
    score: FlowRate,
    current_valves: [Id; N_PLAYERS],
    // Solution will get cloned a lot, we don't want to store a HashSet as it's heap allocated
    activated_valves: BitMask,
}

impl Solution {
    fn new(id: Id) -> Self {
        Self {
            current_valves: [id; N_PLAYERS],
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

        next
    }

    fn increment_time(&mut self) {
        self.time += 1;
    }

    /** Create a Solution from the valves it can visit
     */
    fn explore<'a>(
        &'a self,
        valve: &'a Valve,
        player: &'a Player,
    ) -> impl Iterator<Item = Self> + 'a {
        valve.tunnels.iter().map(|tunnel| {
            let mut next = self.clone();
            next.current_valves[*player] = *tunnel;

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

/** Let a player perform an action from a given solution, in which another player might've already taken an action (in the same minute)
 */
fn perform_player_actions<F: FnMut(Solution, &mut VecDeque<Solution>)>(
    valves: &Vec<Valve>,
    player: Id,
    current_valve: Id,
    solution: Solution,
    push_if_unseen: &mut F,
) -> VecDeque<Solution> {
    let mut solutions = VecDeque::default();
    let valve = &valves[current_valve];

    if solution.has_not_activated(valve) && valve.flow_rate > 0 {
        push_if_unseen(solution.activate(valve), &mut solutions);
    }

    for next in solution.explore(valve, &player) {
        push_if_unseen(next, &mut solutions);
    }

    solutions
}

fn main() -> Result<()> {
    let (valves, mut solutions) = prepare()?;

    let mut seen_solutions: HashSet<_> = HashSet::from_iter(solutions.iter().map(|solution| {
        (
            solution.current_valves,
            solution.score,
            solution.activated_valves,
        )
    }));

    let mut push_if_unseen = |next: Solution, solutions: &mut VecDeque<Solution>| {
        if seen_solutions.insert((next.current_valves, next.score, next.activated_valves)) {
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

        // In part 2, we can perform N_PLAYERS moves per minute
        // A simple solution is to make each player play on the solution produced by the previous player, and only increment the time once we rounded up all solutions coming from all the successive actions
        let mut previous_player_solutions = VecDeque::default();
        previous_player_solutions.push_back(solution.clone());

        for (player, current_valve) in solution.current_valves.iter().enumerate() {
            for _ in 0..previous_player_solutions.len() {
                let temp = perform_player_actions(
                    &valves,
                    player,
                    *current_valve,
                    previous_player_solutions.pop_front().unwrap(),
                    &mut push_if_unseen,
                );
                previous_player_solutions.extend(temp);
            }
        }

        previous_player_solutions
            .iter_mut()
            .for_each(|solution| solution.increment_time());

        solutions.extend(previous_player_solutions)
    }

    println!("Best: {}", best_score);
    Ok(())
}
