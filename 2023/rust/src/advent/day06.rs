use crate::utils::*;
use eyre::{ContextCompat, Report, Result};

use std::{fs, str::FromStr};

pub fn part_one() -> Result<usize> {
    let input_path = problem_input_path(6, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_one_inner(&content)?;
    println!("{result}");
    Ok(result)
}

pub fn part_two() -> Result<usize> {
    let input_path = problem_input_path(6, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_two_inner(&content)?;
    println!("{result}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<usize> {
    let records: RaceRecords = str::parse(input)?;
    Ok(records
        .records
        .into_iter()
        .filter_map(|r| r.winning_strategy_count().ok())
        .product())
}

fn part_two_inner(input: &str) -> Result<usize> {
    let records: RaceRecords = str::parse(input)?;
    let record = records.fix_kerning()?;
    record.winning_strategy_count()
}

struct Record {
    time: usize,
    distance: usize,
}

impl Record {
    fn winning_strategies(&self) -> impl DoubleEndedIterator<Item = Record> + '_ {
        let strategies = 1..self.time;
        let combinations = strategies.clone().zip(strategies.rev());
        let winners = combinations.filter_map(|(held, remaining)| {
            let distance = held * remaining;
            if distance > self.distance {
                Some(Record {
                    time: held,
                    distance,
                })
            } else {
                None
            }
        });
        winners
    }

    fn winning_strategy_count(&self) -> Result<usize> {
        let mut winners = self.winning_strategies();
        let first = winners.next().wrap_err("could not find first")?;
        let last = winners.last().wrap_err("could not find last")?;
        Ok(last.time - first.time + 1)
    }
}

struct RaceRecords {
    records: Vec<Record>,
}

impl RaceRecords {
    fn fix_kerning(self) -> Result<Record> {
        let time = str::parse(
            &self
                .records
                .iter()
                .map(|r| r.time.to_string())
                .collect::<String>(),
        )?;
        let distance = str::parse(
            &self
                .records
                .iter()
                .map(|r| r.distance.to_string())
                .collect::<String>(),
        )?;
        Ok(Record { time, distance })
    }
}

impl FromStr for RaceRecords {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parsed: Vec<Vec<usize>> = s
            .trim()
            .lines()
            .map(|line| {
                line.split_ascii_whitespace()
                    .filter_map(|ns| str::parse(ns).ok())
                    .collect()
            })
            .collect();
        let [times, distances]: [Vec<usize>; 2] = parsed
            .try_into()
            .map_err(|_| Report::msg("unable to destructure vec"))?;
        let records = times
            .into_iter()
            .zip(distances.into_iter())
            .map(|(time, distance)| Record { time, distance })
            .collect();
        Ok(RaceRecords { records })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
Time:      7  15   30
Distance:  9  40  200
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 288);
        assert_eq!(part_one().unwrap(), 840336);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 71503);
        assert_eq!(part_two().unwrap(), 41382569);
    }
}
