use std::collections::{HashMap, HashSet};
use std::env;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::io::Read;

#[derive(Debug, Clone)]
enum Direction {
    North,
    East,
    South,
    West,
}

const DIRECTIONS: [Direction; 4] = [
    Direction::North,
    Direction::South,
    Direction::West,
    Direction::East,
];

fn get_next_direction_index(direction_index: usize) -> usize {
    (direction_index + 1) % DIRECTIONS.len()
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
struct Coord {
    x: isize,
    y: isize,
}

impl Coord {
    /** For each direction, return groups of 3 neighbors to check around the current coord
     */
    fn get_neighbors(&self) -> [[Self; 3]; 4] {
        let mut neighbors = [[*self; 3]; 4];

        for (direction_index, direction_neighbors) in neighbors.iter_mut().enumerate() {
            let direction = DIRECTIONS[direction_index].clone();
            use Direction::*;
            // 1st element of the inner list is always the one we want to move to
            match direction {
                North => {
                    for neighbor in direction_neighbors.iter_mut() {
                        neighbor.x -= 1;
                    }
                    direction_neighbors[1].y += 1;
                    direction_neighbors[2].y -= 1;
                }
                South => {
                    for neighbor in direction_neighbors.iter_mut() {
                        neighbor.x += 1;
                    }
                    direction_neighbors[1].y += 1;
                    direction_neighbors[2].y -= 1;
                }
                West => {
                    for neighbor in direction_neighbors.iter_mut() {
                        neighbor.y -= 1;
                    }
                    direction_neighbors[1].x += 1;
                    direction_neighbors[2].x -= 1;
                }
                East => {
                    for neighbor in direction_neighbors.iter_mut() {
                        neighbor.y += 1;
                    }
                    direction_neighbors[1].x += 1;
                    direction_neighbors[2].x -= 1;
                }
            }
        }

        neighbors
    }
}

#[derive(Default)]
struct Grid {
    elves: HashSet<Coord>,
}

type Moves = HashMap<Coord, Vec<Coord>>;

impl Grid {
    fn none(&self, neighbors: &[Coord]) -> bool {
        neighbors
            .iter()
            .all(|neighbor| !self.elves.contains(neighbor))
    }

    fn get_proposed_moves(&self, start_direction_index: usize) -> Moves {
        // for each elf
        // apply the rules: check starting from direction index until we do a full turn
        // collect next coordinate -> [origin coords]
        let mut moves = Moves::default();
        for elf in self.elves.iter() {
            let neighbors = elf.get_neighbors();

            if neighbors
                .iter()
                .all(|direction_neighbors| self.none(direction_neighbors))
            {
                // The elf doesn't move
                continue;
            }

            // The elf might move
            let mut direction_index = start_direction_index;
            for _ in 0..4 {
                let direction_neighbors = &neighbors[direction_index];
                if self.none(direction_neighbors) {
                    // All adjacent positions are free, the move is valid
                    moves.entry(direction_neighbors[0]).or_default().push(*elf);
                    break;
                }

                direction_index = get_next_direction_index(direction_index);
            }
        }

        moves
    }

    fn perform_moves(&mut self, moves: Moves) {
        for (next, sources) in moves {
            if sources.len() > 1 {
                continue;
            }
            self.elves.remove(sources.first().unwrap());
            self.elves.insert(next);
        }
    }

    fn get_open_positions(&self) -> usize {
        let min_x = self.elves.iter().map(|elve| elve.x).min().unwrap();
        let min_y = self.elves.iter().map(|elve| elve.y).min().unwrap();
        let max_x = self.elves.iter().map(|elve| elve.x).max().unwrap();
        let max_y = self.elves.iter().map(|elve| elve.y).max().unwrap();
        let mut count = 0;
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                if !self.elves.contains(&Coord { x, y }) {
                    count += 1;
                }
            }
        }
        count
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let min_x = self.elves.iter().map(|elve| elve.x).min().unwrap();
        let min_y = self.elves.iter().map(|elve| elve.y).min().unwrap();
        let max_x = self.elves.iter().map(|elve| elve.x).max().unwrap();
        let max_y = self.elves.iter().map(|elve| elve.y).max().unwrap();

        writeln!(f, "Grid [{} x {}]", max_x - min_x, max_y - min_y)?;
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                let symbol = match self.elves.contains(&Coord { x, y }) {
                    true => '#',
                    false => '.',
                };
                write!(f, "{}", symbol)?;
            }
            writeln!(f)?;
        }
        write!(f, "")
    }
}

fn prepare() -> Grid {
    let mut reader = BufReader::new(
        File::open(env::args().nth(1).expect("usage: <bin> <filename>"))
            .expect("Failed to open file"),
    );

    let mut buffer = String::new();
    reader
        .read_to_string(&mut buffer)
        .expect("Failed to read file");

    let mut grid = Grid::default();
    let mut x = 0;
    let mut y = 0;
    for value in buffer.chars() {
        match value {
            '.' => (),
            '#' => _ = grid.elves.insert(Coord { x, y }),
            '\n' => {
                y = 0;
                x += 1;
                continue;
            }
            _ => panic!("Invalid char: {}", value),
        }
        y += 1;
    }

    grid
}

fn main() {
    let mut grid = prepare();
    println!("{}", grid);

    let mut direction_index = 0;

    let mut round = 1;
    loop {
        println!("{}", round);
        let moves = grid.get_proposed_moves(direction_index);
        if moves.is_empty() {
            // Done
            break;
        }
        grid.perform_moves(moves);
        direction_index = get_next_direction_index(direction_index);
        round += 1;
    }

    println!("{}", round);
}
