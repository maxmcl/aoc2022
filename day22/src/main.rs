use std::collections::HashMap;
use std::env;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::io::Read;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tile {
    Open,
    Wall,
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let symbol = match self {
            Tile::Open => '.',
            Tile::Wall => '#',
        };
        write!(f, "{}", symbol)
    }
}

#[derive(Debug)]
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

#[derive(Debug)]
enum Action {
    TurnLeft,
    TurnRight,
    Move(usize),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Coord {
    x: usize,
    y: usize,
}

#[derive(Debug)]
struct Grid {
    data: HashMap<Coord, Tile>,
    width: usize,
    height: usize,
}

impl From<&str> for Grid {
    fn from(map: &str) -> Self {
        let lines = map.split('\n').collect::<Vec<_>>();
        let height = lines.len();
        let width = lines.iter().map(|line| line.len()).max().unwrap();

        let mut grid = Self {
            data: Default::default(),
            width,
            height,
        };

        // Place the origin (0, 0) in the top left corner.
        for (x, line) in lines.iter().enumerate() {
            for (y, tile) in line.chars().enumerate() {
                let coord = Coord { x, y };
                match tile {
                    '#' => grid.data.insert(coord, Tile::Wall),
                    '.' => grid.data.insert(coord, Tile::Open),
                    ' ' => continue,
                    '\n' => break,
                    _ => panic!("Invalid character {}", tile),
                };
            }
        }

        grid
    }
}

impl Grid {
    fn get_start(&self) -> Coord {
        // Leftmost open tile on top row
        Coord {
            x: 0,
            y: self
                .data
                .iter()
                .filter_map(|(coord, tile)| {
                    if coord.x == 0 && tile == &Tile::Open {
                        return Some(coord.y);
                    }
                    None
                })
                .min()
                .unwrap(),
        }
    }

    fn find_edge_up(&self, mut coord: Coord) -> usize {
        while self.data.get(&coord).is_some() && coord.x != 0 {
            coord.x -= 1;
        }
        coord.x
    }

    fn find_edge_down(&self, mut coord: Coord) -> usize {
        while self.data.get(&coord).is_some() && coord.x != self.height - 1 {
            coord.x += 1;
        }
        coord.x
    }

    fn find_edge_left(&self, mut coord: Coord) -> usize {
        while self.data.get(&coord).is_some() && coord.y != 0 {
            coord.y -= 1;
        }
        coord.y
    }

    fn find_edge_right(&self, mut coord: Coord) -> usize {
        while self.data.get(&coord).is_some() && coord.y != self.width - 1 {
            coord.y += 1;
        }
        coord.y
    }

    fn maybe_move(&self, coord: &Coord, direction: &Direction) -> Option<Coord> {
        use Direction::*;
        match direction {
            Up => {
                let mut next_coord = coord.clone();
                next_coord.x -= 1;
                if let Some(tile) = self.data.get(&next_coord) {
                    match tile {
                        Tile::Open => return Some(next_coord),
                        Tile::Wall => return None,
                    };
                }

                for offset in (coord.x + 1..self.find_edge_down(coord.clone()) + 1).rev() {
                    let mut next_coord = coord.clone();
                    next_coord.x = offset;
                    if let Some(tile) = self.data.get(&next_coord) {
                        match tile {
                            Tile::Open => return Some(next_coord),
                            Tile::Wall => return None,
                        };
                    }
                }
            }
            Down => {
                let mut next_coord = coord.clone();
                next_coord.x += 1;
                if let Some(tile) = self.data.get(&next_coord) {
                    match tile {
                        Tile::Open => return Some(next_coord),
                        Tile::Wall => return None,
                    };
                }

                for offset in self.find_edge_up(coord.clone())..coord.x {
                    let mut next_coord = coord.clone();
                    next_coord.x = offset;
                    if let Some(tile) = self.data.get(&next_coord) {
                        match tile {
                            Tile::Open => return Some(next_coord),
                            Tile::Wall => return None,
                        };
                    }
                }
            }
            Left => {
                let mut next_coord = coord.clone();
                next_coord.y -= 1;
                if let Some(tile) = self.data.get(&next_coord) {
                    match tile {
                        Tile::Open => return Some(next_coord),
                        Tile::Wall => return None,
                    };
                }

                for offset in (coord.y + 1..self.find_edge_right(coord.clone()) + 1).rev() {
                    let mut next_coord = coord.clone();
                    next_coord.y = offset;
                    if let Some(tile) = self.data.get(&next_coord) {
                        match tile {
                            Tile::Open => return Some(next_coord),
                            Tile::Wall => return None,
                        };
                    }
                }
            }
            Right => {
                let mut next_coord = coord.clone();
                next_coord.y += 1;
                if let Some(tile) = self.data.get(&next_coord) {
                    match tile {
                        Tile::Open => return Some(next_coord),
                        Tile::Wall => return None,
                    };
                }

                let temp = self.find_edge_left(coord.clone());
                for offset in temp..coord.y {
                    let mut next_coord = coord.clone();
                    next_coord.y = offset;
                    if let Some(tile) = self.data.get(&next_coord) {
                        match tile {
                            Tile::Open => return Some(next_coord),
                            Tile::Wall => return None,
                        };
                    }
                }
            }
        };
        None
    }

