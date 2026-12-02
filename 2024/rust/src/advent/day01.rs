use crate::utils::*;

use eyre::Result;
use nom::character::complete;
use nom::IResult;
use nom::{character::complete::space0, sequence::separated_pair};

use std::{collections::BTreeMap, fs};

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
    let (mut left, mut right) = parse_lists(input)?;
    left.sort();
    right.sort();
    Ok(left
        .into_iter()
        .zip(right.into_iter())
        .map(|(l, r)| l.abs_diff(r))
        .sum())
}

fn part_two_inner(input: &str) -> Result<u32> {
    let (left, right) = parse_lists(input)?;
    let mut counts: BTreeMap<u32, u32> = BTreeMap::new();
    for e in right.into_iter() {
        *counts.entry(e).or_default() += 1;
    }
    Ok(left
        .into_iter()
        .map(|e| e * *counts.entry(e).or_default())
        .sum())
}

// fn parse_lists_without_nom(input: &str) -> Result<(Vec<u32>, Vec<u32>)> {
//     let numbers: Result<Vec<(u32, u32)>> = input
//         .trim()
//         .lines()
//         .map(|line| {
//             // grab maybe a list of numbers, then grab a tuple
//             let numbers: Result<Vec<u32>> = line.split_ascii_whitespace().map(str::parse).collect();
//             let (l, r) = numbers?.into_iter().next_tuple().unwrap();
//             Ok((l, r))
//             // alternatively, grab a tuple of maybe numbers
//             let (l, r) = line
//                 .split_ascii_whitespace()
//                 .map(str::parse)
//                 .next_tuple()
//                 .ok_or_else(|| eyre!("no next tuple"))?;
//             Ok((l?, r?))
//         })
//         .collect();
//     Ok(numbers?.into_iter().unzip())
// }

fn parse_lists(input: &str) -> Result<(Vec<u32>, Vec<u32>)> {
    let numbers: Result<Vec<(u32, u32)>> = input
        .trim()
        .lines()
        .map(|line| {
            fn parser(input: &str) -> IResult<&str, (u32, u32)> {
                separated_pair(complete::u32, space0, complete::u32)(input)
            }
            let (_, (l, r)) = parser(line).map_err(|e| e.to_owned())?;
            Ok((l, r))
        })
        .collect();
    Ok(numbers?.into_iter().unzip())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
3   4
4   3
2   5
1   3
3   9
3   3
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 11);
        assert_eq!(part_one().unwrap(), 1222801);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 31);
        assert_eq!(part_two().unwrap(), 22545250);
    }
}
