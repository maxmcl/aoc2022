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

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Path {
    current: Coord,
    length: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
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

struct Grid {
    data: Vec<Tile>,
    height: usize,
    width: usize,
}

impl Grid {
    fn get_start(&self) -> Coord {
        Coord { x: 0, y: 1 }
    }

    fn display(&self, current: &Coord) {
        println!("Grid [{} x {}]", self.height, self.width);
        for (position, tile) in self.data.iter().enumerate() {
            let x = position / self.width;
            let y = position % self.width;
            if current.x == x && current.y == y {
                print!("E");
            } else {
                print!("{}", tile);
            }
            if y == self.width - 1 {
                println!()
            }
        }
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

    let height = buffer.split('\n').map(|_| ()).collect::<Vec<_>>().len();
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

fn main() {
    let grid = prepare();
    let coord = grid.get_start();
    grid.display(&coord);
}
