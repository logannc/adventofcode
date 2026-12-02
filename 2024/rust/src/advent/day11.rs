use crate::utils::*;

use eyre::Result;

use std::collections::BTreeMap;
use std::fs;

pub fn part_one() -> Result<u64> {
    let input_path = problem_input_path(11, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u64> {
    let input_path = problem_input_path(11, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");

    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u64> {
    let stones = parse_stones(input)?;
    let mut cache = BTreeMap::new();
    Ok(stones
        .into_iter()
        .map(|stone| blink_n(stone, 25, &mut cache))
        .sum())
}

fn part_two_inner(input: &str) -> Result<u64> {
    let stones = parse_stones(input)?;
    let mut cache = BTreeMap::new();
    Ok(stones
        .into_iter()
        .map(|stone| blink_n(stone, 75, &mut cache))
        .sum())
}

fn parse_stones(input: &str) -> Result<Vec<u64>> {
    let result: Result<Vec<u64>, _> = input
        .trim()
        .split_ascii_whitespace()
        .map(str::parse)
        .collect();
    Ok(result?)
}

fn blink(stones: Vec<u64>) -> Vec<u64> {
    stones
        .into_iter()
        .flat_map(|stone| {
            let stone_string = stone.to_string();
            if 0 == stone {
                vec![1]
            } else if stone_string.len() % 2 == 0 {
                let (left, right) = stone_string.split_at(stone_string.len() / 2);
                vec![
                    str::parse(left).unwrap(),
                    str::parse(right.trim_start_matches('0')).unwrap_or_default(),
                ]
            } else {
                vec![stone * 2024]
            }
        })
        .collect()
}

fn blink_n(stone: u64, n: u64, cache: &mut BTreeMap<(u64, u64), u64>) -> u64 {
    if 0 == n {
        return 1;
    }
    let key = (stone, n);
    if let Some(size) = cache.get(&key) {
        return *size;
    }
    let size = blink(vec![stone])
        .into_iter()
        .map(|stone| blink_n(stone, n - 1, cache))
        .sum();
    cache.insert(key, size);
    size
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
125 17
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 55312);
        assert_eq!(part_one().unwrap(), 194557);
    }

    #[test]
    fn part_two_works() {
        // assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 0);
        assert_eq!(part_two().unwrap(), 231532558973909);
    }
}
