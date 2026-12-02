use crate::utils::*;

use eyre::Result;
use std::fs;

pub fn part_one() -> Result<u32> {
    let input_path = problem_input_path(2, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u32> {
    let input_path = problem_input_path(2, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u32> {
    let reports = parse_reports(input)?;
    Ok(reports.into_iter().filter(evaluate_report).count() as u32)
}

fn part_two_inner(input: &str) -> Result<u32> {
    let reports = parse_reports(input)?;
    Ok(reports
        .into_iter()
        .filter(|report| evaluate_report(report) || dampen_problems(report))
        .count() as u32)
}

fn parse_reports(input: &str) -> Result<Vec<Vec<u32>>> {
    input
        .trim()
        .lines()
        .map(|line| {
            let levels: Result<Vec<u32>, _> =
                line.split_ascii_whitespace().map(str::parse).collect();
            Ok(levels?)
        })
        .collect()
}

// safe = true
fn evaluate_report(report: &Vec<u32>) -> bool {
    let ascending = report[0] < report[1];
    for v in report.windows(2) {
        let left = v[0];
        let right = v[1];
        let diff = left.abs_diff(right);
        let safe_diff = diff > 0 && diff < 4;
        let safe_ascending = ascending && left < right;
        let safe_descending = !ascending && left > right;
        let safe = safe_diff && (safe_ascending || safe_descending);
        if !safe {
            return false;
        }
    }
    true
}

fn dampen_problems(report: &Vec<u32>) -> bool {
    (0..report.len()).into_iter().any(|i| {
        let mut report_clone = report.clone();
        report_clone.remove(i);
        evaluate_report(&report_clone)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
7 6 4 2 1
1 2 7 8 9
9 7 6 2 1
1 3 2 4 5
8 6 4 4 1
1 3 6 7 9
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 2);
        assert_eq!(part_one().unwrap(), 220);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 4);
        assert_eq!(part_two().unwrap(), 296);
    }
}
