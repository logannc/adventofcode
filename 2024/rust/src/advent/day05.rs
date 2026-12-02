use crate::utils::*;

use eyre::eyre;
use eyre::Result;
use std::fs;

pub fn part_one() -> Result<u32> {
    let input_path = problem_input_path(5, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u32> {
    let input_path = problem_input_path(5, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");

    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u32> {
    let (rules, updates) = parse(input)?;
    Ok(updates
        .into_iter()
        .filter(|u| update_valid(u, &rules))
        .map(|u| u[u.len() / 2])
        .sum())
}

fn part_two_inner(input: &str) -> Result<u32> {
    let (rules, updates) = parse(input)?;
    Ok(updates
        .into_iter()
        .filter(|u| !update_valid(u, &rules))
        .map(|u| fix_update(u, &rules))
        .map(|u| u[u.len() / 2])
        .sum())
}

fn update_valid(update: &Vec<u32>, rules: &Vec<(u32, u32)>) -> bool {
    for (left, right) in rules {
        let left_idx = update.iter().position(|el| el == left);
        let right_idx = update.iter().position(|el| el == right);
        if left_idx.is_some() && right_idx.is_some() && right_idx < left_idx {
            return false;
        }
    }
    true
}

fn fix_update(mut update: Vec<u32>, rules: &Vec<(u32, u32)>) -> Vec<u32> {
    while !update_valid(&update, rules) {
        for (left, right) in rules {
            let left_idx = update.iter().position(|el| el == left);
            let right_idx = update.iter().position(|el| el == right);
            if left_idx.is_some() && right_idx.is_some() && right_idx < left_idx {
                update.swap(right_idx.unwrap(), left_idx.unwrap());
            }
        }
    }
    update
}

fn parse(input: &str) -> Result<(Vec<(u32, u32)>, Vec<Vec<u32>>)> {
    let (rules, updates) = input
        .trim()
        .split_once("\n\n")
        .ok_or_else(|| eyre!("failed to split \\n\\n"))?;
    let rules = rules
        .trim()
        .lines()
        .map(|line| {
            let (left, right) = line.split_once("|").unwrap();
            (
                str::parse::<u32>(left).unwrap(),
                str::parse::<u32>(right).unwrap(),
            )
        })
        .collect();
    let updates = updates
        .trim()
        .lines()
        .map(|line| {
            let v: Result<Vec<u32>, _> = line.split(',').map(str::parse).collect();
            v.unwrap()
        })
        .collect();
    Ok((rules, updates))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
47|53
97|13
97|61
97|47
75|29
61|13
75|53
29|13
97|29
53|29
61|53
97|53
61|29
47|13
75|47
97|75
47|61
75|61
47|29
75|13
53|13

75,47,61,53,29
97,61,53,29,13
75,29,13
75,97,47,61,53
61,13,29
97,13,75,29,47
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 143);
        assert_eq!(part_one().unwrap(), 4814);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 123);
        assert_eq!(part_two().unwrap(), 5448);
    }
}
