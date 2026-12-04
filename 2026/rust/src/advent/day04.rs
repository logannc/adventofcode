use crate::advent::day04::ROYGBVU::Unknown;
use crate::utils::*;

use eyre::{Report, Result};
use itertools::Itertools;
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::str::FromStr;

pub fn part_one() -> Result<u64> {
    let input_path = problem_input_path(4, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u64> {
    let input_path = problem_input_path(4, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u64> {
    let barcodes: Result<Vec<Barcode>, _> = input.trim().lines().map(str::parse).collect();
    let barcodes = barcodes?;
    Ok(barcodes.iter().map(|b| b.minimum()).sum())
}

fn part_two_inner(input: &str) -> Result<u64> {
    let joined_input: String = input.trim().lines().join("");
    let barcode: Result<Barcode, _> = str::parse(&joined_input);
    let barcode = barcode?;
    Ok(barcode.minimum())
}

struct Barcode(Vec<ROYGBVU>);

impl Barcode {
    fn minimum(&self) -> u64 {
        let length = self.0.len();
        for p in 1..length {
            if (0..p)
                .map(|k| {
                    self.0
                        .iter()
                        .copied()
                        .skip(k)
                        .step_by(p)
                        .filter(|e| *e != ROYGBVU::Unknown)
                        .unique()
                        .count()
                })
                .all(|s| s <= 1)
            {
                return p as u64;
            }
        }
        length as u64
    }
}

impl FromStr for Barcode {
    type Err = Report;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let mut v = Vec::with_capacity(s.len());
        for c in s.chars() {
            match c {
                'r' => v.push(ROYGBVU::Red),
                'o' => v.push(ROYGBVU::Orange),
                'y' => v.push(ROYGBVU::Yellow),
                'g' => v.push(ROYGBVU::Green),
                'b' => v.push(ROYGBVU::Blue),
                'v' => v.push(ROYGBVU::Violet),
                '?' => v.push(ROYGBVU::Unknown),
                _ => return Err(eyre::Report::msg("unknown character")),
            }
        }
        Ok(Barcode(v))
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum ROYGBVU {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"#;

    const TEST_INPUT2: &str = r#"
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"#;

    #[test]
    fn part_one_works() {
        // assert_eq!(str::parse::<Barcode>("rgbrgbrgbr").unwrap().shortest_repeating_sequence(), 3);
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 16);
        assert_eq!(part_one().unwrap(), 7823);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT2).unwrap(), 16);
        assert_eq!(part_two().unwrap(), 1803);
    }
}
