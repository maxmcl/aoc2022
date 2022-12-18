use std::collections::HashSet;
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
    beacon: Coord,
    distance: Pos,
}

impl SensorBeaconPair {
    fn new(sensor: Coord, beacon: Coord) -> Self {
        let distance = sensor.distance(&beacon);
        Self {
            sensor,
            beacon,
            distance,
        }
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
    fn find_no_sensor_on_row(&self, y: Pos) -> Vec<Pos> {
        let distance = self.distance - (self.sensor.y - y).abs();
        let range = ((self.sensor.x - distance)..=(self.sensor.x + distance)).collect();
        range
    }

    fn find_sensor_and_beacon_on_row(&self, y: Pos) -> Vec<Pos> {
        let mut out: Vec<Pos> = vec![];
        let mut push_if_same = |coord: &Coord| {
            if coord.y == y {
                out.push(coord.x);
            }
        };
        push_if_same(&self.sensor);
        push_if_same(&self.beacon);
        out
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

    const ROW: Pos = 2000000;

    let positions_on_row = pairs
        .iter()
        .flat_map(|pair| pair.find_no_sensor_on_row(ROW))
        .collect::<HashSet<Pos>>();

    let sensors_or_beacons_on_row = pairs
        .iter()
        .flat_map(|pair| pair.find_sensor_and_beacon_on_row(ROW))
        .collect::<HashSet<Pos>>();

    let positions_on_row = positions_on_row.difference(&sensors_or_beacons_on_row);

    println!("{}", positions_on_row.count());

    Ok(())
}
