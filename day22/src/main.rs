use std::collections::HashMap;
use std::env;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::io::Read;

#[derive(Debug, Clone)]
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

#[derive(Debug)]
enum Action {
    TurnLeft,
    TurnRight,
    Move(usize),
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TurnLeft => write!(f, "L"),
            Self::TurnRight => write!(f, "R"),
            Self::Move(amount) => write!(f, "{}", amount),
        }
    }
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

        // Place the origin (0, 0) in the bottom left corner.
        for (x, line) in lines.iter().rev().enumerate() {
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

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Grid [{} x {}]", self.height, self.width)?;
        for x in (0..self.height).rev() {
            for y in 0..self.width {
                match self.data.get(&Coord { x, y }) {
                    None => write!(f, " ")?,
                    Some(tile) => write!(f, "{}", tile)?,
                };
            }
            writeln!(f)?
        }
        Ok(())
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
    println!("{}\n{:?}", grid, actions);
    // TODO: start position
    // let mut direction = Direction::Right;
    // let mut position = Coord { x: 0, y: 0 };
}
