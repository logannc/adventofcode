use crate::utils::*;

use eyre::{Report, Result};
use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::ops::Add;
use std::str::FromStr;

pub fn part_one() -> Result<u32> {
    let input_path = problem_input_path(6, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u32> {
    let input_path = problem_input_path(6, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");

    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u32> {
    let mut grid: Grid = str::parse(input)?;
    grid.simulate_guard()?;
    Ok(grid.visited.len() as u32)
}

fn part_two_inner(input: &str) -> Result<u32> {
    let orig_grid: Grid = str::parse(input)?;
    let mut grid = orig_grid.clone();
    grid.simulate_guard()?;
    Ok(grid
        .visited
        .into_iter()
        .filter(|pos| {
            let mut new_grid = orig_grid.clone();
            let tile = new_grid.grid[pos.1 as usize][pos.0 as usize];
            match tile {
                Tile::Empty => {
                    new_grid.grid[pos.1 as usize][pos.0 as usize] = Tile::Obstruction;
                    new_grid.simulate_guard().is_err()
                }
                _ => false,
            }
        })
        .count() as u32)
}

#[derive(Clone, Copy, Hash, Eq, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn turn(self) -> Direction {
        match self {
            Direction::Up => Direction::Right,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
            Direction::Right => Direction::Down,
        }
    }
}

impl Add<(i32, i32)> for Direction {
    type Output = (i32, i32);

    fn add(self, rhs: Self::Output) -> Self::Output {
        match self {
            Self::Up => (rhs.0, rhs.1 - 1),
            Self::Down => (rhs.0, rhs.1 + 1),
            Self::Left => (rhs.0 - 1, rhs.1),
            Self::Right => (rhs.0 + 1, rhs.1),
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Tile {
    Empty,
    Obstruction,
    Guard,
}

impl From<Tile> for char {
    fn from(value: Tile) -> Self {
        match value {
            Tile::Empty => '.',
            Tile::Obstruction => '#',
            Tile::Guard => '^',
        }
    }
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Tile::Empty,
            '#' => Tile::Obstruction,
            '^' => Tile::Guard,
            _ => panic!("invalid input"),
        }
    }
}

#[derive(Clone)]
struct Grid {
    guard_position: (i32, i32),
    guard_direction: Direction,
    grid: Vec<Vec<Tile>>,
    visited: BTreeSet<(i32, i32)>,
    more_detail: HashSet<((i32, i32), Direction)>,
}

impl Grid {
    fn in_bounds(&self, pos: (i32, i32)) -> bool {
        pos.0 >= 0
            && pos.1 >= 0
            && pos.1 < self.grid.len() as i32
            && pos.0 < self.grid[0].len() as i32
    }
    // could add "recurse: bool" argument
    // when tile is empty, clone, modify, and recurse to test for cycles
    fn simulate_guard(&mut self) -> Result<()> {
        loop {
            // clone here tho so it hasn't added to the visted/more_detail lists yet
            self.visited.insert(self.guard_position);
            if !self
                .more_detail
                .insert((self.guard_position, self.guard_direction))
            {
                return Err(Report::msg("cycle"));
            }
            let next_position = self.guard_direction + self.guard_position;
            if !self.in_bounds(next_position) {
                break;
            }
            let next_tile = self.grid[next_position.1 as usize][next_position.0 as usize];
            match next_tile {
                Tile::Obstruction => {
                    self.guard_direction = self.guard_direction.turn();
                }
                _ => {
                    self.guard_position = next_position;
                }
            }
        }
        Ok(())
    }
}

impl FromStr for Grid {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let grid: Vec<Vec<Tile>> = s
            .trim()
            .lines()
            .map(|line| line.chars().map(From::from).collect())
            .collect();
        let mut guard_position = (0, 0);
        'outer: for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                let t = &grid[y][x];
                match t {
                    Tile::Guard => {
                        guard_position = (x as i32, y as i32);
                        break 'outer;
                    }
                    _ => {}
                }
            }
        }
        Ok(Grid {
            guard_position: guard_position,
            guard_direction: Direction::Up,
            grid: grid,
            visited: BTreeSet::new(),
            more_detail: HashSet::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
....#.....
.........#
..........
..#.......
.......#..
..........
.#..^.....
........#.
#.........
......#...
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 41);
        assert_eq!(part_one().unwrap(), 4967);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 6);
        assert_eq!(part_two().unwrap(), 1789);
    }
}
