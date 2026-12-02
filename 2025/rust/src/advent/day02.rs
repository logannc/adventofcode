use crate::utils::*;

use eyre::{Report, Result};
use std::fs;
use std::ops::RangeInclusive;
use std::str::FromStr;

pub fn part_one() -> Result<u64> {
    let input_path = problem_input_path(2, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u64> {
    let input_path = problem_input_path(2, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u64> {
    let rangeset: RangeSet = str::parse(input)?;
    Ok(rangeset
        .ranges
        .iter()
        .cloned()
        .map(|r| r.filter(is_fake).sum::<u64>())
        .sum())
}

fn part_two_inner(input: &str) -> Result<u64> {
    let rangeset: RangeSet = str::parse(input)?;
    Ok(rangeset
        .ranges
        .iter()
        .cloned()
        .map(|r| r.filter(is_faker).sum::<u64>())
        .sum())
}

fn is_fake(num: &u64) -> bool {
    let num_str = num.to_string();
    let (left, right) = num_str.split_at(num_str.len() / 2);
    left == right
}

fn is_faker(num: &u64) -> bool {
    let num_str = num.to_string();
    let num_str_len = num_str.len();
    // TODO: could probably replace this with a parallel scanning on chunk size
    // e.g., for chunk_size 3, scan 0, 3, 6 are the same character and 1, 4, 7 are the same character and 2, 5, 8 are the same character
    for chunk_size in (1..num_str_len) {
        if num_str_len % chunk_size == 0 {
            let chunks: Vec<String> = num_str
                .clone()
                .chars()
                .collect::<Vec<char>>()
                .chunks(chunk_size)
                .map(|c| c.iter().collect::<String>())
                .collect();
            let fe = &chunks[0];
            if chunks.iter().skip(1).all(|e| e == fe) {
                return true;
            }
        }
    }
    return false;
}

struct RangeSet {
    ranges: Vec<RangeInclusive<u64>>,
}

impl FromStr for RangeSet {
    type Err = Report;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let ranges: Result<Vec<RangeInclusive<u64>>> = s
            .trim()
            .split(',')
            .map(|range_str| {
                let (left, right) = range_str.split_once('-').unwrap();
                let left = str::parse::<u64>(left)?;
                let right = str::parse::<u64>(right)?;
                Ok(left..=right)
            })
            .collect();
        let ranges = ranges?;
        Ok(RangeSet { ranges })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 1227775554);
        assert_eq!(part_one().unwrap(), 44854383294);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 4174379265);
        assert_eq!(part_two().unwrap(), 55647141923);
    }
}
