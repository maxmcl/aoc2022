use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

type BoxedError = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, BoxedError>;
type Name = String;
type FlowRate = u64;

#[derive(Debug, Clone)]
struct Tunnel {
    name: String,
    cost: u8,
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
            return Some(self.leads_to.remove(pos));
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

fn prune(mut name_to_valve: HashMap<Name, Valve>) -> HashMap<Name, Valve> {
    let keys_to_prune = name_to_valve
        .iter()
        .filter_map(|(key, valve)| {
            if valve.flow_rate == 0 {
                return Some(key.clone());
            }
            None
        })
        .collect::<Vec<String>>();
    dbg!(&keys_to_prune);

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
                            && valve
                                .leads_to
                                .iter()
                                .find(|existing_tunnel| existing_tunnel.name == tunnel.name)
                                .is_none()
                    })
                    .cloned()
                    .collect::<Vec<Tunnel>>();
                temp.iter_mut()
                    .for_each(|tunnel| tunnel.cost += popped_tunnel.cost);
                valve.leads_to.extend(temp);
            }
        }
    }

    name_to_valve
}

fn main() -> Result<()> {
    let reader = BufReader::new(File::open(
        env::args().nth(1).expect("usage: <bin> <filename>"),
    )?);

    let mut lines = reader.lines();

    let first = Valve::from_str(&lines.next().unwrap()?)?;

    let mut name_to_valve = lines
        .map(|line| {
            let valve = Valve::from_str(&line.expect("Invalid line")).expect("Invalid Valve");
            (valve.name.clone(), valve)
        })
        .collect::<HashMap<Name, Valve>>();

    // let first_name = first.name.clone();
    name_to_valve.insert(first.name.clone(), first);
    dbg!(&name_to_valve, name_to_valve.len());
    name_to_valve = prune(name_to_valve);
    dbg!(&name_to_valve, name_to_valve.len());

    // const TIME: u8 = 30;

    // while there is time
    // increase pressure
    // check if worth to open valve (>0), if so take action and decrease time or not
    // move to one of the valves and increase time

    Ok(())
}
