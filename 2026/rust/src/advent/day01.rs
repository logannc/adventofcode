use crate::utils::*;

use eyre::{Report, Result};
use itertools::Itertools;
use std::collections::HashMap;
use std::fs;
use std::str::FromStr;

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
    let ids: Result<Vec<u32>, _> = input.trim().lines().map(str::parse).collect();
    let ids = ids?;
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for id in ids {
        *counts.entry(id).or_default() += 1;
    }
    let result = counts
        .iter()
        .sorted_by_key(|(_, count)| **count)
        .rev()
        .take(3)
        .map(|(id, _)| id)
        .product();
    Ok(result)
}

fn part_two_inner(input: &str) -> Result<u32> {
    let ids: Result<Vec<u32>, _> = input.trim().lines().map(str::parse).collect();
    let ids = ids?;
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for id in ids {
        *counts.entry(id).or_default() += 1;
    }
    let result = counts
        .iter()
        .sorted_by_key(|(_, count)| **count)
        .take(3)
        .map(|(id, _)| id)
        .product();
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 186276);
        assert_eq!(part_one().unwrap(), 239018234);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 193050);
        assert_eq!(part_two().unwrap(), 136246968);
    }
}
