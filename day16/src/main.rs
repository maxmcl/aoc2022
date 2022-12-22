use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

type BoxedError = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, BoxedError>;
type Id = usize;
type FlowRate = u64;
type Cost = u8;
type Time = u8;
const MAX_TIME: Time = 30;

#[derive(Debug, Clone)]
struct Tunnel {
    id: Id,
    cost: Cost,
}

#[derive(Debug, Clone)]
struct Valve {
    flow_rate: FlowRate,
    id: Id,
    leads_to: Vec<Tunnel>,
}

struct TempValve {
    flow_rate: FlowRate,
    name: String,
    leads_to: Vec<String>,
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

        let leads_to: Vec<String> = match second.strip_prefix("tunnels lead to valves ") {
            Some(stripped) => stripped.split(", ").map(|split| split.to_owned()).collect(),
            None => match second.strip_prefix("tunnel leads to valve ") {
                Some(stripped) => vec![stripped.to_owned()],
                None => panic!("Invalid format: {}", second),
            },
        };

        Ok(Self {
            flow_rate: flow_rate.parse()?,
            name: name.to_owned(),
            leads_to,
        })
    }
}

fn prepare() -> Result<Vec<Valve>> {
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

    Ok(temp_valves
        .iter()
        .map(|temp_valve| {
            let leads_to = temp_valve
                .leads_to
                .iter()
                .map(|name| Tunnel {
                    id: name_to_position[name.as_str()],
                    cost: 1,
                })
                .collect::<Vec<Tunnel>>();
            Valve {
                flow_rate: temp_valve.flow_rate,
                id: name_to_position[temp_valve.name.as_str()],
                leads_to,
            }
        })
        .collect())
}

fn main() -> Result<()> {
    let valves = prepare();
    Ok(())
}
