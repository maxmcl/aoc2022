use std::env;
use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::IndexMut;
use std::str::FromStr;

type BoxedError = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, BoxedError>;
type Pos = usize;

#[derive(Debug, Clone, PartialEq)]
struct Coord {
    x: Pos,
    y: Pos,
}

impl FromStr for Coord {
    type Err = BoxedError;

    fn from_str(line: &str) -> Result<Self> {
        // Format is <y coord>,<x coord>
        let (y, x) = line.split_once(',').unwrap();
        Ok(Self {
            x: x.parse()?,
            y: y.parse()?,
        })
    }
}

#[derive(Debug, Default)]
struct RockStructure {
    paths: Vec<Coord>,
}

impl RockStructure {
    fn get_min_x(&self) -> Pos {
        self.get_min(|coord: &Coord| coord.x)
    }

    fn get_min_y(&self) -> Pos {
        self.get_min(|coord: &Coord| coord.y)
    }

    fn get_max_x(&self) -> Pos {
        self.get_max(|coord: &Coord| coord.x)
    }

    fn get_max_y(&self) -> Pos {
        self.get_max(|coord: &Coord| coord.y)
    }

    fn get_min<Getter: Fn(&Coord) -> Pos>(&self, getter: Getter) -> Pos {
        self.paths.iter().map(getter).min().unwrap()
    }

    fn get_max<Getter: Fn(&Coord) -> Pos>(&self, getter: Getter) -> Pos {
        self.paths.iter().map(getter).max().unwrap()
    }
}

impl FromStr for RockStructure {
    type Err = BoxedError;

    fn from_str(mut line: &str) -> Result<Self> {
        // Format is <Coord> -> (repeat)

        let mut paths: Vec<Coord> = vec![];
        while let Some((coord, rest)) = line.split_once(' ') {
            paths.push(Coord::from_str(coord)?);

            match rest.strip_prefix("-> ") {
                None => break,
                Some(stripped) => {
                    line = stripped;
                }
            }
        }

        paths.push(Coord::from_str(line)?);

        Ok(Self { paths })
    }
}

#[derive(Clone)]
enum Tile {
    Free,
    Rock,
    Sand,
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let symbol = match self {
            Tile::Free => '.',
            Tile::Rock => '#',
            Tile::Sand => 'o',
        };
        write!(f, "{}", symbol)
    }
}

const SAND_SOURCE: Coord = Coord { x: 0, y: 500 };

struct Grid {
    n_rows: usize,
    n_cols: usize,
    min_x: Pos,
    min_y: Pos,
    data: Vec<Tile>,
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Grid [{} x {}]", self.n_rows, self.n_cols)?;
        for x in 0..self.n_rows {
            for y in 0..self.n_cols {
                write!(f, "{}", self.get(self.min_x + x, self.min_y + y).unwrap())?
            }
            writeln!(f)?
        }
        Ok(())
    }
}

