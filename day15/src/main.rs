use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

type BoxedError = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, BoxedError>;
type Pos = isize;

#[derive(Debug, Clone, PartialEq)]
struct Coord {
    x: Pos,
    y: Pos,
}

impl Coord {
    fn distance(&self, coord: &Coord) -> Pos {
        (self.x - coord.x).abs() + (self.y - coord.y).abs()
    }
}

impl FromStr for Coord {
    type Err = BoxedError;

    fn from_str(line: &str) -> Result<Self> {
        let (x, y) = line.split_once(", ").unwrap();
        Ok(Self {
            x: x.strip_prefix("x=").unwrap().parse()?,
            y: y.strip_prefix("y=").unwrap().parse()?,
        })
    }
}

#[derive(Debug)]
struct SensorBeaconPair {
    sensor: Coord,
    distance: Pos,
}

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd)]
struct RowResult {
    min: Pos,
    max: Pos,
}

impl RowResult {
    fn has_overlap(&self, other: &Self) -> bool {
        !(self.max < other.min || self.min > other.max)
    }
    fn merge(&mut self, other: Self) {
        self.min = std::cmp::min(self.min, other.min);
        self.max = std::cmp::max(self.max, other.max);
    }
}

impl SensorBeaconPair {
    fn new(sensor: Coord, beacon: Coord) -> Self {
        let distance = sensor.distance(&beacon);
        Self { sensor, distance }
    }

    /** Finds the number of positions on a given row that produce a distance to sensor that is inferior to the distance between this sensor and its closest beacon
         M A T H S
         we're looking for z
         distance > |sensor.x - z| + |sensor.y - y|
         distance - distance_y > |sensor.x - z|
         <=>
         distance - distance_y > sensor.x - z
         distance - distance_y > -sensor.x + z
         <=>
         (distance - distance_y) + sensor.x > z > sensor.x - (distance - distance_y)
    */
    fn find_no_sensor_on_row(&self, y: Pos) -> Option<RowResult> {
        let distance = self.distance - (self.sensor.y - y).abs();
        let clip = |value: Pos| std::cmp::max(std::cmp::min(value, MAX), MIN);
        let min = clip(self.sensor.x - distance);
        let max = clip(self.sensor.x + distance);
        if max >= min {
            return Some(RowResult { min, max });
        }
        None
    }
}

impl FromStr for SensorBeaconPair {
    type Err = BoxedError;

    fn from_str(line: &str) -> Result<Self> {
        let (sensor, beacon) = line
            .strip_prefix("Sensor at ")
            .unwrap()
            .split_once(": closest beacon is at ")
            .unwrap();
        Ok(Self::new(
            Coord::from_str(sensor)?,
            Coord::from_str(beacon)?,
        ))
    }
}

const MAX: Pos = 4000000;
const MIN: Pos = 0;

fn main() -> Result<()> {
    let reader = BufReader::new(File::open(
        env::args().nth(1).expect("usage: <bin> <filename>"),
    )?);

    let pairs = reader
        .lines()
        .map(|line| {
            SensorBeaconPair::from_str(&line.expect("Invalid line"))
                .expect("Invalid SensorBeaconPair")
        })
        .collect::<Vec<SensorBeaconPair>>();

    // Find the row with a single position missing
    for row in 0..MAX {
        let mut positions_on_row = pairs
            .iter()
            .filter_map(|pair| pair.find_no_sensor_on_row(row))
            .collect::<Vec<RowResult>>();

        positions_on_row.sort();

        let mut iter = positions_on_row.into_iter();
        let mut merged = iter.next().unwrap();

        for other in iter {
            if merged.has_overlap(&other) {
                merged.merge(other);
            } else {
                // Found the gap
                let col = merged.max + 1;
                println!("{}, {} => signal = {}", col, row, col * MAX + row);
                return Ok(());
            }
        }
    }

    Ok(())
}
