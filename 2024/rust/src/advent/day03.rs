use crate::utils::*;

use eyre::Result;

use regex::Regex;
use std::fs;

pub fn part_one() -> Result<u32> {
    let input_path = problem_input_path(3, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u32> {
    let input_path = problem_input_path(3, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u32> {
    let instructions = find_instructions(input)?;
    Ok(instructions.into_iter().map(|(l, r)| l * r).sum())
}

fn part_two_inner(input: &str) -> Result<u32> {
    let instructions = find_more_instructions(input)?;
    Ok(instructions.into_iter().map(|(l, r)| l * r).sum())
}

fn find_instructions(input: &str) -> Result<Vec<(u32, u32)>> {
    let re = Regex::new(r"mul\((\d{1,3}),(\d{1,3})\)")?;
    re.captures_iter(input)
        .map(|c| c.extract())
        .map(|(_, [ls, rs])| Ok((str::parse(ls)?, str::parse(rs)?)))
        .collect()
}

fn find_more_instructions(input: &str) -> Result<Vec<(u32, u32)>> {
    let re = Regex::new(r"do\(\)|don't\(\)|mul\((\d{1,3}),(\d{1,3})\)")?;
    let mut enabled = true;
    let mut instructions = Vec::new();
    for m in re.captures_iter(input) {
        let ms = m.get(0).unwrap();
        match ms.as_str() {
            "do()" => enabled = true,
            "don't()" => enabled = false,
            _ => {
                if enabled {
                    let ls = m.get(1).unwrap().as_str();
                    let rs = m.get(2).unwrap().as_str();
                    instructions.push((str::parse(ls)?, str::parse(rs)?));
                }
            }
        }
    }
    Ok(instructions)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str =
        r#"xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 161);
        assert_eq!(part_one().unwrap(), 184511516);
    }

    const TEST_INPUT_2: &str =
        r#"xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))"#;

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT_2).unwrap(), 48);
        assert_eq!(part_two().unwrap(), 90044227);
    }
}