impl Grid {
    fn new(rock_structures: Vec<RockStructure>, widen_y_by: usize) -> Self {
        // Get the box in which stuff happens
        // Probably a fancy way to do this
        // The dumb solution to support an "infite" floor is to widen our buffer a large enough amount on both sides
        let min_x = std::cmp::min(
            rock_structures
                .iter()
                .map(|structure| structure.get_min_x())
                .min()
                .unwrap(),
            SAND_SOURCE.x,
        );
        let min_y = std::cmp::min(
            rock_structures
                .iter()
                .map(|structure| structure.get_min_y())
                .min()
                .unwrap(),
            SAND_SOURCE.y,
        ) - widen_y_by;

        let max_x = std::cmp::max(
            rock_structures
                .iter()
                .map(|structure| structure.get_max_x())
                .max()
                .unwrap(),
            SAND_SOURCE.x,
        ) + 1
            + 2;
        let max_y = std::cmp::max(
            rock_structures
                .iter()
                .map(|structure| structure.get_max_y())
                .max()
                .unwrap(),
            SAND_SOURCE.y,
        ) + 1
            + widen_y_by;

        let n_rows = max_x - min_x;
        let n_cols = max_y - min_y;
        let mut grid = Self {
            n_rows,
            n_cols,
            min_x,
            min_y,
            data: vec![Tile::Free; n_rows * n_cols],
        };

        *grid.index_mut(SAND_SOURCE.x, SAND_SOURCE.y) = Tile::Sand;

        // This represents the "infinite" bottom
        for n_col in grid.min_y..grid.min_y + grid.n_cols {
            *grid.index_mut(grid.n_rows - 1, n_col) = Tile::Rock;
        }

        for rock_structure in rock_structures {
            let mut paths = rock_structure.paths.into_iter();
            let mut previous = paths.next().unwrap();
            // Insert first value in grid in case we have a single coord
            *grid.index_mut(previous.x, previous.y) = Tile::Rock;

            // Insert values between previous and current
            for current in paths {
                if current.x == previous.x {
                    // Vertical line
                    for y in
                        std::cmp::min(current.y, previous.y)..=std::cmp::max(current.y, previous.y)
                    {
                        *grid.index_mut(previous.x, y) = Tile::Rock;
                    }
                } else if current.y == previous.y {
                    // Horizontal line
                    for x in
                        std::cmp::min(current.x, previous.x)..=std::cmp::max(current.x, previous.x)
                    {
                        *grid.index_mut(x, previous.y) = Tile::Rock;
                    }
                } else {
                    panic!(
                        "Either x or y should be equal, got: {:?} and {:?}",
                        current, previous
                    );
                }
                previous = current;
            }
        }

        grid
    }

    fn get(&self, x: Pos, y: Pos) -> Option<&Tile> {
        if x < self.min_x || y < self.min_y {
            return None;
        }
        self.data
            .get((x - self.min_x) * self.n_cols + (y - self.min_y))
    }

    fn index_mut(&mut self, x: Pos, y: Pos) -> &mut Tile {
        self.data
            .index_mut((x - self.min_x) * self.n_cols + (y - self.min_y))
    }

    fn sand_fall(&mut self, mut coord: Coord) -> Option<&mut Tile> {
        loop {
            match self.get(coord.x + 1, coord.y) {
                Some(Tile::Free) => {
                    // We restart the process from this free tile
                    coord.x += 1
                }
                Some(_) => {
                    // There is a used tile below coord
                    // Check if there is space to its left, and if not, to its right
                    let coords = [
                        Coord {
                            x: coord.x + 1,
                            y: coord.y - 1,
                        },
                        Coord {
                            x: coord.x + 1,
                            y: coord.y + 1,
                        },
                    ];
                    let mut matched = false;
                    for neighbor_coord in coords {
                        match self.get(neighbor_coord.x, neighbor_coord.y) {
                            Some(Tile::Free) => {
                                // We restart the process from this free tile
                                coord = neighbor_coord;
                                matched = true;
                                break;
                            }
                            Some(_) => (),
                            None => {
                                panic!("Went out of bounds at neighbor_coord: {:?}", neighbor_coord)
                            }
                        }
                    }

                    if matched {
                        continue;
                    }
                    // There are no free tiles below coord, we add sand there.
                    break;
                }
                None => panic!("Went out of bounds at coord: {:?} x + 1", coord),
            }
        }

        if coord == SAND_SOURCE {
            return None;
        }

        Some(self.index_mut(coord.x, coord.y))
    }
}

fn main() -> Result<()> {
    let reader = BufReader::new(File::open(
        env::args().nth(1).expect("usage: <bin> <filename>"),
    )?);

    let mut rock_structures: Vec<RockStructure> = vec![];

    for line in reader.lines() {
        rock_structures.push(RockStructure::from_str(&line?)?);
    }

    let mut grid = Grid::new(rock_structures, 200);
    println!("{}", grid);

    let mut units_of_sand = 0;

    while let Some(tile) = grid.sand_fall(SAND_SOURCE) {
        *tile = Tile::Sand;
        units_of_sand += 1;
    }

    println!("{}", units_of_sand + 1);

    Ok(())
}
