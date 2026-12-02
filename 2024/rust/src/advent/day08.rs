use crate::utils::*;

use eyre::{Report, Result};
use itertools::Itertools;

use std::collections::BTreeMap;
use std::fs;

use std::ops::{Add, Mul, Neg, Sub};
use std::str::FromStr;

pub fn part_one() -> Result<u32> {
    let input_path = problem_input_path(8, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u32> {
    let input_path = problem_input_path(8, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");

    Ok(result)
}

// TODO: all of this code is very much...not great.
// we can add a filtering function (or not produce out of bounds)
// im not sure the antinode calculations are sound for all input (am i just getting lucky about my iterator order and combination order?)
// I'm sure this could be made much faster

fn part_one_inner(input: &str) -> Result<u32> {
    let antennas: Antennas = str::parse(input)?;
    let unique: Vec<Point> = antennas
        .find_antinodes()
        .into_iter()
        .map(|(_, p)| p)
        .filter(|p| p.0 <= antennas.bounds.0 && p.1 <= antennas.bounds.1 && p.0 >= 0 && p.1 >= 0)
        .unique()
        .collect();
    // let xmax = antennas.bounds.0;
    // let ymax = antennas.bounds.1;
    // let default_row = vec!['.'; (xmax + 1) as usize];
    // let mut grid = vec![default_row; (ymax + 1) as usize];
    // for p in unique.iter() {
    //     grid[p.1 as usize][p.0 as usize] = '#';
    // }
    // for row in grid.into_iter() {
    //     let s: String = row.into_iter().collect();
    //     println!("{s}");
    // }
    Ok(unique.len() as u32)
}

fn part_two_inner(input: &str) -> Result<u32> {
    let antennas: Antennas = str::parse(input)?;
    let unique: Vec<Point> = antennas
        .find_more_antinodes()
        .into_iter()
        .map(|(_, p)| p)
        .filter(|p| p.0 <= antennas.bounds.0 && p.1 <= antennas.bounds.1 && p.0 >= 0 && p.1 >= 0)
        .unique()
        .collect();
    // let xmax = antennas.bounds.0;
    // let ymax = antennas.bounds.1;
    // let default_row = vec!['.'; (xmax + 1) as usize];
    // let mut grid = vec![default_row; (ymax + 1) as usize];
    // for p in unique.iter() {
    //     grid[p.1 as usize][p.0 as usize] = '#';
    // }
    // for row in grid.into_iter() {
    //     let s: String = row.into_iter().collect();
    //     println!("{s}");
    // }
    Ok(unique.len() as u32)
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
struct Point(i32, i32);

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

impl Neg for Point {
    type Output = Point;

    fn neg(self) -> Self::Output {
        Point(-self.0, -self.1)
    }
}

impl Mul<i32> for Point {
    type Output = Point;

    fn mul(self, rhs: i32) -> Self::Output {
        Point(rhs * self.0, rhs * self.1)
    }
}

#[derive(Debug)]
struct Antennas {
    frequency_map: BTreeMap<char, Vec<Point>>,
    bounds: (i32, i32),
}

impl Antennas {
    fn find_antinodes(&self) -> Vec<(char, Point)> {
        let mut antinodes = Vec::new();
        for (freq, antennas) in self.frequency_map.iter() {
            let subset: Vec<(char, Point)> = antennas
                .iter()
                .cloned()
                .combinations(2)
                .flat_map(|pair| {
                    let [left, right] = pair.try_into().unwrap();
                    let diff = left - right;
                    vec![left + diff, left + (-diff * 2)]
                })
                .map(|point| (*freq, point))
                .collect();
            antinodes.extend(subset);
        }
        antinodes
    }
    fn find_more_antinodes(&self) -> Vec<(char, Point)> {
        let mut antinodes = Vec::new();
        for (freq, antennas) in self.frequency_map.iter() {
            let subset: Vec<(char, Point)> = antennas
                .iter()
                .cloned()
                .combinations(2)
                .flat_map(|pair| {
                    let [left, right] = pair.try_into().unwrap();
                    let diff = left - right;
                    let mut starting = vec![left, right];
                    for s in 1..50 { // ehhh if 2 nodes are next to each other for diff 1, the grid is only 50x50
                        starting.push(left + (diff * s));
                        starting.push(left + (-diff * s));
                        starting.push(right + (diff * s));
                        starting.push(right + (-diff * s));
                    }
                    starting
                })
                .map(|point| (*freq, point))
                .collect();
            antinodes.extend(subset);
        }
        antinodes
    }
}

impl FromStr for Antennas {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut ymax = 0;
        let mut xmax = 0;
        let mut antennas: Vec<(char, Point)> = Vec::new();
        for (y, line) in s.trim().lines().enumerate() {
            if y > ymax {
                ymax = y;
            }
            for (x, c) in line.chars().enumerate() {
                if x > xmax {
                    xmax = x;
                }
                let p = match c {
                    '.' => None,
                    _ => Some(Point(x as i32, y as i32)),
                };
                if let Some(p) = p {
                    antennas.push((c, p));
                }
            }
        }
        let mut frequency_map: BTreeMap<char, Vec<Point>> = BTreeMap::new();
        for (freq, p) in antennas.into_iter() {
            frequency_map.entry(freq).or_default().push(p);
        }
        Ok(Antennas {
            frequency_map,
            bounds: (xmax as i32, ymax as i32),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
............
........0...
.....0......
.......0....
....0.......
......A.....
............
............
........A...
.........A..
............
............
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 14);
        assert_eq!(part_one().unwrap(), 285);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 34);
        assert_eq!(part_two().unwrap(), 944);
    }
}
