use crate::utils::*;

use eyre::{Report, Result};
use std::collections::HashMap;
use std::fs;
use std::ops::RangeInclusive;
use std::str::FromStr;

pub fn part_one() -> Result<i32> {
    let input_path = problem_input_path(2, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<i32> {
    let input_path = problem_input_path(2, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<i32> {
    let mut pos = 0;
    let instructions: Vec<i32> = input.trim().chars().flat_map(roygbv_to_mod).collect();
    for instruction in instructions {
        let diff = instruction - (pos % 6);
        let diff = diff.rem_euclid(6);
        let diff = if diff == 0 { 6 } else { diff };
        pos += diff;
    }
    Ok(pos)
}

fn part_two_inner(input: &str) -> Result<i32> {
    let mut pos: i32 = 0;
    let instructions: Vec<i32> = input.trim().chars().flat_map(roygbv_to_mod).collect();
    let mut instruction_counts: HashMap<i32, i32> = HashMap::new();
    for instruction in instructions {
        *instruction_counts.entry(instruction).or_default() += 1;
    }
    pos += 6 * instruction_counts.remove(&6).unwrap();
    while !instruction_counts.is_empty() {
        let (mut max_key, mut max_distance) = (0, 0);
        for &key in instruction_counts.keys() {
            let distance = (key - pos.rem_euclid(6)).rem_euclid(6);
            if distance > max_distance {
                (max_key, max_distance) = (key, distance);
            }
        }
        pos += max_distance + 6 * (instruction_counts.remove(&max_key).unwrap() - 1);
    }
    Ok(pos)
}

fn roygbv_to_mod(c: char) -> Option<i32> {
    match c {
        'r' => Some(6),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT1: &str = "roygbv";
    const TEST_INPUT2: &str = "vbgyor";
    const TEST_INPUT3: &str = "vvvvvv";

    const TEST_INPUT4: &str = "rybryb";
    const TEST_INPUT5: &str = "vrvbvg";
    const TEST_INPUT6: &str = "groovyyoyo";
    const TEST_INPUT7: &str = "roygbvroygbvroygbv";

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT1).unwrap(), 11);
        assert_eq!(part_one_inner(TEST_INPUT2).unwrap(), 30);
        assert_eq!(part_one_inner(TEST_INPUT3).unwrap(), 35);
        assert_eq!(part_one().unwrap(), 3225);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT4).unwrap(), 32);
        assert_eq!(part_two_inner(TEST_INPUT5).unwrap(), 33);
        assert_eq!(part_two_inner(TEST_INPUT6).unwrap(), 55);
        assert_eq!(part_two_inner(TEST_INPUT7).unwrap(), 103);
        assert_eq!(part_two().unwrap(), 5455);
    }
}
