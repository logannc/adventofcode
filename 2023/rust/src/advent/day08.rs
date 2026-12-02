use crate::utils::*;
use eyre::{ContextCompat, Result};
use nom::{
    bytes::complete::tag,
    character::complete::alphanumeric1,
    sequence::{delimited, pair, preceded},
    IResult,
};
use rayon::iter::{ParallelBridge, ParallelIterator};
use std::{collections::HashMap, fs};

pub fn part_one() -> Result<usize> {
    let input_path = problem_input_path(8, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_one_inner(&content)?;
    println!("{result}");
    Ok(result)
}

pub fn part_two() -> Result<usize> {
    let input_path = problem_input_path(8, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_two_inner(&content)?;
    println!("{result}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<usize> {
    let (directions, nodes) = parse_input(input)?;
    let mut location = "AAA".to_string();
    let mut count = 0;
    for turn in directions.into_iter().cycle() {
        if location == "ZZZ" {
            break;
        }
        let (left, right) = nodes.get(&location).unwrap();
        match turn {
            Direction::Left => location = left.clone(),
            Direction::Right => location = right.clone(),
        }
        count += 1;
    }
    Ok(count)
}

fn part_two_inner(input: &str) -> Result<usize> {
    let (directions, nodes) = parse_input(input)?;
    let locations: Vec<String> = nodes.keys().filter(|l| l.ends_with('A')).cloned().collect();
    Ok(locations
        .into_iter().par_bridge()
        .map(|mut location| {
            let mut count: usize = 0;
            for turn in directions.iter().cycle() {
                if location.ends_with('Z') {
                    break;
                }
                let (left, right) = nodes.get(&location).unwrap();
                match turn {
                    Direction::Left => location = left.clone(),
                    Direction::Right => location = right.clone(),
                }
                count += 1;
            }
            count
        }).reduce(|| 1, num::integer::lcm))
}

fn parse_input(input: &str) -> Result<(Vec<Direction>, HashMap<String, (String, String)>)> {
    let (directions, nodes) = input
        .trim()
        .split_once("\n\n")
        .wrap_err("unable to split on blank line")?;
    let directions = directions
        .chars()
        .filter_map(Direction::from_char)
        .collect();
    fn line_parser(line: &str) -> IResult<&str, (&str, (&str, &str))> {
        pair(
            alphanumeric1,
            preceded(
                tag(" = "),
                pair(
                    preceded(tag("("), alphanumeric1),
                    delimited(tag(", "), alphanumeric1, tag(")")),
                ),
            ),
        )(line)
    }
    let nodes = nodes
        .lines()
        .map(|line| {
            let (_, (n, (l, r))) = line_parser(line).unwrap();
            (n.to_string(), (l.to_string(), r.to_string()))
        })
        .collect();
    Ok((directions, nodes))
}

#[derive(Debug, Clone, Copy)]
enum Direction {
    Left,
    Right,
}

impl Direction {
    fn from_char(c: char) -> Option<Direction> {
        match c {
            'L' => Some(Direction::Left),
            'R' => Some(Direction::Right),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
LLR

AAA = (BBB, BBB)
BBB = (AAA, ZZZ)
ZZZ = (ZZZ, ZZZ)
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 6);
        assert_eq!(part_one().unwrap(), 15989);
    }

    const TEST_INPUT_2: &str = r#"
LR

11A = (11B, XXX)
11B = (XXX, 11Z)
11Z = (11B, XXX)
22A = (22B, XXX)
22B = (22C, 22C)
22C = (22Z, 22Z)
22Z = (22B, 22B)
XXX = (XXX, XXX)"#;

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT_2).unwrap(), 6);
        assert_eq!(part_two().unwrap(), 13830919117339);
    }
}
