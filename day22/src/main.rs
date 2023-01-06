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

#[derive(Debug, Clone)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn to_index(&self) -> usize {
        use Direction::*;
        match self {
            Right => 0,
            Down => 1,
            Left => 2,
            Up => 3,
        }
    }
    fn do_move(&self, coord: &Coord) -> Option<Coord> {
        let mut next = coord.clone();
        match self {
            Self::Up => {
                if next.x == 0 {
                    return None;
                }
                next.x -= 1;
            }
            Self::Down => next.x += 1,
            Self::Left => {
                if next.y == 0 {
                    return None;
                }
                next.y -= 1;
            }
            Self::Right => next.y += 1,
        }

        Some(next)
    }

    fn turn_left(&mut self) {
        use Direction::*;
        match *self {
            Up => *self = Left,
            Down => *self = Right,
            Left => *self = Down,
            Right => *self = Up,
        }
    }

    fn turn_right(&mut self) {
        use Direction::*;
        match *self {
            Up => *self = Right,
            Down => *self = Left,
            Left => *self = Up,
            Right => *self = Down,
        }
    }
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

impl std::ops::Add<Coord> for Coord {
    type Output = Self;

    fn add(mut self, other: Self) -> Self {
        self.x += other.x;
        self.y += other.y;
        self
    }
}

#[derive(Debug)]
struct Face {
    start: Coord,
    end: Coord,
}

impl Face {
    fn new(coord: Coord, side: usize) -> Self {
        Self {
            start: coord.clone(),
            end: Coord {
                x: coord.x + side - 1,
                y: coord.y + side - 1,
            },
        }
    }

    fn contains(&self, coord: &Coord) -> bool {
        coord.x >= self.start.x
            && coord.x <= self.end.x
            && coord.y >= self.start.y
            && coord.y <= self.end.y
    }

    fn compute_offset(&self, coord: &Coord) -> Coord {
        Coord {
            x: coord.x - self.start.x,
            y: coord.y - self.start.y,
        }
    }
}

#[derive(Debug)]
struct Cube {
    data: HashMap<Coord, Tile>,
    faces: Vec<Face>,
    height: usize,
    width: usize,
    side: usize,
}

impl From<&str> for Cube {
    fn from(map: &str) -> Self {
        let lines = map.split('\n').collect::<Vec<_>>();
        let height = lines.len();
        let width = lines.iter().map(|line| line.len()).max().unwrap();
        // Technically need to consider the columns too but this works for both inputs
        let side = lines
            .iter()
            .map(|line| {
                line.chars()
                    .filter(|value| value == &'#' || value == &'.')
                    .count()
            })
            .min()
            .unwrap();

        let mut cube = Self {
            data: Default::default(),
            faces: Default::default(),
            height,
            width,
            side,
        };

        // Place the origin (0, 0) in the top left corner.
        for (x, line) in lines.iter().enumerate() {
            for (y, tile) in line.chars().enumerate() {
                let coord = Coord { x, y };
                // Check if coord lands in a box to determine to which face it belongs
                match tile {
                    '#' => cube.add_tile(coord, Tile::Wall),
                    '.' => cube.add_tile(coord, Tile::Open),
                    ' ' => continue,
                    '\n' => break,
                    _ => panic!("Invalid character {}", tile),
                };
            }
        }

        cube
    }
}

impl Cube {
    fn add_tile(&mut self, coord: Coord, tile: Tile) {
        self.data.insert(coord.clone(), tile);

        if !self.faces.iter().any(|face| face.contains(&coord)) {
            self.faces.push(Face::new(coord, self.side));
        }
    }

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

    fn get_face(&self, coord: &Coord) -> (usize, &Face) {
        self.faces
            .iter()
            .enumerate()
            .find_map(|(index, face)| {
                if face.contains(coord) {
                    return Some((index, face));
                }
                None
            })
            .unwrap()
    }

