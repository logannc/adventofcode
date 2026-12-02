use crate::utils::*;
use eyre::{Report, Result};
use nom::IResult;
use nom::branch::alt;
use nom::bytes::complete::{tag, take_while_m_n};
use nom::character::complete::digit1;
use nom::multi::many0;
use nom_locate::LocatedSpan;
use std::collections::{HashMap, HashSet};
use std::fs;

pub fn part_one() -> Result<u32> {
    let input_path = problem_input_path(3, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_one_inner(&content)?;
    println!("{result}");
    Ok(result)
}

pub fn part_two() -> Result<u32> {
    let input_path = problem_input_path(3, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_two_inner(&content)?;
    println!("{result}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u32> {
    let (numbers, symbols) = parse_schematic(input)?;
    Ok(numbers
        .into_iter()
        .filter(|(_number, points)| {
            points
                .iter()
                .any(|p| p.neighbors().any(|n| symbols.contains_key(&n)))
        })
        .map(|(number, _)| number)
        .sum())
}

fn part_two_inner(input: &str) -> Result<u32> {
    let (numbers, symbols) = parse_schematic(input)?;
    Ok(symbols
        .into_iter()
        .filter(|(_, c)| *c == '*')
        .filter_map(|(p, _)| {
            let neighbors: HashSet<Point> = p.neighbors().collect();
            let adjacent_numbers: Vec<u32> = numbers
                .iter()
                .filter(|(_, points)| points.iter().any(|p| neighbors.contains(p)))
                .map(|(number, _)| *number)
                .collect();
            if adjacent_numbers.len() == 2 {
                Some(adjacent_numbers.into_iter().product::<u32>())
            } else {
                None
            }
        })
        .sum())
}

fn parse_schematic(input: &str) -> Result<(HashSet<Number>, HashMap<Point, char>)> {
    let mut numbers: HashSet<Number> = HashSet::new();
    let mut symbols: HashMap<Point, char> = HashMap::new();
    for (i, line) in input.trim().lines().enumerate() {
        let (_, items) = line_parser(Span::new(line)).map_err(|e| Report::msg(e.to_string()))?;
        for item in items {
            match item {
                Token::Number(span) => {
                    let row = i;
                    // get column is 1-indexed, we want 0-indexed normalized final result
                    let column = span.get_column() - 1;
                    let fragment_length = span.fragment().len();
                    numbers.insert((
                        str::parse(span.fragment())
                            .unwrap_or_else(|_| panic!("unable to parse {}", span.fragment())),
                        (column..column + fragment_length)
                            .map(|col_idx| Point(row, col_idx))
                            .collect(),
                    ));
                }
                Token::Dot(_) => {}
                Token::Symbol(span) => {
                    let row = i;
                    // get column is 1-indexed, we want 0-indexed normalized final result
                    let column = span.get_column() - 1;
                    symbols.insert(Point(row, column), span.fragment().chars().next().unwrap());
                }
            }
        }
    }
    Ok((numbers, symbols))
}

type Span<'a> = LocatedSpan<&'a str>;

// if we added a newline piece, the parser could be multiline
// all that would really save us is we could get the line number from the span
#[derive(Debug)]
enum Token<'a> {
    Number(Span<'a>),
    Dot(Span<'a>),
    Symbol(Span<'a>),
}

fn dot_parser(input: Span) -> IResult<Span, Token> {
    let (s, dot) = tag(".")(input)?;
    Ok((s, Token::Dot(dot)))
}

fn digit_parser(input: Span) -> IResult<Span, Token> {
    let (s, number) = digit1(input)?;
    Ok((s, Token::Number(number)))
}

fn symbol_parser(input: Span) -> IResult<Span, Token> {
    let (s, symbol) =
        take_while_m_n(1, 1, |c: char| !c.is_alphabetic())(input)?;
    Ok((s, Token::Symbol(symbol)))
}

fn line_parser(input: Span) -> IResult<Span, Vec<Token>> {
    many0(alt((dot_parser, digit_parser, symbol_parser)))(input)
}

type Number = (u32, Vec<Point>);
// type Symbol = (char, Point);

#[derive(Debug, Hash, PartialEq, Eq)]
struct Point(usize, usize);

impl Point {
    fn neighbors(&self) -> impl Iterator<Item = Point> {
        let directions: Vec<(isize, isize)> = vec![
            (-1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
            (1, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
        ];

        let points: Vec<Point> = directions
            .into_iter()
            .map(|d| (self.0 as isize + d.0, self.1 as isize + d.1))
            .map(|p| Point(p.0 as usize, p.1 as usize))
            .collect();
        points.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
467..114..
...*......
..35..633.
......#...
617*......
.....+.58.
..592.....
......755.
...$.*....
.664.598.."#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 4361);
        assert_eq!(part_one().unwrap(), 550934);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 467835);
        assert_eq!(part_two().unwrap(), 81997870);
    }
}
