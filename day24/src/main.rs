use std::collections::{BinaryHeap, HashSet, VecDeque};
use std::env;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::io::Read;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Coord {
    x: usize,
    y: usize,
}

impl Coord {
    fn move_along(&self, direction: &Direction) -> Self {
        let mut next = self.clone();

        use Direction::*;
        match direction {
            Up => next.x = next.x.saturating_sub(1),
            Down => next.x += 1,
            Left => next.y = next.y.saturating_sub(1),
            Right => next.y += 1,
        }

        next
    }

    fn distance(&self, other: &Coord) -> usize {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Path {
    coord: Coord,
    n_moves: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use Direction::*;
        let symbol = match self {
            Up => '^',
            Down => 'v',
            Left => '<',
            Right => '>',
        };
        write!(f, "{}", symbol)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Tile {
    Open,
    Wall,
    Blizzard(Vec<Direction>),
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use Tile::*;
        match self {
            Open => write!(f, ".")?,
            Wall => write!(f, "#")?,
            Blizzard(directions) => {
                let len = directions.len();
                if len > 1 {
                    write!(f, "{}", len)?;
                } else {
                    write!(f, "{}", directions[0])?;
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Grid {
    data: Vec<Tile>,
    height: usize,
    width: usize,
}

impl Grid {
    fn get_start(&self) -> Coord {
        Coord { x: 0, y: 1 }
    }

    fn get_end(&self) -> Coord {
        Coord {
            x: self.height - 1,
            y: self.width - 2,
        }
    }

    fn get(&self, coord: &Coord) -> Option<&Tile> {
        self.data.get(coord.x * self.width + coord.y)
    }

    fn display(&self, coord: &Coord) {
        println!("Grid [{} x {}]", self.height, self.width);
        for (position, tile) in self.data.iter().enumerate() {
            let x = position / self.width;
            let y = position % self.width;
            if coord.x == x && coord.y == y {
                print!("E");
            } else {
                print!("{}", tile);
            }
            if y == self.width - 1 {
                println!()
            }
        }
    }

    /** Each blizzard moves one into the direction it's going. If it hits a wall, it wraps back to
    the other side.
    */
    fn move_blizzards(&mut self) {
        let mut blizzard_moves = vec![];
        for index in 0..self.data.len() {
            let mut is_blizzard = false;
            if let Tile::Blizzard(directions) = &self.data[index] {
                is_blizzard = true;
                let coord = Coord {
                    x: index / self.width,
                    y: index % self.width,
                };

                for direction in directions {
                    let mut next = coord.move_along(direction);
                    if next == coord {
                        continue;
                    }
                    if self.get(&next).unwrap() == &Tile::Wall {
                        // wrap to the other side
                        use Direction::*;
                        match direction {
                            Up => next.x = self.height - 2,
                            Down => next.x = 1,
                            Left => next.y = self.width - 2,
                            Right => next.y = 1,
                        }
                    }
                    blizzard_moves.push((next.x * self.width + next.y, direction.clone()));
                }
            }

            if is_blizzard {
                self.data[index] = Tile::Open;
            }
        }

        for (index, direction) in blizzard_moves {
            match &mut self.data[index] {
                Tile::Blizzard(directions) => {
                    directions.push(direction);
                }
                Tile::Open => {
                    self.data[index] = Tile::Blizzard(vec![direction]);
                }
                _ => panic!("Moved a blizzard into a wall: {}, {:?}", index, direction),
            }
        }
    }

    fn get_next_paths(&self, source: Path) -> Vec<Path> {
        let mut paths = vec![];

        use Direction::*;
        for direction in [Down, Right, Up, Left] {
            let next = source.coord.move_along(&direction);
            if next == source.coord {
                continue;
            }
            match self.get(&next) {
                None => (),
                Some(tile) => {
                    if tile == &Tile::Open {
                        paths.push(Path {
                            coord: next,
                            n_moves: source.n_moves + 1,
                        });
                    }
                }
            }
        }

        if self.get(&source.coord).unwrap() == &Tile::Open {
            // Wait is a valid move
            paths.push(Path {
                coord: source.coord,
                n_moves: source.n_moves + 1,
            });
        }
        paths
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

    let height = buffer.split('\n').filter(|line| !line.is_empty()).count();
    let width = buffer.split('\n').map(|line| line.len()).max().unwrap();

    let mut data = Vec::with_capacity(height * width);

    for value in buffer.chars() {
        match value {
            '.' => data.push(Tile::Open),
            '#' => data.push(Tile::Wall),
            '>' => data.push(Tile::Blizzard(vec![Direction::Right])),
            '<' => data.push(Tile::Blizzard(vec![Direction::Left])),
            '^' => data.push(Tile::Blizzard(vec![Direction::Up])),
            'v' => data.push(Tile::Blizzard(vec![Direction::Down])),
            '\n' => continue,
            _ => panic!("Invalid value: {}", value),
        }
    }

    Grid {
        data,
        width,
        height,
    }
}

fn solve(grid: &mut Grid, start: Coord, end: Coord) -> usize {
    let mut paths = VecDeque::default();
    paths.push_front(Path {
        coord: start.clone(),
        n_moves: 0,
    });

    let mut visited: HashSet<(Coord, usize)> = HashSet::default();
    visited.insert((paths[0].coord.clone(), 0));

    const MAX_BEST: usize = 5000;
    let mut best_expected: BinaryHeap<usize> = BinaryHeap::default();

    grid.display(&paths[0].coord);

    while !paths.is_empty() {
        println!(
            "{}, {}, {}",
            paths.len(),
            visited.len(),
            best_expected.len()
        );
        grid.move_blizzards();

        for _ in 0..paths.len() {
            let path = paths.pop_front().unwrap();
            if path.coord == end {
                // grid.display(&path.coord);
                return path.n_moves;
            }

            for next_path in grid.get_next_paths(path) {
                if visited.contains(&(
                    next_path.coord.clone(),
                    // To prevent infinite loops we cap on the number of movable squares
                    next_path.n_moves % ((grid.width - 2) * (grid.height - 2)),
                )) {
                    continue;
                }

                let score = end.distance(&next_path.coord);
                if best_expected.len() == MAX_BEST {
                    if score < *best_expected.peek().unwrap() {
                        best_expected.pop();
                    } else {
                        continue;
                    }
                }
                best_expected.push(score);

                visited.insert((
                    next_path.coord.clone(),
                    next_path.n_moves % ((grid.width - 2) * (grid.height - 2)),
                ));
                paths.push_back(next_path);
            }
        }
    }

    panic!("Failed to find solution from {:?} to {:?}", start, end);
}

fn main() {
    let mut grid = prepare();

    let start = grid.get_start();
    let end = grid.get_end();

    let sol1 = solve(&mut grid, start.clone(), end.clone());
    println!("Found solution: {}", sol1);
    let sol2 = solve(&mut grid, end.clone(), start.clone()) + 1;
    println!("Found solution: {}", sol2);
    let sol3 = solve(&mut grid, start.clone(), end.clone()) + 1;
    println!("Found solution: {}", sol3);

    println!("Final solution = {}", sol1 + sol2 + sol3);
}
