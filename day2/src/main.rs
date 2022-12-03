use std::env;
use std::fs::File;
use std::io::BufReader;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(PartialEq, Clone, Debug)]
pub enum Move {
    Rock,
    Paper,
    Scissors,
}

#[derive(Debug)]
pub enum Outcome {
    Win,
    Draw,
    Lose,
}

impl Move {
    fn from(value: Option<char>) -> Option<Self> {
        match value {
            Some('A') => Some(Move::Rock),
            Some('B') => Some(Move::Paper),
            Some('C') => Some(Move::Scissors),
            _ => None,
        }
    }

    fn get_score(&self) -> u64 {
        match self {
            Move::Rock => 1u64,
            Move::Paper => 2u64,
            Move::Scissors => 3u64,
        }
    }
}

impl Outcome {
    fn from(value: Option<char>) -> Option<Self> {
        match value {
            Some('X') => Some(Outcome::Lose),
            Some('Y') => Some(Outcome::Draw),
            Some('Z') => Some(Outcome::Win),
            _ => None,
        }
    }

    fn get_score(&self) -> u64 {
        match self {
            Outcome::Win => 6,
            Outcome::Draw => 3,
            Outcome::Lose => 0,
        }
    }

    fn get_move_for_outcome(&self, opponent_move: Move) -> Move {
        match self {
            Outcome::Win => match opponent_move {
                Move::Rock => Move::Paper,
                Move::Paper => Move::Scissors,
                Move::Scissors => Move::Rock,
            },
            Outcome::Draw => opponent_move,
            Outcome::Lose => match opponent_move {
                Move::Rock => Move::Scissors,
                Move::Paper => Move::Rock,
                Move::Scissors => Move::Paper,
            },
        }
    }
}

pub fn get_total_score(opponent_move: Option<Move>, outcome: Option<Outcome>) -> u64 {
    if opponent_move.is_none() || outcome.is_none() {
        return 0u64;
    }
    let outcome = outcome.unwrap();
    outcome
        .get_move_for_outcome(opponent_move.unwrap())
        .get_score()
        + outcome.get_score()
}

pub fn find_score(reader: impl std::io::BufRead) -> Result<u64> {
    let mut score = 0u64;
    for line in reader.lines() {
        let line = line?;
        let mut chars = line.chars();
        // line format is "<oppponent move> <my move>"
        score += get_total_score(Move::from(chars.next()), Outcome::from(chars.nth(1)));
    }
    Ok(score)
}

pub fn solve(filename: String) -> Result<u64> {
    find_score(BufReader::new(File::open(filename)?))
}

fn main() -> Result<()> {
    println!(
        "{}",
        solve(env::args().nth(1).expect("usage: <bin> <filename>"))?
    );
    Ok(())
}
