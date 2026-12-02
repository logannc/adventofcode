use crate::utils::*;

use eyre::{Report, Result};
use num::iter::Range;
use std::collections::BTreeSet;
use std::fs;
use std::ops::RangeInclusive;
use std::str::FromStr;

pub fn part_one() -> Result<u64> {
    let input_path = problem_input_path(5, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u64> {
    let input_path = problem_input_path(5, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u64> {
    let inventory: Inventory = str::parse(input)?;
    Ok(inventory.ingredients.iter().filter(|i| inventory.is_fresh(**i)).count() as u64)
}

fn part_two_inner(input: &str) -> Result<u64> {
    let inventory: Inventory = str::parse(input)?;
    let mut set = rangemap::RangeInclusiveSet::new();
    for r in inventory.fresh.into_iter() {
        set.insert(r);
    }
    Ok(set.into_iter().map(|r| r.end()-r.start()+1).sum())
}

struct Inventory {
    fresh: Vec<RangeInclusive<u64>>,
    ingredients: Vec<u64>, // maybe needs to be set we'll see
}

impl Inventory {
    fn is_fresh(&self, id: u64) -> bool {
        self.fresh.iter().any(|r| r.contains(&id))
    }
}

impl FromStr for Inventory {
    type Err = Report;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let (fresh_ranges, ingredients) = s.trim().split_once("\n\n").unwrap();
        let fresh: Result<Vec<RangeInclusive<u64>>> = fresh_ranges
            .trim()
            .lines()
            .map(|line|{
                let (l, r) = line.split_once('-').unwrap();
                let l = str::parse::<u64>(l)?;
                let r = str::parse::<u64>(r)?;
                Ok(l..=r)
            }).collect();
        let fresh = fresh?;
        let ingredients: Vec<u64> = ingredients.trim().lines().map(|id| str::parse::<u64>(id).unwrap()).collect();
        Ok(Inventory { fresh, ingredients })
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
3-5
10-14
16-20
12-18

1
5
8
11
17
32
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 3);
        assert_eq!(part_one().unwrap(), 674);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 14);
        assert_eq!(part_two().unwrap(), 352509891817881);
    }
}
