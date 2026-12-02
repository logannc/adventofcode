use crate::utils::*;

use eyre::Result;

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;

use std::ops::{Add, Sub};

pub fn part_one() -> Result<u32> {
    let input_path = problem_input_path(10, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u32> {
    let input_path = problem_input_path(10, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");

    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u32> {
    let (grid, trailheads) = parse_grid(input);
    Ok(trailheads
        .into_iter()
        .map(|t| score_trailhead(t, &grid))
        .sum())
}

fn part_two_inner(input: &str) -> Result<u32> {
    let (grid, trailheads) = parse_grid(input);
    let mut cache = HashMap::new();
    Ok(trailheads
        .into_iter()
        .map(|t| rate_trailhead(t, &grid, &mut cache))
        .sum())
}

// (grid, trailheads)
fn parse_grid(input: &str) -> (Vec<Vec<u32>>, Vec<Point>) {
    let grid: Vec<Vec<u32>> = input
        .trim()
        .lines()
        .map(|line| line.chars().map(|c| c.to_digit(10).unwrap()).collect())
        .collect();
    let mut trailheads = Vec::new();
    for (y, row) in grid.iter().enumerate() {
        for (x, a) in row.iter().enumerate() {
            if 0 == *a {
                trailheads.push(Point(x as i32, y as i32));
            }
        }
    }
    (grid, trailheads)
}

fn score_trailhead(trailhead: Point, grid: &Vec<Vec<u32>>) -> u32 {
    let xmax = grid[0].len() - 1;
    let ymax = grid.len() - 1;
    let mut score = 0;
    let mut seen = HashSet::new();
    let mut frontier = VecDeque::new();
    frontier.push_back(trailhead);
    while !frontier.is_empty() {
        let next = frontier.pop_front().unwrap();
        if !seen.insert(next) {
            continue;
        }
        let elevation = grid[next.1 as usize][next.0 as usize];
        if 9 == elevation {
            score += 1;
            continue;
        }
        for n in next.neighbors() {
            if !seen.contains(&n)
                && 0 <= n.0
                && n.0 <= xmax as i32
                && 0 <= n.1
                && n.1 <= ymax as i32
            {
                let candidate_elevation = grid[n.1 as usize][n.0 as usize];
                if candidate_elevation.saturating_sub(elevation) == 1 {
                    frontier.push_back(n);
                }
            }
        }
    }
    score
}

fn rate_trailhead(trailhead: Point, grid: &Vec<Vec<u32>>, cache: &mut HashMap<Point, u32>) -> u32 {
    let elevation = grid[trailhead.1 as usize][trailhead.0 as usize];
    if 9 == elevation {
        return 1;
    }
    let xmax = grid[0].len() - 1;
    let ymax = grid.len() - 1;
    let mut score = 0;
    for n in trailhead.neighbors() {
        if 0 <= n.0 && n.0 <= xmax as i32 && 0 <= n.1 && n.1 <= ymax as i32 {
            let candidate_elevation = grid[n.1 as usize][n.0 as usize];
            if candidate_elevation.saturating_sub(elevation) == 1 {
                score += rate_trailhead(n, grid, cache);
            }
        }
    }
    cache.insert(trailhead, score);
    score
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
struct Point(i32, i32);

impl Point {
    fn neighbors(self) -> impl Iterator<Item = Point> {
        let neighbors = vec![Point(-1, 0), Point(1, 0), Point(0, 1), Point(0, -1)];
        neighbors.into_iter().map(move |d| d + self)
    }
}

impl Add<Point> for Point {
    type Output = Point;

    fn add(self, rhs: Point) -> Self::Output {
        Point(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Sub<Point> for Point {
    type Output = Point;

    fn sub(self, rhs: Point) -> Self::Output {
        Point(self.0 - rhs.0, self.1 - rhs.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
89010123
78121874
87430965
96549874
45678903
32019012
01329801
10456732
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 36);
        assert_eq!(part_one().unwrap(), 629);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 81);
        assert_eq!(part_two().unwrap(), 1242);
    }
}
