use crate::utils::*;
use eyre::{ContextCompat, Report, Result};
use rangemap::{RangeMap, RangeSet};
use std::{fs, str::FromStr};

pub fn part_one() -> Result<usize> {
    let input_path = problem_input_path(5, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_one_inner(&content)?;
    println!("{result}");
    Ok(result)
}

pub fn part_two() -> Result<usize> {
    let input_path = problem_input_path(5, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_two_inner(&content)?;
    println!("{result}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<usize> {
    let almanac: SeedAlmanac = str::parse(input)?;
    let mut locations = vec![];
    for seed in almanac.seeds {
        let mut value = seed;
        for map in almanac.maps.iter() {
            if let Some((src, dst)) = map.get_key_value(&value) {
                value = dst + value - src.start
            }
        }
        locations.push(value);
    }
    locations.into_iter().min().wrap_err("could not find min")
}

fn part_two_inner(input: &str) -> Result<usize> {
    let almanac: SeedAlmanac = str::parse(input)?;
    let mut locations = RangeSet::new();
    for chunk in almanac.seeds.chunks(2) {
        let [start, len] = chunk.try_into()?;
        let mut ranges = vec![start..start + len];
        for map in almanac.maps.iter() {
            let mut next = RangeSet::new();
            for range in ranges.iter() {
                for (overlapping, dst) in map.overlapping(range) {
                    let start = usize::max(range.start, overlapping.start);
                    let end = usize::min(range.end, overlapping.end);
                    let len = end - start;
                    let destination_range_start = dst + start - overlapping.start;
                    next.insert(destination_range_start..destination_range_start + len);
                }
                for gap in map.gaps(range) {
                    next.insert(gap);
                }
            }
            ranges = next.into_iter().collect();
        }
        for r in ranges.into_iter() {
            locations.insert(r);
        }
    }
    Ok(locations.iter().next().unwrap().start)
    // locations
    //     .iter()
    //     .map(|r| r.start)
    //     .min()
    //     .wrap_err("could not find min")
}

struct SeedAlmanac {
    seeds: Vec<usize>,
    maps: Vec<RangeMap<usize, usize>>,
}

impl FromStr for SeedAlmanac {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut sections = s.trim().split("\n\n");
        let seed_line = sections.next().unwrap();
        let (_, seeds) = seed_line
            .split_once(':')
            .wrap_err("could not find : delimiter")?;
        let seeds: Result<Vec<usize>, _> = seeds
            .trim()
            .split_ascii_whitespace()
            .map(str::parse)
            .collect();
        let seeds = seeds?;
        let mut maps: Vec<RangeMap<usize, usize>> = vec![];
        for section in sections {
            let mut map = RangeMap::new();
            for line in section.lines().skip(1) {
                let row: Result<Vec<usize>, _> =
                    line.split_ascii_whitespace().map(str::parse).collect();
                let [dst, src, len]: [usize; 3] = row?
                    .try_into()
                    .map_err(|_| Report::msg("unable to turn into 3-array"))?;
                map.insert(src..src + len, dst);
            }
            maps.push(map);
        }
        Ok(SeedAlmanac { seeds, maps })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
seeds: 79 14 55 13

seed-to-soil map:
50 98 2
52 50 48

soil-to-fertilizer map:
0 15 37
37 52 2
39 0 15

fertilizer-to-water map:
49 53 8
0 11 42
42 0 7
57 7 4

water-to-light map:
88 18 7
18 25 70

light-to-temperature map:
45 77 23
81 45 19
68 64 13

temperature-to-humidity map:
0 69 1
1 0 69

humidity-to-location map:
60 56 37
56 93 4"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 35);
        assert_eq!(part_one().unwrap(), 551761867);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 46);
        assert_eq!(part_two().unwrap(), 57451709);
    }
}
