use crate::utils::*;
use eyre::{Report, Result};
use nom::bytes::complete::tag;
use nom::character::complete;
use nom::character::complete::{alpha0, space0};
use nom::multi::separated_list0;
use nom::sequence::{delimited, pair, preceded};
use nom::IResult;
use std::{fs, str::FromStr};

pub fn part_one() -> Result<u32> {
    let input_path = problem_input_path(2, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_one_inner(&content)?;
    println!("{result}");
    Ok(result)
}

pub fn part_two() -> Result<u32> {
    let input_path = problem_input_path(2, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = part_two_inner(&content)?;
    println!("{result}");
    Ok(result)
}

fn part_one_inner(input: &str) -> Result<u32> {
    let constraint = Cubeventory {
        red: 12,
        green: 13,
        blue: 14,
    };
    let games: Result<Vec<Game>, _> = input.trim().lines().map(str::parse).collect();
    let games = games?;
    Ok(games
        .into_iter()
        .filter(|game| {
            game.rounds.iter().all(|round| {
                round.red <= constraint.red
                    && round.green <= constraint.green
                    && round.blue <= constraint.blue
            })
        })
        .map(|g| g.id)
        .sum())
}

fn part_two_inner(input: &str) -> Result<u32> {
    let games: Result<Vec<Game>, _> = input.trim().lines().map(str::parse).collect();
    let games = games?;
    Ok(games
        .into_iter()
        .map(|game| {
            let mut maximums = Cubeventory::default();
            for round in game.rounds {
                maximums.red = u32::max(round.red, maximums.red);
                maximums.green = u32::max(round.green, maximums.green);
                maximums.blue = u32::max(round.blue, maximums.blue);
            }
            maximums.red * maximums.green * maximums.blue
        })
        .sum())
}

#[derive(Default, Debug)]
struct Cubeventory {
    red: u32,
    green: u32,
    blue: u32,
}

#[derive(Debug)]
struct Game {
    id: u32,
    rounds: Vec<Cubeventory>,
}

impl FromStr for Game {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parser(input: &str) -> IResult<&str, (u32, Vec<Vec<(u32, &str)>>)> {
            let game_id = delimited(tag("Game "), complete::u32, tag(":"));

            let color_count = pair(preceded(space0, complete::u32), preceded(space0, alpha0));
            let single_round = separated_list0(tag(","), color_count);
            let multiple_rounds = separated_list0(tag(";"), single_round);

            let mut inner_parser = pair(game_id, multiple_rounds);

            inner_parser(input)
        }

        let (_, (id, rounds)) = parser(s).map_err(|e| e.to_owned())?;

        let rounds = rounds
            .into_iter()
            .map(|v| {
                let mut c = Cubeventory::default();
                for (count, color) in v {
                    match color {
                        "red" => c.red = count,
                        "green" => c.green = count,
                        "blue" => c.blue = count,
                        _ => {}
                    }
                }
                c
            })
            .collect();

        Ok(Game { id, rounds })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
Game 1: 3 blue, 4 red; 1 red, 2 green, 6 blue; 2 green
Game 2: 1 blue, 2 green; 3 green, 4 blue, 1 red; 1 green, 1 blue
Game 3: 8 green, 6 blue, 20 red; 5 blue, 4 red, 13 green; 5 green, 1 red
Game 4: 1 green, 3 red, 6 blue; 3 green, 6 red; 3 green, 15 blue, 14 red
Game 5: 6 red, 1 blue, 3 green; 2 blue, 1 red, 2 green
"#;

    #[test]
    fn part_one_works() {
        assert_eq!(part_one_inner(TEST_INPUT).unwrap(), 8);
        assert_eq!(part_one().unwrap(), 2913);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(part_two_inner(TEST_INPUT).unwrap(), 2286);
        assert_eq!(part_two().unwrap(), 55593);
    }
}
