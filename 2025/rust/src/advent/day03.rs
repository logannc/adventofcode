use crate::utils::*;

use eyre::{Report, Result};
use itertools::Itertools;
use std::fs;
use std::ops::RangeInclusive;
use std::str::FromStr;

pub fn part_one() -> Result<u64> {
    let input_path = problem_input_path(3, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u64> {
    let input_path = problem_input_path(3, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u64> {
    let banks: Result<Vec<BatteryBank>> = input.trim().lines().map(str::parse).collect();
    let banks = banks?;
    Ok(banks.into_iter().map(|b| b.max_jolt_n(2)).sum())
}

fn part_two_inner(input: &str) -> Result<u64> {
    let banks: Result<Vec<BatteryBank>> = input.trim().lines().map(str::parse).collect();
    let banks = banks?;
    Ok(banks.into_iter().map(|b| b.max_jolt_n(12)).sum())
}

struct BatteryBank {
    batteries: Vec<u64>
}

impl FromStr for BatteryBank {
    type Err = Report;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let batteries: Vec<u64> = s.trim().chars().map(|c| c.to_digit(10).unwrap() as u64).collect();
        Ok(BatteryBank { batteries: batteries })
    }
}

impl BatteryBank {
    fn max_jolt_n(&self, n: usize) -> u64 {
        let mut digits = Vec::with_capacity(n);
        let mut next_start_idx = 0;
        while digits.len() < n {
            let batteries = &self.batteries[next_start_idx..self.batteries.len() - (n-digits.len()-1)];
            let mut batteries = batteries.iter().enumerate();
            let (mut cur_max_idx, &cur_max) = batteries.next().unwrap();
            let mut cur_max = cur_max;
            for (i, j) in batteries {
                if *j > cur_max {
                    cur_max = *j;
                    cur_max_idx = i;
                }
            }
            digits.push(cur_max);
            next_start_idx += cur_max_idx + 1;
        }
        str::parse(&digits.into_iter().join("")).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
987654321111111
811111111111119
234234234234278
818181911112111
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 357);
        assert_eq!(part_one().unwrap(), 17324);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 3121910778619);
        assert_eq!(part_two().unwrap(), 171846613143331);
    }
}
