use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug)]
enum Direction {
    Left,
    Right,
}

type Pos = usize;
const WIDTH: Pos = 7;
// Define something large enough, hopefully
const HEIGHT: Pos = 10000;

struct Coord {
    x: Pos,
    y: Pos,
}

#[derive(Debug)]
enum ShapeType {
    HorizontalLine,
    Cross,
    L,
    VerticalLine,
    Block,
}

impl ShapeType {
    fn get_height(&self) -> Pos {
        match self {
            ShapeType::HorizontalLine => 1,
            ShapeType::VerticalLine => 4,
            ShapeType::Block => 2,
            _ => 3,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Cell {
    Free,
    Rock,
}

struct VerticalChamber {
    top_pos: Pos,
    data: [Cell; HEIGHT * WIDTH],
}

impl VerticalChamber {
    fn new() -> Self {
        Self {
            top_pos: 0,
            data: [Cell::Free; HEIGHT * WIDTH],
        }
    }

    fn index(&self, row: usize, col: usize) -> Option<&Cell> {
        self.data.get(row * WIDTH + col)
    }

    fn index_mut(&mut self, row: usize, col: usize) -> Option<&mut Cell> {
        self.data.get_mut(row * WIDTH + col)
    }

    fn step(&mut self, shape_type: &ShapeType, coord: &mut Coord, direction: &Direction) -> bool {
        // Try to move left or right
        // Try to move down
        // Report if settled or not
        todo!()
    }

    fn get_spawn_coord(&self, shape_type: &ShapeType) -> Coord {
        // Left edge 2 units from the left wall
        // Bottom 3 units above the top
        // Define the coord at the top left corner of the shpape
        Coord {
            x: self.top_pos + 3 + shape_type.get_height(),
            y: 2,
        }
    }
}

fn prepare() -> Vec<Direction> {
    let mut reader = BufReader::new(
        File::open(env::args().nth(1).expect("usage: <bin> <filename>"))
            .expect("Failed to open file"),
    );
    let mut buffer = String::new();
    reader.read_line(&mut buffer).expect("Failed to read line");

    buffer
        .chars()
        .filter_map(|value| match value {
            '<' => Some(Direction::Left),
            '>' => Some(Direction::Right),
            '\n' => None,
            _ => panic!("Invalid character: {}", value),
        })
        .collect()
}

fn main() {
    let jet_patterns = prepare();
    dbg!(&jet_patterns);
    let mut jet_patterns_iter = jet_patterns.iter().cycle();

    const SHAPE_TYPES: [ShapeType; 5] = [
        ShapeType::HorizontalLine,
        ShapeType::Cross,
        ShapeType::L,
        ShapeType::VerticalLine,
        ShapeType::Block,
    ];
    let mut shape_types_iter = SHAPE_TYPES.iter().cycle();

    let mut chamber = VerticalChamber::new();
    let mut stopped_rocks = 0;
    const MAX_STOPPED_ROCKS: u16 = 2022;

    loop {
        let shape_type = shape_types_iter.next().unwrap();
        let mut coord = chamber.get_spawn_coord(shape_type);
        loop {
            let direction = jet_patterns_iter.next().unwrap();
            if chamber.step(shape_type, &mut coord, direction) {
                break;
            }
        }
        stopped_rocks += 1;
        if stopped_rocks == MAX_STOPPED_ROCKS {
            break;
        }
    }
    println!("{}", chamber.top_pos);
}
