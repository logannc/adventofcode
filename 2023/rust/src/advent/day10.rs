use crate::utils::*;
use eyre::{Report, Result};
use itertools::Itertools;
use std::{fmt::Display, fs, str::FromStr, collections::{BTreeMap, BTreeSet, HashMap}};

pub fn part_one() -> Result<u32> {
    let input_path = problem_input_path(10, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_one_inner(&content)?;
    println!("{result}");
    Ok(result)
}

pub fn part_two() -> Result<usize> {
    let input_path = problem_input_path(10, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_two_inner(&content)?;
    println!("{result}");
    Ok(result)
}

// redo with a grid of cells with some utility functions
// do part 2 by expanding grid and doing a flood fill algo
// counting only original spots (r%2==0, c%2==0) for top left from expansion
struct Grid {
    cells: HashMap<(isize, isize), Cell>
}

// redo as bool connections maybe idk
struct Cell {
    connections: Vec<Direction>,
}

#[derive(PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right
}

fn char_to_connections(c: char) -> Vec<Direction> {
    match c {
        '|' => vec![Direction::Up, Direction::Down],
        '-' => vec![Direction::Left, Direction::Right],
        'L' => vec![Direction::Up, Direction::Right],
        'J' => vec![Direction::Up, Direction::Left],
        '7' => vec![Direction::Down, Direction::Left],
        'F' => vec![Direction::Down, Direction::Right],
        '.' => vec![],
        _ => panic!("unknown char {}", c),
    }
}

impl From<Direction> for (isize, isize) {
    fn from(value: Direction) -> Self {
        match value {
            Direction::Up => (-1, 0),
            Direction::Down => (1, 0),
            Direction::Left => (0, -1),
            Direction::Right => (0, 1),
        }
    }
}

fn neighbors(point: (isize, isize)) -> impl Iterator<Item = (isize, isize)> {
    let directions: Vec<(isize, isize)> = vec![
        (-1, 0),
        (1, 0),
        (0, -1),
        (0, 1),
    ];

    let points: Vec<(isize, isize)> = directions
        .into_iter()
        .map(|d| (point.0 + d.0, point.1 + d.1))
        .collect();
    points.into_iter()
}

fn find_start(grid: &Vec<Vec<char>>) -> (isize, isize) {
    for (row_idx, row) in grid.iter().enumerate() {
        for (col_idx, col) in row.iter().enumerate() {
            if *col == 'S' {
                return (row_idx as isize, col_idx as isize);
            }
        }
    };
    panic!("unable to find start");
}

fn part_one_inner(input: &str) -> Result<u32> {
    let lines = input.trim().lines().peekable();
    let grid: Vec<Vec<char>> = lines.map(|line| line.chars().collect()).collect();
    let height = grid.len();
    let width = grid.first().unwrap().len();
    let (row, col) = find_start(&grid);
    let mut cursors = Vec::new();
    let mut seen: BTreeMap<(isize, isize), u32> = BTreeMap::new();
    seen.insert((row, col), 0);
    if char_to_connections(grid[(row-1) as usize][col as usize]).contains(&Direction::Down) {
        cursors.push((row-1, col));
        seen.insert((row-1, col), 1);
    }
    if char_to_connections(grid[(row+1) as usize][col as usize]).contains(&Direction::Up) {
        cursors.push((row+1, col));
        seen.insert((row+1, col), 1);
    }
    if char_to_connections(grid[row as usize][(col-1) as usize]).contains(&Direction::Right) {
        cursors.push((row, col-1));
        seen.insert((row, col-1), 1);
    }
    if char_to_connections(grid[row as usize][(col+1) as usize]).contains(&Direction::Left) {
        cursors.push((row, col+1));
        seen.insert((row, col+1), 1);
    }
    while !cursors.is_empty() {
        let mut next = Vec::new();
        for (row, col) in cursors.iter().copied() {
            for neighbor in char_to_connections(grid[row as usize][col as usize]) {
                let c: (isize, isize) = neighbor.into();
                let n = (row + c.0, col + c.1);
                if !seen.contains_key(&n) {
                    next.push(n);
                    seen.insert(n, seen.get(&(row, col)).unwrap() + 1);
                }
            }
        }
        cursors = next;
    }
    seen.values().copied().max().ok_or(Report::msg("no max found"))
}

fn part_two_inner(input: &str) -> Result<usize> {
    let grid: Vec<Vec<char>> = input.trim().lines().map(|line| line.chars().collect()).collect();
    let height = grid.len();
    let width = grid.first().unwrap().len();
    let mut cursors = Vec::new();
    let mut seen: BTreeMap<(isize, isize), u32> = BTreeMap::new();
    let (row, col) = find_start(&grid);
    seen.insert((row, col), 0);
    if char_to_connections(grid[(row-1) as usize][col as usize]).contains(&Direction::Down) {
        cursors.push((row-1, col));
        seen.insert((row-1, col), 1);
    }
    if char_to_connections(grid[(row+1) as usize][col as usize]).contains(&Direction::Up) {
        cursors.push((row+1, col));
        seen.insert((row+1, col), 1);
    }
    if char_to_connections(grid[row as usize][(col-1) as usize]).contains(&Direction::Right) {
        cursors.push((row, col-1));
        seen.insert((row, col-1), 1);
    }
    if char_to_connections(grid[row as usize][(col+1) as usize]).contains(&Direction::Left) {
        cursors.push((row, col+1));
        seen.insert((row, col+1), 1);
    }
    while !cursors.is_empty() {
        let mut next = Vec::new();
        for (row, col) in cursors.iter().copied() {
            for neighbor in char_to_connections(grid[row as usize][col as usize]) {
                let c: (isize, isize) = neighbor.into();
                let n = (row + c.0, col + c.1);
                if !seen.contains_key(&n) {
                    next.push(n);
                    seen.insert(n, seen.get(&(row, col)).unwrap() + 1);
                }
            }
        }
        cursors = next;
    }
    let mut interior = BTreeSet::new();
    for row_idx in 0..height {
        for col_idx in 0..width {
            if seen.contains_key(&(row_idx as isize, col_idx as isize)) {
                continue;
            }
            let left_init = if seen.contains_key(&(row_idx as isize, 0)) {
                (true, 1)
            } else {
                (false, 0)
            };
            let right_init = if seen.contains_key(&(row_idx as isize, (col_idx+1) as isize)) {
                (true, 1)
            } else {
                (false, 0)
            };
            let (_, left_parity) = (0..col_idx).fold(left_init, |(inwall, wallcount), c| {
                let contained = seen.contains_key(&(row_idx as isize, c as isize));
                (contained, if !inwall && contained { wallcount + 1 } else { wallcount })
            });
            let (_, right_parity) = (col_idx+1..width).fold(right_init, |(inwall, wallcount), c| {
                let contained = seen.contains_key(&(row_idx as isize, c as isize));
                (contained, if !inwall && contained { wallcount + 1 } else { wallcount })
            });
            // let left_parity = (0..col_idx).filter(|&c| seen.contains_key(&(row_idx as isize, c as isize))).count() % 2;
            // let right_parity = (col_idx+1..width).filter(|&c| seen.contains_key(&(row_idx as isize, c as isize))).count() % 2;
            if left_parity % 2 == 1 && right_parity % 2 == 1 {
                interior.insert((row_idx, col_idx));
            }
        }
    }
    Ok(dbg!(interior).len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
...F7.
..FJ|.
.SJ.L7
.|F--J
.LJ...
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 8);
        assert_eq!(part_one().unwrap(), 6682);
    }

    const TEST_INPUT_2: &str = r#"
...........
.S-------7.
.|F-----7|.
.||.....||.
.||.....||.
.|L-7.F-J|.
.|..|.|..|.
.L--J.L--J.
...........
"#;

    const TEST_INPUT_3: &str = r#"
.F----7F7F7F7F-7....
.|F--7||||||||FJ....
.||.FJ||||||||L7....
FJL7L7LJLJ||LJ.L-7..
L--J.L7...LJS7F-7L7.
....F-J..F7FJ|L7L7L7
....L7.F7||L7|.L7L7|
.....|FJLJ|FJ|F7|.LJ
....FJL-7.||.||||...
....L---J.LJ.LJLJ...
"#;

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT_2).unwrap(), 4);
        // assert_eq!(part_two_inner(TEST_INPUT_3).unwrap(), 8);
        // assert_eq!(part_two().unwrap(), 0);
    }
}
