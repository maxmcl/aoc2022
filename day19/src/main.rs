use std::collections::{BinaryHeap, HashSet, VecDeque};
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::IndexMut;

#[derive(Debug, Clone, Copy)]
enum Resource {
    Ore,
    Clay,
    Obsidian,
    Geode,
}

#[derive(Debug)]
struct Cost {
    n_ore: u8,
    n_clay: u8,
    n_obsidian: u8,
}

impl Cost {
    fn maybe_buy(&self, state: &State) -> Option<State> {
        if state.n_ore >= self.n_ore
            && state.n_clay >= self.n_clay
            && state.n_obsidian >= self.n_obsidian
        {
            let mut next = state.clone();
            next.n_ore -= self.n_ore;
            next.n_clay -= self.n_clay;
            next.n_obsidian -= self.n_obsidian;

            return Some(next);
        }
        None
    }
}

#[derive(Debug)]
struct Blueprint {
    ore_robot_cost: Cost,
    clay_robot_cost: Cost,
    obsidian_robot_cost: Cost,
    geode_robot_cost: Cost,
}

impl Blueprint {
    fn maybe_create_robot(&self, state: &State, resource: Resource) -> Option<State> {
        use Resource::*;
        match resource {
            Ore => self.ore_robot_cost.maybe_buy(state),
            Clay => self.clay_robot_cost.maybe_buy(state),
            Obsidian => self.obsidian_robot_cost.maybe_buy(state),
            Geode => self.geode_robot_cost.maybe_buy(state),
        }
    }
}

impl From<&str> for Blueprint {
    fn from(line: &str) -> Blueprint {
        /*
          Blueprint 1: Each ore robot costs 4 ore. Each clay robot costs 2 ore. Each obsidian robot costs 3 ore and 14 clay. Each geode robot costs 2 ore and 7 obsidian.
        */
        let (_, line) = line.split_once(": ").unwrap();
        let line = line.strip_prefix("Each ore robot costs ").unwrap();
        let (ore_robot_ore_cost, line) = line.split_once(' ').unwrap();

        let line = line.strip_prefix("ore. Each clay robot costs ").unwrap();
        let (clay_robot_ore_cost, line) = line.split_once(' ').unwrap();

        let line = line
            .strip_prefix("ore. Each obsidian robot costs ")
            .unwrap();
        let (obsidian_robot_ore_cost, line) = line.split_once(' ').unwrap();
        let line = line.strip_prefix("ore and ").unwrap();
        let (obsidian_robot_clay_cost, line) = line.split_once(' ').unwrap();

        let line = line.strip_prefix("clay. Each geode robot costs ").unwrap();
        let (geode_robot_ore_cost, line) = line.split_once(' ').unwrap();
        let line = line.strip_prefix("ore and ").unwrap();
        let (geode_robot_obsidian_cost, line) = line.split_once(' ').unwrap();
        line.strip_prefix("obsidian.").unwrap();

        Blueprint {
            ore_robot_cost: Cost {
                n_ore: ore_robot_ore_cost
                    .parse()
                    .expect("Failed to parse ore robot ore cost"),
                n_clay: 0,
                n_obsidian: 0,
            },
            clay_robot_cost: Cost {
                n_ore: clay_robot_ore_cost
                    .parse()
                    .expect("Failed to parse clay robot ore cost"),
                n_clay: 0,
                n_obsidian: 0,
            },
            obsidian_robot_cost: Cost {
                n_ore: obsidian_robot_ore_cost
                    .parse()
                    .expect("Failed to parse obsidian robot ore cost"),
                n_clay: obsidian_robot_clay_cost
                    .parse()
                    .expect("Failed to parse obsidian robot clay cost"),
                n_obsidian: 0,
            },
            geode_robot_cost: Cost {
                n_ore: geode_robot_ore_cost
                    .parse()
                    .expect("Failed to parse george robot ore cost"),
                n_clay: 0,
                n_obsidian: geode_robot_obsidian_cost
                    .parse()
                    .expect("Failed to parse geode robot obsidian cost"),
            },
        }
    }
}

