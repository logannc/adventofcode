use crate::utils::*;

use eyre::Result;
use partitions::PartitionVec;

use std::collections::HashSet;
use std::fs;
use std::ops::{Add, Sub};

pub fn part_one() -> Result<u32> {
    let input_path = problem_input_path(12, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u32> {
    let input_path = problem_input_path(12, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");

    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u32> {
    let grid = parse_grid(input);
    let regions = find_regions(&grid);
    Ok(regions
        .all_sets()
        .map(|r| {
            let points: HashSet<Point> = r.map(|(_, p)| p.clone()).collect();
            points.len() * region_perimeter(points)
        })
        .sum::<usize>() as u32)
}

fn part_two_inner(input: &str) -> Result<u32> {
    let grid = parse_grid(input);
    let regions = find_regions(&grid);
    Ok(regions
        .all_sets()
        .map(|r| {
            let points: HashSet<Point> = r.map(|(_, p)| p.clone()).collect();
            points.len() * region_sides(points)
        })
        .sum::<usize>() as u32)
}

fn parse_grid(input: &str) -> Vec<Vec<char>> {
    input
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn find_regions(grid: &Vec<Vec<char>>) -> PartitionVec<Point> {
    let row_count = grid.len();
    let row_length = grid[0].len();
    let mut regions = PartitionVec::with_capacity(row_count * row_length);
    for y in 0..row_count {
        for x in 0..row_length {
            let p = Point(x as i32, y as i32);
            regions.insert(p.idx(row_length), p);
        }
    }
    for (y, row) in grid.iter().enumerate() {
        for (x, plant_type) in row.iter().enumerate() {
            let p = Point(x as i32, y as i32);
            for n in p.neighbors() {
                if 0 <= n.0 && 0 <= n.1 && n.0 < row_length as i32 && n.1 < row_count as i32 {
                    let n_type = grid[n.1 as usize][n.0 as usize];
                    if *plant_type == n_type {
                        regions.union(p.idx(row_length), n.idx(row_length));
                    }
                }
            }
        }
    }
    regions
}

fn region_perimeter(region: HashSet<Point>) -> usize {
    region
        .iter()
        .flat_map(|p| p.neighbors().filter(|n| !region.contains(n)))
        .count()
}

fn region_sides(region: HashSet<Point>) -> usize {
    let exterior_corners = region
        .iter()
        .flat_map(|p| {
            p.corner_neighbors()
                .filter(|(l, r)| !region.contains(l) && !region.contains(r))
        })
        .count();
    let concave_corners = region
        .iter()
        .flat_map(|p| {
            p.concave_neighbors()
                .filter(|(l, r, m)| !region.contains(m) && region.contains(l) && region.contains(r))
        })
        .count();
    exterior_corners + concave_corners
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
struct Point(i32, i32);

impl Point {
    fn neighbors(self) -> impl Iterator<Item = Point> {
        let neighbors = vec![Point(-1, 0), Point(1, 0), Point(0, 1), Point(0, -1)];
        neighbors.into_iter().map(move |d| d + self)
    }
    fn corner_neighbors(self) -> impl Iterator<Item = (Point, Point)> {
        let corner_neighbors = vec![
            (Point(-1, 0), Point(0, -1)), // top left
            (Point(0, -1), Point(1, 0)),  // top right
            (Point(1, 0), Point(0, 1)),   // bottom right
            (Point(0, 1), Point(-1, 0)),  // bottom left
        ];
        corner_neighbors
            .into_iter()
            .map(move |(l, r)| (l + self, r + self))
    }
    fn concave_neighbors(self) -> impl Iterator<Item = (Point, Point, Point)> {
        let corner_neighbors = vec![
            (Point(-1, 0), Point(0, -1)), // top left
            (Point(0, -1), Point(1, 0)),  // top right
            (Point(1, 0), Point(0, 1)),   // bottom right
            (Point(0, 1), Point(-1, 0)),  // bottom left
        ];
        let concave_neighbors = corner_neighbors.into_iter().map(|(l, r)| (l, r, l + r));
        concave_neighbors
            .into_iter()
            .map(move |(l, r, m)| (l + self, r + self, m + self))
    }
    fn idx(self, row_length: usize) -> usize {
        row_length * self.1 as usize + self.0 as usize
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
RRRRIICCFF
RRRRIICCCF
VVRRRCCFFF
VVRCCCJFFF
VVVVCJJCFE
VVIVCCJJEE
VVIIICJJEE
MIIIIIJJEE
MIIISIJEEE
MMMISSJEEE
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 1930);
        assert_eq!(part_one().unwrap(), 1400386);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 1206);
        assert_eq!(part_two().unwrap(), 851994);
    }
}
