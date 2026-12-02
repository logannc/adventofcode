use crate::utils::*;

use eyre::Result;
use std::{collections::BTreeSet, fs};

pub fn part_one() -> Result<u32> {
    let input_path = problem_input_path(4, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u32> {
    let input_path = problem_input_path(4, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");

    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u32> {
    let mut xmas_count: usize = 0;
    let mut grid = get_grid(input);
    for _ in 0..4 {
        xmas_count += grid
            .iter()
            .map(|row| {
                row.windows(4)
                    .filter(|el| {
                        let substring: String = el.iter().collect();
                        substring == "XMAS"
                    })
                    .count()
            })
            .sum::<usize>();
        xmas_count += right_down_diagonals(&grid)
            .into_iter()
            .filter(|el| el == "XMAS")
            .count();
        grid = rotate(grid)
    }
    Ok(xmas_count as u32)
}

fn part_two_inner(input: &str) -> Result<u32> {
    let mut xmas_count: usize = 0;
    let grid = get_grid(input);
    let row_length = grid[0].len();
    let column_length = grid.len();
    for y in 1..column_length - 1 {
        for x in 1..row_length - 1 {
            let c = grid[y][x];
            if 'A' == c {
                let top_left = grid[y - 1][x - 1];
                let top_right = grid[y - 1][x + 1];
                let bottom_left = grid[y + 1][x - 1];
                let bottom_right = grid[y + 1][x + 1];
                let forward = BTreeSet::from([top_left, bottom_right]);
                let backward = BTreeSet::from([top_right, bottom_left]);
                if forward.contains(&'M')
                    && forward.contains(&'S')
                    && backward.contains(&'M')
                    && backward.contains(&'S')
                {
                    xmas_count += 1;
                }
            }
        }
    }
    Ok(xmas_count as u32)
}

fn get_grid(input: &str) -> Vec<Vec<char>> {
    input
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn rotate(grid: Vec<Vec<char>>) -> Vec<Vec<char>> {
    let row_length = grid[0].len();
    let column_length = grid.len();
    let mut rotated = vec![vec![' '; column_length]; row_length];
    for (y, row) in grid.into_iter().enumerate() {
        for (x, c) in row.into_iter().enumerate() {
            rotated[x][column_length - y - 1] = c;
        }
    }
    rotated
}

fn right_down_diagonals(grid: &Vec<Vec<char>>) -> Vec<String> {
    let column_length = grid.len();
    let row_length = grid[0].len();
    (0..=column_length - 4)
        .flat_map(|ri| {
            (0..=row_length - 4).map(move |ci| {
                (0..4)
                    .zip(0..4)
                    .map(|(dy, dx)| grid[ri + dy][ci + dx])
                    .collect()
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
MMMSXXMASM
MSAMXMSMSA
AMXSXMAAMM
MSAMASMSMX
XMASAMXAMM
XXAMMXXAMA
SMSMSASXSS
SAXAMASAAA
MAMMMXMMMM
MXMXAXMASX
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 18);
        assert_eq!(part_one().unwrap(), 2599);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 9);
        assert_eq!(part_two().unwrap(), 1948);
    }
}
