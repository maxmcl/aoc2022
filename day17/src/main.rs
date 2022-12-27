use std::collections::{HashMap, HashSet};
use std::env;
use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::Index;

#[derive(Debug, Clone)]
enum Direction {
    Left,
    Right,
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Direction::Left => write!(f, "Left")?,
            Direction::Right => write!(f, "Right")?,
        }
        Ok(())
    }
}

type Pos = usize;
const WIDTH: Pos = 7;

#[derive(Debug, Clone, Default, Copy, PartialEq, Eq, Hash)]
struct Coord {
    x: Pos,
    y: Pos,
}

impl Coord {
    fn move_to(&self, direction: Direction) -> Self {
        let mut next = *self;
        match direction {
            Direction::Left => {
                next.y = next.y.saturating_sub(1);
            }
            Direction::Right => next.y += 1,
        }

        next
    }

    fn move_down(&self) -> Self {
        let mut next = *self;
        next.x = next.x.saturating_sub(1);

        next
    }

    fn move_to_offsets(&self, x: Pos, y: Pos) -> Self {
        let mut next = *self;
        next.x += x;
        next.y += y;

        next
    }
}

#[derive(Debug)]
enum ShapeType {
    HorizontalLine,
    Cross,
    L,
    VerticalLine,
    Block,
}
// All shapes have their origin on the bottom left corner
const HORIZONTAL_LINE_OFFSETS: [(Pos, Pos); 4] = [(0, 0), (0, 1), (0, 2), (0, 3)];
const HORIZONTAL_LINE_WIDTH: Pos = 4;
const CROSS_OFFSETS: [(Pos, Pos); 5] = [(0, 1), (1, 0), (1, 1), (1, 2), (2, 1)];
const CROSS_WIDTH: Pos = 3;
const L_OFFSETS: [(Pos, Pos); 5] = [(0, 0), (0, 1), (0, 2), (1, 2), (2, 2)];
const L_WIDTH: Pos = 3;
const VERTICAL_LINE_OFFSETS: [(Pos, Pos); 4] = [(0, 0), (1, 0), (2, 0), (3, 0)];
const VERTICAL_LINE_WIDTH: Pos = 1;
const BLOCK_OFFSETS: [(Pos, Pos); 4] = [(0, 0), (0, 1), (1, 0), (1, 1)];
const BLOCK_WIDTH: Pos = 2;

struct VerticalChamber {
    cumulative_height: Pos, // unreachable rows are pruned and their cumulative height is stored
    height: Pos,
    data: HashSet<Coord>,
}

type Floor = [Coord; WIDTH];

impl VerticalChamber {
    fn new() -> Self {
        let mut temp = Self {
            cumulative_height: 0,
            height: 0,
            data: HashSet::default(),
        };

        for y in 0..WIDTH {
            temp.data.insert(Coord { x: 0, y });
        }

        temp
    }

    fn check_move<BoundCheck: Fn(&Coord, Pos) -> bool>(
        &self,
        shape_type: &ShapeType,
        coord: &Coord,
        bound_test: &BoundCheck,
    ) -> bool {
        // Check if next coord overlaps with rocks or touches walls
        let (shape_width, offsets) = match shape_type {
            ShapeType::HorizontalLine => (HORIZONTAL_LINE_WIDTH, HORIZONTAL_LINE_OFFSETS.iter()),
            ShapeType::Cross => (CROSS_WIDTH, CROSS_OFFSETS.iter()),
            ShapeType::L => (L_WIDTH, L_OFFSETS.iter()),
            ShapeType::VerticalLine => (VERTICAL_LINE_WIDTH, VERTICAL_LINE_OFFSETS.iter()),
            ShapeType::Block => (BLOCK_WIDTH, BLOCK_OFFSETS.iter()),
        };
        if bound_test(coord, shape_width) {
            return false;
        }
        // The offsets applied to the next coord construct the shape
        for (x, y) in offsets {
            if self.data.contains(&coord.move_to_offsets(*x, *y)) {
                // hit rocks, ignore the move
                return false;
            }
        }
        true
    }

    fn get_spawn_coord(&self) -> Coord {
        Coord {
            x: self.height + 4,
            y: 2,
        }
    }

