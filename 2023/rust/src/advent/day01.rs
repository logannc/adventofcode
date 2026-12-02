use crate::utils::*;
use enum_iterator::{all, Sequence};
use eyre::{eyre, Result};

use std::fs;

pub fn part_one() -> Result<u32> {
    let input_path = problem_input_path(1, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_one_inner(&content)?;
    println!("{result}");
    Ok(result)
}

pub fn part_two() -> Result<u32> {
    let input_path = problem_input_path(1, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_two_inner(&content)?;
    println!("{result}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u32> {
    let mut sum = 0;
    for line in input.trim().lines() {
        let forward = line.chars();
        let backward = line.chars().rev();
        let forward_digit = forward
            .filter(|c| c.is_numeric())
            .next()
            .ok_or_else(|| eyre!("no number found"))?;
        let backward_digit = backward
            .filter(|c| c.is_numeric())
            .next()
            .ok_or_else(|| eyre!("no number found"))?;
        sum += format!("{}{}", forward_digit, backward_digit).parse::<u32>()?;
    }
    Ok(sum)
}

fn part_two_inner(input: &str) -> Result<u32> {
    let mut sum = 0;
    for line in input.trim().lines() {
        let forward = all::<NumberFormats>()
            .map(|nf| (nf, line.find(&nf.string_format())))
            .filter(|p| p.1.is_some())
            .map(|(nf, p)| (nf, p.unwrap()))
            .min_by(|a, b| a.1.cmp(&b.1))
            .unwrap()
            .0;
        let backward = all::<NumberFormats>()
            .map(|nf| {
                (
                    nf,
                    reverse_string(line).find(&reverse_string(&nf.string_format())),
                )
            })
            .filter(|p| p.1.is_some())
            .map(|(nf, p)| (nf, p.unwrap()))
            .min_by(|a, b| a.1.cmp(&b.1))
            .unwrap()
            .0;
        sum += format!("{}{}", forward.normalized(), backward.normalized()).parse::<u32>()?;
    }
    Ok(sum)
}

fn reverse_string(s: &str) -> String {
    s.chars().rev().collect()
}

#[derive(Copy, Clone, Sequence)]
enum NumberFormats {
    OneDigit,
    OneWord,
    TwoDigit,
    TwoWord,
    ThreeDigit,
    ThreeWord,
    FourDigit,
    FourWord,
    FiveDigit,
    FiveWord,
    SixDigit,
    SixWord,
    SevenDigit,
    SevenWord,
    EightDigit,
    EightWord,
    NineDigit,
    NineWord,
    // ZeroDigit,
    // ZeroWord,
}

impl NumberFormats {
    fn string_format(&self) -> String {
        match self {
            NumberFormats::OneDigit => "1",
            NumberFormats::OneWord => "one",
            NumberFormats::TwoDigit => "2",
            NumberFormats::TwoWord => "two",
            NumberFormats::ThreeDigit => "3",
            NumberFormats::ThreeWord => "three",
            NumberFormats::FourDigit => "4",
            NumberFormats::FourWord => "four",
            NumberFormats::FiveDigit => "5",
            NumberFormats::FiveWord => "five",
            NumberFormats::SixDigit => "6",
            NumberFormats::SixWord => "six",
            NumberFormats::SevenDigit => "7",
            NumberFormats::SevenWord => "seven",
            NumberFormats::EightDigit => "8",
            NumberFormats::EightWord => "eight",
            NumberFormats::NineDigit => "9",
            NumberFormats::NineWord => "nine",
            // NumberFormats::ZeroDigit => "0",
            // NumberFormats::ZeroWord => "zero",
        }
        .into()
    }

    fn normalized(&self) -> char {
        match self {
            NumberFormats::OneDigit => '1',
            NumberFormats::OneWord => '1',
            NumberFormats::TwoDigit => '2',
            NumberFormats::TwoWord => '2',
            NumberFormats::ThreeDigit => '3',
            NumberFormats::ThreeWord => '3',
            NumberFormats::FourDigit => '4',
            NumberFormats::FourWord => '4',
            NumberFormats::FiveDigit => '5',
            NumberFormats::FiveWord => '5',
            NumberFormats::SixDigit => '6',
            NumberFormats::SixWord => '6',
            NumberFormats::SevenDigit => '7',
            NumberFormats::SevenWord => '7',
            NumberFormats::EightDigit => '8',
            NumberFormats::EightWord => '8',
            NumberFormats::NineDigit => '9',
            NumberFormats::NineWord => '9',
            // NumberFormats::ZeroDigit => '0',
            // NumberFormats::ZeroWord => '0',
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"1abc2
pqr3stu8vwx
a1b2c3d4e5f
treb7uchet"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 142);
        assert_eq!(part_one().unwrap(), 55621);
    }

    const TEST_INPUT_2: &str = r#"two1nine
eightwothree
abcone2threexyz
xtwone3four
4nineeightseven2
zoneight234
7pqrstsixteen"#;

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT_2).unwrap(), 281);
        assert_eq!(part_two().unwrap(), 53592);
    }
}
