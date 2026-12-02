use crate::utils::*;

use eyre::{Result, Report};
use std::str::FromStr;
use std::fs;

pub fn part_one() -> Result<u32> {
    let input_path = problem_input_path(1, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u32> {
    let input_path = problem_input_path(1, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u32> {
    let directions: Result<Vec<Direction>> = input.trim().lines().map(str::parse).collect();
    let directions = directions?;
    let mut dial = Dial::default();
    let mut zeroes = 0;
    for direction in directions {
        match direction {
            Direction::Left(l) => {
                dial = dial.left(l)
            },
            Direction::Right(r) => {
                dial = dial.right(r)
            }
        }
        if 0 == dial.position {
            zeroes += 1;
        }
    }
    Ok(zeroes)
}

fn part_two_inner(input: &str) -> Result<u32> {
    let directions: Result<Vec<Direction>> = input.trim().lines().map(str::parse).collect();
    let directions = directions?;
    let mut dial = Dial::default();
    let mut zeroes = 0;
    for direction in directions {
        let incr;
        match direction {
            Direction::Left(l) => {
                (dial, incr) = dial.left_ticks(l)
            },
            Direction::Right(r) => {
                (dial, incr) = dial.right_ticks(r)
            }
        }
        zeroes += incr;
    }
    Ok(zeroes)
}


#[derive(Clone, Copy, Debug)]
struct Dial {
    position: i32
}

impl Dial {
    fn left(self, ticks: i32) -> Self {
        Dial { position: (self.position - ticks).rem_euclid(100)}
    }
    fn right(self, ticks: i32) -> Self {
        Dial { position: (self.position + ticks).rem_euclid(100) }
    }
    fn left_ticks(self, ticks: i32) -> (Self, u32) {
        let mut d = self;
        let mut zeroes = ticks as u32 / 100;
        for _ in 0..(ticks%100) {
            d = d.left(1);
            if 0 == d.position {
                zeroes += 1;
            }
        }
        (d, zeroes)
    }
    fn right_ticks(self, ticks: i32) -> (Self, u32) {
        let mut d = self;
        let mut zeroes = ticks as u32 / 100;
        for _ in 0..(ticks%100) {
            d = d.right(1);
            if 0 == d.position {
                zeroes += 1;
            }
        }
        (d, zeroes)
    }
}

impl Default for Dial {
    fn default() -> Self {
        Self { position: 50 }
    }
}


enum Direction {
    Left(i32),
    Right(i32)
}

impl FromStr for Direction {
    type Err = Report;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (d, n) = s.split_at(1);
        let d = d.chars().next().unwrap();
        match d {
            'L' => {
                Ok(Direction::Left(str::parse(n)?))
            },
            'R' => {
                Ok(Direction::Right(str::parse(n)?))
            }
            _ => {
                Err(Report::msg(format!("unrecognized literal: {}", d)))
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 3);
        assert_eq!(part_one().unwrap(), 1052);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 6);
        assert_eq!(part_two().unwrap(), 6295);
    }
}