    fn add_rock(&mut self, shape_type: &ShapeType, coord: Coord) {
        let offsets = match shape_type {
            ShapeType::HorizontalLine => HORIZONTAL_LINE_OFFSETS.iter(),
            ShapeType::Cross => CROSS_OFFSETS.iter(),
            ShapeType::L => L_OFFSETS.iter(),
            ShapeType::VerticalLine => VERTICAL_LINE_OFFSETS.iter(),
            ShapeType::Block => BLOCK_OFFSETS.iter(),
        };
        let mut max_x = self.height;
        for (x, y) in offsets {
            let next = coord.move_to_offsets(*x, *y);
            max_x = std::cmp::max(max_x, next.x);
            self.data.insert(next);
        }
        self.height = max_x;
    }

    /** Find the highest value for every column, this is the floor for the current buffer, but return relative coordinates so that they can be cached and looked up
     */
    fn get_floor(&self) -> Floor {
        let mut floor = Floor::default();

        for (y, coord) in floor.iter_mut().enumerate() {
            for x in (0..self.height + 1).rev() {
                let temp = Coord { x, y };
                if self.data.contains(&temp) {
                    *coord = temp;
                    break;
                }
            }
        }

        // Return relative values so that different absolute floors are the same for the cache
        let min_x = floor.iter().map(|coord| coord.x).min().unwrap();
        floor.iter_mut().for_each(|coord| coord.x -= min_x);

        floor
    }

    fn height(&self) -> Pos {
        self.cumulative_height + self.height
    }
}

impl fmt::Display for VerticalChamber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "VerticalChamber [{} x {}]", self.height, WIDTH)?;
        for x in (0..self.height + 3).rev() {
            for y in 0..WIDTH {
                let mut value = '.';
                if self.data.contains(&Coord { x, y }) {
                    value = '#';
                }
                write!(f, "{}", value)?
            }
            writeln!(f)?
        }
        Ok(())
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

    let mut chamber = VerticalChamber::new();
    type StoppedRocks = usize;
    let mut stopped_rocks: StoppedRocks = 0;
    let mut cache: HashMap<(usize, usize, Floor), (StoppedRocks, Pos)> = Default::default();
    const MAX_STOPPED_ROCKS: StoppedRocks = 1000000000000;

    const SHAPE_TYPES: [ShapeType; 5] = [
        ShapeType::HorizontalLine,
        ShapeType::Cross,
        ShapeType::L,
        ShapeType::VerticalLine,
        ShapeType::Block,
    ];

    let y_bound_check = |coord: &Coord, shape_width: Pos| coord.y + shape_width - 1 > WIDTH - 1;
    let x_bound_check = |_: &Coord, _: Pos| false;
    let mut direction_index = 0;

    loop {
        let shape_type = &SHAPE_TYPES[stopped_rocks % SHAPE_TYPES.len()];
        let mut coord = chamber.get_spawn_coord();
        loop {
            let direction = jet_patterns.index(direction_index);
            // The next index
            direction_index = (direction_index + 1) % jet_patterns.len();
            let next_coord = coord.move_to(direction.clone());
            if !(coord.y == 0 && next_coord.y == 0)
                && chamber.check_move(shape_type, &next_coord, &y_bound_check)
            {
                // The move succeeded, we update the coord
                coord = next_coord;
            }

            let next_coord = coord.move_down();
            if !chamber.check_move(shape_type, &next_coord, &x_bound_check) {
                // A downward movement caused the rock to stop, add it to the chamber
                chamber.add_rock(shape_type, coord);
                stopped_rocks += 1;

                if let Some((previous_stopped_rocks, previous_height)) = cache.insert(
                    (
                        direction_index,
                        stopped_rocks % SHAPE_TYPES.len(),
                        chamber.get_floor(),
                    ),
                    (stopped_rocks, chamber.height),
                ) {
                    // We have identified a cycle at this configuration. This means we can "simulate" iterations of the rock falling process to get as close as possible to MAX_STOPPED_ROCKS
                    // How much height is gained by this cycle
                    let delta_height = chamber.height - previous_height;
                    // How many rocks it takes to do this cycle
                    let delta_rocks = stopped_rocks - previous_stopped_rocks;

                    // How many cycles we can do
                    let n_cycles = (MAX_STOPPED_ROCKS - stopped_rocks) / delta_rocks;

                    // How much total height will be gained by performing n_cycles
                    chamber.cumulative_height += delta_height * n_cycles;

                    // How many stopped rocks we can skip
                    let temp = stopped_rocks;
                    stopped_rocks += delta_rocks * n_cycles;

                    println!("Skipped {} rocks", stopped_rocks - temp);

                    assert!(stopped_rocks <= MAX_STOPPED_ROCKS);
                }

                break;
            }

            coord = next_coord;
        }

        if stopped_rocks == MAX_STOPPED_ROCKS {
            break;
        }
    }
    println!("{}", chamber.height());
}