    fn maybe_move(&self, coord: &Coord, direction: &mut Direction) -> Option<Coord> {
        if let Some(next_coord) = direction.do_move(coord) {
            if let Some(tile) = self.data.get(&next_coord) {
                match tile {
                    Tile::Open => return Some(next_coord),
                    Tile::Wall => return None,
                };
            }
        }

        // We have to wrap around
        let (mut face_index, face) = self.get_face(coord);
        let next_direction;
        (face_index, next_direction) = match (face_index, &direction) {
            /*
            (0, Direction::Down) => (3, Direction::Down),
            (3, Direction::Right) => (5, Direction::Down),
            (5, Direction::Left) => (4, Direction::Left),
            (4, Direction::Down) => (1, Direction::Up),
            (1, Direction::Right) => (2, Direction::Right),
            (2, Direction::Up) => (0, Direction::Right),
            */
            // Test input ^, don't work for actual input.
            // Input v
            (0, Direction::Up) => (5, Direction::Right),
            (5, Direction::Left) => (0, Direction::Down),

            (0, Direction::Left) => (3, Direction::Right),
            (3, Direction::Left) => (0, Direction::Right),

            (1, Direction::Up) => (5, Direction::Up),
            (5, Direction::Down) => (1, Direction::Down),

            (1, Direction::Right) => (4, Direction::Left),
            (4, Direction::Right) => (1, Direction::Left),

            (1, Direction::Down) => (2, Direction::Left),
            (2, Direction::Right) => (1, Direction::Up),

            (2, Direction::Left) => (3, Direction::Down),
            (3, Direction::Up) => (2, Direction::Right),

            (4, Direction::Down) => (5, Direction::Left),
            (5, Direction::Right) => (4, Direction::Up),
            _ => unimplemented!("Face = {}, direction = {}", face_index, direction),
        };

        let mut offset = face.compute_offset(coord);

        /*
          0011
          0011
          22
          22
        3344
        3344
        55
        55
         */
        match (&next_direction, &direction) {
            (Direction::Down, Direction::Down) => {
                offset.x = 0;
            }
            (Direction::Down, Direction::Right) => {
                offset.y = self.side - 1 - offset.x;
                offset.x = 0;
            }
            (Direction::Left, Direction::Left) => {
                offset.y = self.side - 1;
            }
            (Direction::Up, Direction::Down) => offset.y = self.side - 1 - offset.y,
            (Direction::Right, Direction::Right) => {
                offset.y = 0;
            }
            (Direction::Right, Direction::Up) => {
                std::mem::swap(&mut offset.y, &mut offset.x);
            }
            // Test input ^, input v
            (Direction::Down, Direction::Left) => {
                std::mem::swap(&mut offset.y, &mut offset.x);
            }
            (Direction::Right, Direction::Left) => {
                offset.x = self.side - 1 - offset.x;
            }
            (Direction::Up, Direction::Right) => {
                std::mem::swap(&mut offset.y, &mut offset.x);
            }
            (Direction::Left, Direction::Down) => {
                std::mem::swap(&mut offset.y, &mut offset.x);
            }
            (Direction::Up, Direction::Up) => {
                offset.x = self.side - 1;
            }
            (Direction::Left, Direction::Right) => {
                offset.x = self.side - 1 - offset.x;
            }
            _ => unimplemented!(
                "direction = {}, prev_direction = {}",
                next_direction,
                direction
            ),
        }

        let next_coord = self.faces[face_index].start.clone() + offset;
        if let Some(tile) = self.data.get(&next_coord) {
            match tile {
                Tile::Open => {
                    *direction = next_direction;
                    return Some(next_coord);
                }
                Tile::Wall => return None,
            };
        }
        None
    }

    fn display(&self, coord: &Coord, direction: &Direction) {
        println!("Cube [{} x {}]", self.height, self.width);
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

fn prepare() -> (Cube, Vec<Action>) {
    let mut reader = BufReader::new(
        File::open(env::args().nth(1).expect("usage: <bin> <filename>"))
            .expect("Failed to open file"),
    );

    let mut buffer = String::new();
    reader
        .read_to_string(&mut buffer)
        .expect("Failed to read file");

    let mut splits = buffer.split("\n\n");
    let cube = Cube::from(splits.next().unwrap());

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

    (cube, actions)
}

fn main() {
    let (cube, actions) = prepare();
    let mut direction = Direction::Right;
    let mut coord = cube.get_start();

    for action in actions.into_iter() {
        use Action::*;
        match action {
            TurnLeft => direction.turn_left(),
            TurnRight => direction.turn_right(),
            Move(amount) => {
                for _ in 0..amount {
                    match cube.maybe_move(&coord, &mut direction) {
                        Some(next_coord) => coord = next_coord,
                        None => break,
                    }
                }
            }
        }
    }

    println!(
        "{:?}, {}, {}",
        coord,
        direction.to_index(),
        1000 * (coord.x + 1) + 4 * (coord.y + 1) + direction.to_index()
    );
}
