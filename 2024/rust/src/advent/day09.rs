use crate::utils::*;

use eyre::Result;

use std::collections::BTreeSet;
use std::fs;

use std::iter::repeat;

pub fn part_one() -> Result<u128> {
    let input_path = problem_input_path(9, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_one_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");
    Ok(result)
}

pub fn part_two() -> Result<u128> {
    let input_path = problem_input_path(9, Some(1));
    let content = fs::read_to_string(input_path)?;
    let start = std::time::Instant::now();
    let result = part_two_inner(&content)?;
    let elapsed = start.elapsed();
    println!("{result}");
    println!("Elapsed (inner): {elapsed:?}");

    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u128> {
    let disk = parse_disk_map(input);
    // print_disk(&disk);
    let disk = defragment(disk);
    // print_disk(&disk);
    Ok(checksum(disk))
}

fn part_two_inner(input: &str) -> Result<u128> {
    let disk = parse_disk_map_range(input);
    let disk = defragment_range(disk);
    Ok(checksum_range(disk))
}

fn parse_disk_map(input: &str) -> Vec<Option<u32>> {
    let disk_map: Vec<usize> = input.trim().chars().flat_map(|c| c.to_digit(10).map(|d| d as usize)).collect();
    let mut file_id: u32 = 0;
    let mut is_file = true;
    let mut disk = Vec::new();
    for n in disk_map {
        if is_file {
            disk.extend(repeat(Some(file_id)).take(n));
            file_id = file_id + 1;
        } else {
            disk.extend(repeat(None).take(n));
        }
        is_file = !is_file
    }
    disk
}

fn checksum(disk: Vec<Option<u32>>) -> u128 {
    disk.into_iter().enumerate().flat_map(|(i, e)| e.map(|d| d as u128*i as u128)).sum()
}

fn defragment(mut disk: Vec<Option<u32>>) -> Vec<Option<u32>> {
    let mut left_idx = 0;
    let mut right_idx = disk.len()-1;
    while left_idx < right_idx {
        // print_disk(&disk);
        if let Some(_) = disk[left_idx] {
            left_idx = left_idx + 1;
            continue;
        }
        if let Some(value) = disk[right_idx] {
            disk[left_idx] = Some(value);
            disk[right_idx] = None;
            left_idx = left_idx + 1;
        }
        right_idx = right_idx - 1;
    }
    disk
}

fn _print_disk(disk: &Vec<Option<u32>>) {
    let s: String = disk.iter().map(|d| match d {
        Some(v) => v.to_string(),
        None => ".".to_owned(),
    }).collect();
    println!("{s}");
}

fn parse_disk_map_range(input: &str) -> Vec<BlockRange> {
    let disk_map: Vec<usize> = input.trim().chars().flat_map(|c| c.to_digit(10).map(|d| d as usize)).collect();
    let mut file_id: u32 = 0;
    let mut is_file = true;
    let mut disk = Vec::new();
    for n in disk_map {
        if is_file {
            disk.push(BlockRange::File(file_id, n as u32));
            file_id = file_id + 1;
        } else {
            disk.push(BlockRange::Space(n as u32));
        }
        is_file = !is_file
    }
    disk
}

#[derive(Copy, Clone)]
enum BlockRange {
    File(u32, u32),
    Space(u32)
}

fn defragment_range(mut disk: Vec<BlockRange>) -> Vec<BlockRange> {
    let mut right_idx = disk.len() - 1;
    let mut seen = BTreeSet::new();
    while right_idx > 0 {
        match disk[right_idx] {
            BlockRange::Space(_) => {
                right_idx = right_idx - 1;
                continue;
            },
            BlockRange::File(id, size) => {
                if !seen.insert(id) {
                    right_idx = right_idx - 1;
                    continue;
                }
                for left_idx in 0..right_idx {
                    match disk[left_idx] {
                        BlockRange::File(_, _) => continue,
                        BlockRange::Space(space) => {
                            if size == space {
                                disk.swap(left_idx, right_idx);
                                break;
                            } else if size < space {
                                let diff = space - size;
                                disk[left_idx] = disk[right_idx];
                                disk[right_idx] = BlockRange::Space(size);
                                disk.insert(left_idx+1, BlockRange::Space(diff));
                                break;
                            }
                        },
                    }
                }
            }
        }
    }
    disk
}

fn checksum_range(disk: Vec<BlockRange>) -> u128 {
    let mut idx = 0;
    let mut sum = 0;
    for br in disk {
        match br {
            BlockRange::Space(space) => { idx += space; },
            BlockRange::File(id, size) => {
                sum += (idx..(idx+size)).map(|i| (i * id) as u128).sum::<u128>();
                idx += size;
            }
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"2333133121414131402"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 1928);
        assert_eq!(part_one().unwrap(), 6201130364722);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 2858);
        assert_eq!(part_two().unwrap(), 6221662795602);
    }
}
