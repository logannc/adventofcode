use crate::utils::*;

use eyre::{OptionExt, Report, Result};
use itertools::Itertools;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

use std::fs;

use std::str::FromStr;

pub fn part_one() -> Result<u64> {
    let input_path = problem_input_path(7, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u64> {
    let input_path = problem_input_path(7, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");

    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u64> {
    let unsolved_equations: Result<Vec<UnsolvedEquation>, _> =
        input.trim().lines().map(str::parse).collect();
    let unsolved_equations = unsolved_equations?;
    Ok(unsolved_equations
        .par_iter()
        .filter(|ue| {
            Operators::part_one_combinations(ue.operands.len() - 1).any(|c| {
                Operators::evaluate_interleave(&c, &ue.operands)
                    .map(|v| v == ue.result)
                    .unwrap_or(false)
            })
        })
        .map(|ue| ue.result)
        .sum())
}

fn part_two_inner(input: &str) -> Result<u64> {
    let unsolved_equations: Result<Vec<UnsolvedEquation>, _> =
        input.trim().lines().map(str::parse).collect();
    let unsolved_equations = unsolved_equations?;
    Ok(unsolved_equations
        .par_iter()
        .filter(|ue| {
            Operators::part_two_combinations(ue.operands.len() - 1).any(|c| {
                Operators::evaluate_interleave(&c, &ue.operands)
                    .map(|v| v == ue.result)
                    .unwrap_or(false)
            })
        })
        .map(|ue| ue.result)
        .sum())
}

struct UnsolvedEquation {
    result: u64,
    operands: Vec<u64>,
}

impl FromStr for UnsolvedEquation {
    type Err = Report;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let (result, operands) = line
            .split_once(":")
            .ok_or_eyre("unable to split on delimiter")?;
        let result = str::parse(result)?;
        let operands: Result<Vec<u64>, _> = operands
            .trim()
            .split_ascii_whitespace()
            .map(str::parse)
            .collect();
        let operands = operands?;
        Ok(UnsolvedEquation { result, operands })
    }
}

#[derive(Copy, Clone, Debug)]
enum Operators {
    Add,
    Multiply,
    Concatenation,
}

impl Operators {
    fn part_one_combinations(n: usize) -> impl Iterator<Item = Vec<Operators>> {
        let operators = [Operators::Add, Operators::Multiply];
        let many = vec![operators; n];
        many.into_iter().multi_cartesian_product()
    }
    fn part_two_combinations(n: usize) -> impl Iterator<Item = Vec<Operators>> {
        let foo = [
            Operators::Add,
            Operators::Multiply,
            Operators::Concatenation,
        ];
        let many = vec![foo; n];
        many.into_iter().multi_cartesian_product()
    }
    fn evaluate(&self, left: u64, right: u64) -> u64 {
        match self {
            Operators::Add => left + right,
            Operators::Multiply => left * right,
            Operators::Concatenation => {
                let left_s = left.to_string();
                let right_s = right.to_string();
                let combined = left_s + &right_s;
                let result = str::parse(&combined);
                result.unwrap()
            }
        }
    }
    fn evaluate_interleave(operators: &Vec<Operators>, operands: &Vec<u64>) -> Result<u64> {
        operands
            .into_iter()
            .cloned()
            .enumerate()
            .reduce(|left, right| {
                let operator = operators[left.0];
                (right.0, operator.evaluate(left.1, right.1))
            })
            .map(|(_, v)| v)
            .ok_or_eyre("unable to reduce")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
190: 10 19
3267: 81 40 27
83: 17 5
156: 15 6
7290: 6 8 6 15
161011: 16 10 13
192: 17 8 14
21037: 9 7 18 13
292: 11 6 16 20
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 3749);
        assert_eq!(part_one().unwrap(), 945512582195);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 11387);
        assert_eq!(part_two().unwrap(), 271691107779347);
    }
}