    fn display(&self, coord: &Coord, direction: &Direction) {
        println!("Grid [{} x {}]", self.height, self.width);
        for x in 0..self.height {
            for y in 0..self.width {
                if x == coord.x && y == coord.y {
                    print!("{}", direction);
                } else {
                    match self.data.get(&Coord { x, y }) {
                        None => print!(" "),
                        Some(tile) => print!("{}", tile),
                    };
                }
            }
            println!();
        }
    }
}

fn prepare() -> (Grid, Vec<Action>) {
    let mut reader = BufReader::new(
        File::open(env::args().nth(1).expect("usage: <bin> <filename>"))
            .expect("Failed to open file"),
    );

    let mut buffer = String::new();
    reader
        .read_to_string(&mut buffer)
        .expect("Failed to read file");

    let mut splits = buffer.split("\n\n");
    let grid = Grid::from(splits.next().unwrap());

    let mut actions = vec![];

    let mut action_buffer = String::new();
    let push_move = |action_buffer: &mut String, actions: &mut Vec<Action>| {
        if !action_buffer.is_empty() {
            actions.push(Action::Move(
                action_buffer
                    .parse()
                    .expect("Failed to parse buffer to Action::Move"),
            ));
            action_buffer.clear();
        }
    };
    for value in splits.next().unwrap().chars() {
        match value {
            '0'..='9' => action_buffer.push(value),
            'L' => {
                push_move(&mut action_buffer, &mut actions);
                actions.push(Action::TurnLeft);
            }
            'R' => {
                push_move(&mut action_buffer, &mut actions);
                actions.push(Action::TurnRight);
            }
            '\n' => break,
            _ => panic!("Invalid char for Action: {}", value),
        }
    }
    push_move(&mut action_buffer, &mut actions);

    (grid, actions)
}

fn main() {
    let (grid, actions) = prepare();
    const DIRECTIONS: [Direction; 4] = [
        Direction::Right,
        Direction::Down,
        Direction::Left,
        Direction::Up,
    ];
    let mut direction_index = 0;
    let mut coord = grid.get_start();

    for action in actions.into_iter() {
        use Action::*;
        match action {
            TurnLeft => direction_index = (direction_index - 1) % 4,
            TurnRight => direction_index = (direction_index + 1) % 4,
            Move(amount) => {
                for _ in 0..amount {
                    match grid.maybe_move(&coord, &DIRECTIONS[direction_index]) {
                        Some(next_coord) => coord = next_coord,
                        None => break,
                    }
                }
            }
        }
    }
    grid.display(&coord, &DIRECTIONS[direction_index]);

    println!(
        "{:?}, {}, {}",
        coord,
        direction_index,
        1000 * (coord.x + 1) + 4 * (coord.y + 1) + direction_index
    );
}