fn prepare() -> Vec<Blueprint> {
    let reader = BufReader::new(
        File::open(env::args().nth(1).expect("usage: <bin> <filename>"))
            .expect("Failed to open file"),
    );
    reader
        .lines()
        .filter_map(|line| {
            let line = line.expect("Invalid line");
            if line.is_empty() {
                return None;
            }
            Some(Blueprint::from(line.as_str()))
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct State {
    n_ore: u8,
    n_clay: u8,
    n_obsidian: u8,
    n_geodes: u8,
    n_ore_robots: u8,
    n_clay_robots: u8,
    n_obsidian_robots: u8,
    n_geode_robots: u8,
}

impl State {
    fn new() -> Self {
        Self {
            n_ore: 0,
            n_clay: 0,
            n_obsidian: 0,
            n_geodes: 0,
            n_ore_robots: 1,
            n_clay_robots: 0,
            n_obsidian_robots: 0,
            n_geode_robots: 0,
        }
    }

    fn harvest(&mut self) {
        self.n_ore += self.n_ore_robots;
        self.n_clay += self.n_clay_robots;
        self.n_obsidian += self.n_obsidian_robots;
        self.n_geodes += self.n_geode_robots;
    }

    fn create(&self, blueprint: &Blueprint) -> impl Iterator<Item = (Self, Resource)> {
        let mut temp: [Option<(Self, Resource)>; 4] = Default::default();
        use Resource::*;
        const RESOURCES: [Resource; 4] = [Ore, Clay, Obsidian, Geode];

        for (index, resource) in RESOURCES.iter().enumerate() {
            if let Some(state) = blueprint.maybe_create_robot(self, *resource) {
                *temp.index_mut(index) = Some((state, *resource));
            }
        }

        temp.into_iter().flatten()
    }

    fn finish_create(&mut self, resource: Resource) {
        use Resource::*;
        match resource {
            Ore => self.n_ore_robots += 1,
            Clay => self.n_clay_robots += 1,
            Obsidian => self.n_obsidian_robots += 1,
            Geode => self.n_geode_robots += 1,
        }
    }
}

fn find_largest_number_of_geodes(blueprint: &Blueprint) -> u8 {
    const MAX_TIME: u8 = 24;

    let mut to_visit: VecDeque<State> = Default::default();
    to_visit.push_back(State::new());

    let mut visited: HashSet<State> = Default::default();

    const BEST_SIZE: usize = 1;
    type Score = std::cmp::Reverse<u8>;
    let mut best_states: BinaryHeap<Score> = BinaryHeap::default();

    let mut push_if_not_visited = |state: State, to_visit: &mut VecDeque<_>| {
        if best_states.len() == BEST_SIZE {
            if state.n_geodes < best_states.peek().unwrap().0 {
                // Drop this state
                return;
            } else {
                best_states.pop();
            }
        }
        best_states.push(std::cmp::Reverse(state.n_geodes));
        if visited.insert(state.clone()) {
            to_visit.push_back(state);
        }
    };

    for time in 1..=MAX_TIME {
        println!("{}", time);
        for _ in 0..to_visit.len() {
            let state = to_visit.pop_front().unwrap();

            {
                let mut next = state.clone();
                next.harvest();
                push_if_not_visited(next, &mut to_visit);
            }

            for (mut next, resource) in state.create(blueprint) {
                next.harvest();
                next.finish_create(resource);
                push_if_not_visited(next, &mut to_visit);
            }
        }
    }

    to_visit
        .into_iter()
        .map(|state| state.n_geodes)
        .max()
        .unwrap()
}

fn main() {
    let blueprints = prepare();

    let n_geodes = blueprints
        .iter()
        .map(find_largest_number_of_geodes)
        .collect::<Vec<_>>();

    println!(
        "{}",
        n_geodes
            .iter()
            .enumerate()
            .map(|(index, n)| (index + 1) * (*n as usize))
            .sum::<usize>(),
    );
}
