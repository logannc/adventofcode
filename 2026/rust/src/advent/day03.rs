use crate::utils::*;

use eyre::{Report, Result};
use itertools::Itertools;
use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};
use std::collections::HashSet;
use std::fs;
use std::ops::RangeInclusive;
use std::str::FromStr;

pub fn part_one() -> Result<u64> {
    let input_path = problem_input_path(3, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u64> {
    let input_path = problem_input_path(3, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u64> {
    let grid: Result<Grid, _> = str::parse(input);
    let grid = grid?;
    let mut square_count = 0;
    for (i, top_left) in grid.trees.iter().enumerate() {
        for top_right in grid.trees.iter().skip(i+1) {
            if top_right.0 > top_left.0 && top_right.1 == top_left.1 {
                // it is right and same height or lower
                let slope = *top_right - *top_left; // (top_right.0 - top_left.0, top_right.1 - top_left.1);
                let invert_slope = Point(-slope.1, slope.0);
                let top_left_p: Point = (*top_left).into();
                let top_right_p: Point = (*top_right).into();
                let bottom_left_p = top_left_p + invert_slope; // (top_left.0 - slope.1, top_left.1 + slope.0);
                let bottom_right_p = top_right_p + invert_slope; // (top_right.0 - slope.1, top_right.1 + slope.0);
                let bottom_left: Result<GridPoint, _> = bottom_left_p.try_into();
                let bottom_right: Result<GridPoint, _> = bottom_right_p.try_into();
                if let Ok(bottom_left) = bottom_left
                    && let Ok(bottom_right) = bottom_right
                {
                    if grid.tree_set.contains(&bottom_left) && grid.tree_set.contains(&bottom_right)
                    {
                        // dbg!(top_left, top_right, bottom_left, bottom_right);
                        square_count += 1;
                    }
                }
            }
        }
    }
    Ok(square_count)
}

fn part_two_inner(input: &str) -> Result<u64> {
    let grid: Result<Grid, _> = str::parse(input);
    let grid = grid?;
    let square_count = grid
        .trees
        .par_iter()
        .enumerate()
        .map(|(i, top_left)| {
            grid.trees
                .iter()
                .skip(i+1)
                .flat_map(|top_right| {
                    if top_right.0 > top_left.0 && top_right.1 >= top_left.1 {
                        // it is right and same height or lower
                        let slope = *top_right - *top_left; // (top_right.0 - top_left.0, top_right.1 - top_left.1);
                        let invert_slope = Point(-slope.1, slope.0);
                        let top_left_p: Point = (*top_left).into();
                        let top_right_p: Point = (*top_right).into();
                        let bottom_left_p = top_left_p + invert_slope; // (top_left.0 - slope.1, top_left.1 + slope.0);
                        let bottom_right_p = top_right_p + invert_slope; // (top_right.0 - slope.1, top_right.1 + slope.0);
                        let bottom_left: Result<GridPoint, _> = bottom_left_p.try_into();
                        let bottom_right: Result<GridPoint, _> = bottom_right_p.try_into();
                        if let Ok(bottom_left) = bottom_left
                            && let Ok(bottom_right) = bottom_right
                        {
                            if grid.tree_set.contains(&bottom_left)
                                && grid.tree_set.contains(&bottom_right)
                            {
                                // dbg!(top_left, top_right, bottom_left, bottom_right);
                                return Some(1);
                            }
                        }
                    }
                    None
                })
                .sum::<u64>()
        })
        .sum();

    // original iteration
    // for (i, top_left) in grid.trees.iter().enumerate() {
    //     for top_right in grid.trees.iter().skip(i) {
    //         if top_right.0 > top_left.0 && top_right.1 >= top_left.1 {
    //             // it is right and same height or lower
    //             let slope = *top_right - *top_left; // (top_right.0 - top_left.0, top_right.1 - top_left.1);
    //             let invert_slope = Point(-slope.1, slope.0);
    //             let top_left_p: Point = (*top_left).into();
    //             let top_right_p: Point = (*top_right).into();
    //             let bottom_left_p = top_left_p + invert_slope; // (top_left.0 - slope.1, top_left.1 + slope.0);
    //             let bottom_right_p = top_right_p + invert_slope; // (top_right.0 - slope.1, top_right.1 + slope.0);
    //             let bottom_left: Result<GridPoint, _> = bottom_left_p.try_into();
    //             let bottom_right: Result<GridPoint, _> = bottom_right_p.try_into();
    //             if let Ok(bottom_left) = bottom_left
    //                 && let Ok(bottom_right) = bottom_right
    //             {
    //                 if grid.tree_set.contains(&bottom_left) && grid.tree_set.contains(&bottom_right)
    //                 {
    //                     // dbg!(top_left, top_right, bottom_left, bottom_right);
    //                     square_count += 1;
    //                 }
    //             }
    //         }
    //     }
    // }
    Ok(square_count)
}

// I really ought to standardize my point stuff
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Point(i32, i32);

impl std::ops::Sub for Point {
    type Output = Point;

    fn sub(self, rhs: Self) -> Self::Output {
        Point(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl std::ops::Add for Point {
    type Output = Point;

    fn add(self, rhs: Self) -> Self::Output {
        Point(self.0 + rhs.0, self.1 + rhs.1)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct GridPoint(u32, u32);

impl std::ops::Sub for GridPoint {
    type Output = Point;

    fn sub(self, rhs: Self) -> Self::Output {
        let p: Point = self.into();
        p - rhs.into()
    }
}

impl std::ops::Add for GridPoint {
    type Output = Point;

    fn add(self, rhs: Self) -> Self::Output {
        let p: Point = self.into();
        p + rhs.into()
    }
}

impl From<GridPoint> for Point {
    fn from(value: GridPoint) -> Self {
        Self(value.0 as i32, value.1 as i32)
    }
}

impl TryFrom<Point> for GridPoint {
    type Error = ();

    fn try_from(value: Point) -> std::prelude::v1::Result<Self, Self::Error> {
        if value.0 >= 0 && value.1 >= 0 {
            Ok(Self(value.0 as u32, value.1 as u32))
        } else {
            Err(())
        }
    }
}

struct Grid {
    trees: Vec<GridPoint>,
    tree_set: HashSet<GridPoint>,
}

impl FromStr for Grid {
    type Err = Report;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let trees: Vec<GridPoint> = s
            .trim()
            .lines()
            .enumerate()
            .flat_map(|(y, l)| {
                l.char_indices()
                    .map(move |(x, c)| (c, GridPoint(x as u32, y as u32)))
            })
            .filter(|(c, _)| *c == '#')
            .map(|(_, gp)| gp)
            .collect();
        let mut tree_set: HashSet<GridPoint> = HashSet::with_capacity(trees.len());
        for tree in trees.iter() {
            tree_set.insert(*tree);
        }
        Ok(Grid { trees, tree_set })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT1: &str = r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#;

    const TEST_INPUT2_1: &str = r#"
#...#
.....
..#.#
.....
#.#.#
"#;

    const TEST_INPUT2_2: &str = r#"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"#;

    const TEST_INPUT5: &str = r#"
#.#.#
.....
#.#.#
.....
#.#.#
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT1).unwrap(), 1);
        assert_eq!(part_one_inner(TEST_INPUT2_1).unwrap(), 2);
        assert_eq!(part_one_inner(TEST_INPUT2_2).unwrap(), 2);
        assert_eq!(part_one_inner(TEST_INPUT5).unwrap(), 5);
        assert_eq!(part_one().unwrap(), 392);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT1).unwrap(), 5);
        assert_eq!(part_two().unwrap(), 1976);
    }
}
