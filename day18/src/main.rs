use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

type Pos = isize;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Cube {
    x: Pos,
    y: Pos,
    z: Pos,
}

enum Direction {
    X,
    Y,
    Z,
    MinusX,
    MinusY,
    MinusZ,
}
const DIRECTIONS: [Direction; 6] = [
    Direction::X,
    Direction::Y,
    Direction::Z,
    Direction::MinusX,
    Direction::MinusY,
    Direction::MinusZ,
];

impl Direction {
    fn get_neighbor(&self, source: &Cube) -> Cube {
        let mut neighbor = source.clone();
        match self {
            Direction::X => neighbor.x += 1,
            Direction::Y => neighbor.y += 1,
            Direction::Z => neighbor.z += 1,
            Direction::MinusX => neighbor.x = neighbor.x.saturating_sub(1),
            Direction::MinusY => neighbor.y = neighbor.y.saturating_sub(1),
            Direction::MinusZ => neighbor.z = neighbor.z.saturating_sub(1),
        };

        neighbor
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

fn prepare() -> HashSet<Cube> {
    let reader = BufReader::new(
        File::open(env::args().nth(1).expect("usage: <bin> <filename>"))
            .expect("Failed to open file"),
    );
    reader
        .lines()
        .map(|line| Cube::from(line.expect("Invalid line").as_str()))
        .collect()
}

type Graph = HashMap<Cube, usize>;

/** Return all air cubes that bound the lava, this allows us to compute the outter area of the lava only
 */
fn get_graph(lava_cubes: HashSet<Cube>) -> Graph {
    let mut bounds = [(0, 0); 3];
    for (index, bound) in bounds.iter_mut().enumerate() {
        let values = lava_cubes.iter().map(|cube| match index {
            0 => cube.x,
            1 => cube.y,
            2 => cube.z,
            _ => unreachable!("Invalid index"),
        });
        bound.0 = values.clone().min().unwrap() - 1;
        bound.1 = values.max().unwrap() + 1;
    }

    let starting_cube = Cube {
        x: bounds[0].0,
        y: bounds[1].0,
        z: bounds[2].0,
    };

    let mut to_visit = VecDeque::from_iter(vec![starting_cube.clone()]);

    let is_out_of_bounds = |cube: &Cube| {
        cube.x > bounds[0].1
            || cube.y > bounds[1].1
            || cube.z > bounds[2].1
            || cube.x < bounds[0].0
            || cube.y < bounds[1].0
            || cube.z < bounds[2].0
    };

    let mut visited: HashSet<Cube> = HashSet::default();

    visited.insert(starting_cube.clone());

    let mut graph = Graph::default();
    if lava_cubes.contains(&starting_cube) {
        *graph.entry(starting_cube).or_default() += 1;
    }

    while let Some(cube) = to_visit.pop_front() {
        // Explore all the neighbors of the cube
        for direction in DIRECTIONS {
            let neighbor = direction.get_neighbor(&cube);
            if lava_cubes.contains(&neighbor) {
                // Cube is connected to lava, this connected face is part of the outter area
                *graph.entry(cube.clone()).or_default() += 1;
            } else if visited.insert(neighbor.clone()) && !is_out_of_bounds(&neighbor) {
                to_visit.push_back(neighbor);
            }
        }
    }

    graph
}

fn main() {
    let lava_cubes = prepare();
    let air_graph = get_graph(lava_cubes);

    println!("{}", air_graph.values().sum::<usize>());
}
