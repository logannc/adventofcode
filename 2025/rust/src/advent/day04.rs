use crate::utils::*;

use eyre::{Report, Result};
use std::fs;
use std::str::FromStr;

pub fn part_one() -> Result<u64> {
    let input_path = problem_input_path(4, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u64> {
    let input_path = problem_input_path(4, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u64> {
    let rollgrid: RollGrid = str::parse(input)?;
    Ok(rollgrid.accessible_rolls().len() as u64)
}

fn part_two_inner(input: &str) -> Result<u64> {
    let mut rollgrid: RollGrid = str::parse(input)?;
    let mut accessible_rolls = rollgrid.accessible_rolls();
    let mut removed = 0;
    while !accessible_rolls.is_empty() {
        for (x, y) in accessible_rolls {
            rollgrid.remove(x, y);
            removed += 1;
        }
        accessible_rolls = rollgrid.accessible_rolls();
    }
    Ok(removed)
}

#[derive(Debug)]
struct RollGrid {
    grid: Vec<Vec<bool>>
}

impl FromStr for RollGrid {
    type Err = Report;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let rows: Vec<&str> = s.trim().lines().collect();
        let grid: Vec<Vec<bool>> = rows.into_iter().map(|r| r.chars().map(|c| c == '@').collect()).collect();
        Ok(RollGrid { grid })
    }
}

impl RollGrid {
    fn remove(&mut self, x: usize, y: usize) {
        self.grid[y][x] = false
    }
    fn accessible(&self, x: usize, y: usize) -> bool {
        self.neighbors(x, y).filter(|(nx, ny)| self.grid[*ny][*nx]).count() < 4
    }
    fn accessible_rolls(&self) -> Vec<(usize, usize)> {
        let y_max = self.grid.len();
        let x_max = self.grid[0].len();
        let rolls: Vec<(usize, usize)> = (0..y_max)
            .flat_map(|y| (0..x_max).map(move |x| (x, y)))
            .filter(|(x, y)| self.grid[*y][*x] &&  self.accessible(*x, *y)).collect();
        rolls
    }
    fn neighbors(&self, x: usize, y: usize) -> impl Iterator<Item=(usize, usize)> {
        let neighbors: Vec<(isize, isize)> = vec![
            (1, 0),
            (0, 1),
            (1, 1),
            (-1, 0),
            (0, -1),
            (-1, -1),
            (1, -1),
            (-1, 1),
        ];
        let y_max = self.grid.len();
        let x_max = self.grid[0].len();
        neighbors
            .into_iter()
            .map(move |(nx, ny)| (nx + x as isize, ny + y as isize))
            .filter(|(nx, ny)| *nx >= 0 && *ny >= 0)
            .filter(move |(nx, ny)| (*ny as usize) < y_max && (*nx as usize) < x_max)
            .map(|(nx, ny)| (nx as usize, ny as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 13);
        assert_eq!(part_one().unwrap(), 1549);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 43);
        assert_eq!(part_two().unwrap(), 8887);
    }
}
