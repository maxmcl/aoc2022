use std::collections::{HashMap, HashSet};
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::Index;

type Pos = usize;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Cube {
    x: Pos,
    y: Pos,
    z: Pos,
}

const N_CUBE_SIDES: usize = 6;

enum Direction {
    X,
    Y,
    Z,
    MinusX,
    MinusY,
    MinusZ,
}

impl Cube {
    /** A cube to another if one side is at distance 1 and all others are the same.
     This leaves N_CUBE_SIDES possibilities, i.e.
     x - 1, y, z
     x + 1, y, z
     x, y - 1, z
     x, y + 1, z
     x, y, z - 1
     x, y, z + 1
    */
    fn is_connected(&self, other: &Cube) -> bool {
        const DIRECTIONS: [Direction; 6] = [
            Direction::X,
            Direction::Y,
            Direction::Z,
            Direction::MinusX,
            Direction::MinusY,
            Direction::MinusZ,
        ];
        for direction in DIRECTIONS {
            let mut match_cube = self.clone();
            match direction {
                Direction::X => match_cube.x += 1,
                Direction::Y => match_cube.y += 1,
                Direction::Z => match_cube.z += 1,
                Direction::MinusX => match_cube.x = match_cube.x.saturating_sub(1),
                Direction::MinusY => match_cube.y = match_cube.y.saturating_sub(1),
                Direction::MinusZ => match_cube.z = match_cube.z.saturating_sub(1),
            };

            if other == &match_cube {
                return true;
            }
        }

        false
    }
}

impl From<&str> for Cube {
    fn from(line: &str) -> Self {
        let mut splits = line.split(',');
        let mut as_pos = move || {
            splits
                .next()
                .unwrap()
                .parse()
                .expect("Failed to parse split to position")
        };

        Self {
            x: as_pos(),
            y: as_pos(),
            z: as_pos(),
        }
    }
}

fn prepare() -> Vec<Cube> {
    let reader = BufReader::new(
        File::open(env::args().nth(1).expect("usage: <bin> <filename>"))
            .expect("Failed to open file"),
    );
    reader
        .lines()
        .map(|line| Cube::from(line.expect("Invalid line").as_str()))
        .collect()
}

fn main() {
    let cubes = prepare();

    let mut graph: HashMap<&Cube, HashSet<&Cube>> = HashMap::default();

    for index1 in 0..cubes.len() - 1 {
        for index2 in index1 + 1..cubes.len() {
            let cube1 = cubes.index(index1);
            let cube2 = cubes.index(index2);
            if cube1.is_connected(cube2) {
                graph.entry(cube1).or_default().insert(cube2);
                graph.entry(cube2).or_default().insert(cube1);
            } else {
                graph.entry(cube1).or_default();
                graph.entry(cube2).or_default();
            }
        }
    }
    println!(
        "{}",
        graph
            .values()
            .map(|cube_set| N_CUBE_SIDES.checked_sub(cube_set.len()).unwrap())
            .sum::<usize>()
    )
}
