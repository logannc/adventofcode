use crate::utils::*;
use eyre::{ContextCompat, Report, Result};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    str::FromStr,
};

pub fn part_one() -> Result<u32> {
    let input_path = problem_input_path(4, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_one_inner(&content)?;
    println!("{result}");
    Ok(result)
}

pub fn part_two() -> Result<u32> {
    let input_path = problem_input_path(4, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_two_inner(&content)?;
    println!("{result}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u32> {
    let scratchoffs: Result<Vec<Scratchoff>, _> = input
        .trim()
        .lines()
        .map(|line| str::parse::<Scratchoff>(line))
        .collect();
    let scratchoffs = scratchoffs?;
    Ok(scratchoffs.into_iter().map(|s| s.points()).sum())
}

fn part_two_inner(input: &str) -> Result<u32> {
    let scratchoffs: Result<Vec<Scratchoff>, _> = input
        .trim()
        .lines()
        .map(|line| str::parse::<Scratchoff>(line))
        .collect();
    let scratchoffs = scratchoffs?;
    let mut counts: BTreeMap<usize, u32> = BTreeMap::new();
    for (i, s) in scratchoffs.into_iter().enumerate() {
        *counts.entry(i).or_default() += 1;
        let count = *counts.get(&i).unwrap();
        for c in i + 1..(i + 1 + s.winners() as usize) {
            *counts.entry(c).or_default() += count;
        }
    }
    Ok(counts.values().sum())
}

struct Scratchoff {
    winning: BTreeSet<u32>,
    candidates: BTreeSet<u32>,
}

impl Scratchoff {
    fn points(&self) -> u32 {
        let base: u32 = 2;
        let winners = self.winners();
        if winners > 0 {
            base.pow(winners - 1)
        } else {
            0
        }
    }

    fn winners(&self) -> u32 {
        self.candidates.intersection(&self.winning).count() as u32
    }
}

impl FromStr for Scratchoff {
    type Err = Report;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (_, rest) = s.split_once(':').wrap_err("unable to find : delimiter")?;
        let (winning, candidates) = rest
            .split_once('|')
            .wrap_err("unable to find | delimiter")?;
        let winning: Result<BTreeSet<u32>, _> = winning
            .trim()
            .split_ascii_whitespace()
            .map(|n| str::parse(n))
            .collect();
        let winning = winning?;
        let candidates: Result<BTreeSet<u32>, _> = candidates
            .trim()
            .split_ascii_whitespace()
            .map(|n| str::parse(n))
            .collect();
        let candidates = candidates?;
        Ok(Scratchoff {
            winning,
            candidates,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
Card 1: 41 48 83 86 17 | 83 86  6 31 17  9 48 53
Card 2: 13 32 20 16 61 | 61 30 68 82 17 32 24 19
Card 3:  1 21 53 59 44 | 69 82 63 72 16 21 14  1
Card 4: 41 92 73 84 69 | 59 84 76 51 58  5 54 83
Card 5: 87 83 26 28 32 | 88 30 70 12 93 22 82 36
Card 6: 31 18 13 56 72 | 74 77 10 23 35 67 36 11
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 13);
        assert_eq!(part_one().unwrap(), 21821);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 30);
        assert_eq!(part_two().unwrap(), 5539496);
    }
}
