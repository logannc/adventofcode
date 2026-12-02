use crate::utils::*;
use eyre::Result;
use itertools::Itertools;
use std::fs;

pub fn part_one() -> Result<i32> {
    let input_path = problem_input_path(9, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_one_inner(&content)?;
    println!("{result}");
    Ok(result)
}

pub fn part_two() -> Result<i32> {
    let input_path = problem_input_path(9, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_two_inner(&content)?;
    println!("{result}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<i32> {
    let sequences = parse_input(input);
    Ok(sequences.into_iter().map(predict_next).sum())
}

fn part_two_inner(input: &str) -> Result<i32> {
    let sequences = parse_input(input);
    Ok(sequences.into_iter().map(predict_back).sum())
}

fn parse_input(input: &str) -> Vec<Vec<i32>> {
    input
        .trim()
        .lines()
        .map(|line| {
            line.split_ascii_whitespace()
                .map(|s| str::parse::<i32>(s).unwrap())
                .collect()
        })
        .collect()
}

fn predict_next(seq: Vec<i32>) -> i32 {
    if seq.iter().all(|i| *i == 0) {
        return 0;
    }
    let diffs: Vec<i32> = seq.iter().tuple_windows().map(|(l, r)| r - l).collect();
    let next = predict_next(diffs);
    seq.last().unwrap() + next
}

fn predict_back(seq: Vec<i32>) -> i32 {
    if seq.iter().all(|i| *i == 0) {
        return 0;
    }
    let diffs: Vec<i32> = seq.iter().tuple_windows().map(|(l, r)| r - l).collect();
    let next = predict_back(diffs);
    seq.first().unwrap() - next
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
0 3 6 9 12 15
1 3 6 10 15 21
10 13 16 21 30 45
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 114);
        assert_eq!(part_one().unwrap(), 1987402313);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 2);
        assert_eq!(part_two().unwrap(), 900);
    }
}
