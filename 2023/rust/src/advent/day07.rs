use crate::utils::*;
use eyre::{ContextCompat, Report, Result};
use itertools::Itertools;
use std::{cmp::Ordering, collections::BTreeMap, fs};

pub fn part_one() -> Result<usize> {
    let input_path = problem_input_path(7, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = total_winnings::<false>(&content)?;
    println!("{result}");
    Ok(result)
}

pub fn part_two() -> Result<usize> {
    let input_path = problem_input_path(7, Some(1));
    let content = fs::read_to_string(input_path)?;
    let result = total_winnings::<true>(&content)?;
    println!("{result}");
    Ok(result)
}

fn total_winnings<const WILDCARD: bool>(input: &str) -> Result<usize> {
    let handbids: Result<Vec<HandBid>, _> = input
        .trim()
        .lines()
        .map(|line| HandBid::from_str(line, WILDCARD))
        .collect();
    let mut handbids = handbids?;
    handbids.sort_unstable();
    Ok(handbids
        .into_iter()
        .enumerate()
        .map(|(rank, handbid)| handbid.bid * (rank + 1))
        .sum())
}

#[derive(Eq, PartialEq)]
struct HandBid {
    hand: Hand,
    bid: usize,
}

impl PartialOrd for HandBid {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.hand.cmp(&other.hand))
    }
}

impl Ord for HandBid {
    fn cmp(&self, other: &Self) -> Ordering {
        self.hand.cmp(&other.hand)
    }
}

impl HandBid {
    fn from_str(s: &str, wildcard: bool) -> Result<Self, Report> {
        let (hand, bid) = s.split_once(' ').wrap_err("unable to split by space")?;
        let hand = Hand::from_str(hand, wildcard)?;
        let bid = str::parse(bid)?;
        Ok(HandBid { hand, bid })
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Hand {
    cards: [Card; 5],
    ty: HandType,
}

impl PartialOrd for Hand {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Hand {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.ty.cmp(&other.ty) {
            Ordering::Equal => {
                for (left, right) in self.cards.iter().zip(other.cards.iter()) {
                    match left.cmp(right) {
                        Ordering::Equal => continue,
                        ordering => return ordering,
                    }
                }
                Ordering::Equal
            }
            ordering => ordering,
        }
    }
}

impl Hand {
    fn from_str(s: &str, wildcard: bool) -> Result<Self, Report> {
        let cards: Result<Vec<Card>, _> = s.chars().map(|c| Card::try_from(c, wildcard)).collect();
        let cards: [Card; 5] = cards?
            .try_into()
            .map_err(|_| Report::msg("unable to destructure vec->[Card;5]"))?;
        let mut counts: BTreeMap<Card, usize> =
            cards.iter().fold(BTreeMap::new(), |mut acc, elem| {
                *acc.entry(*elem).or_default() += 1;
                acc
            });
        if let Some(joker_count) = counts.remove(&Card::Joker) {
            if counts.is_empty() {
                // all joker hand just put them back :)
                counts.insert(Card::Joker, 5);
            } else {
                let (best_card, _) = counts
                    .iter()
                    .max_by(|(&left_card, &left_count), (&right_card, &right_count)| {
                        match left_count.cmp(&right_count) {
                            Ordering::Equal => left_card.cmp(&right_card),
                            ordering => ordering,
                        }
                    })
                    .wrap_err("unable to determine best joker match")?;
                *counts.entry(*best_card).or_default() += joker_count;
            }
        }
        let ty = match counts.values().max().unwrap() {
            5 => HandType::FiveOfAKind,
            4 => HandType::FourOfAKind,
            3 => {
                if counts.values().contains(&2) {
                    HandType::FullHouse
                } else {
                    HandType::ThreeOfAKind
                }
            }
            2 => {
                if counts.values().filter(|&&e| e == 2).count() == 2 {
                    HandType::TwoPair
                } else {
                    HandType::OnePair
                }
            }
            _ => HandType::HighCard,
        };
        Ok(Hand { cards, ty })
    }
}

// derived PartialOrd orders by discriminant
// e.g., HighCard (1) < FiveOfAKind (7)
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum HandType {
    HighCard,
    OnePair,
    TwoPair,
    ThreeOfAKind,
    FullHouse,
    FourOfAKind,
    FiveOfAKind,
}

// derived PartialOrd orders by discriminant
// e.g., Two (1) < Ace (13)
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Card {
    Joker,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}

impl Card {
    fn try_from(value: char, wildcard: bool) -> Result<Self, Report> {
        match value {
            '2' => Ok(Card::Two),
            '3' => Ok(Card::Three),
            '4' => Ok(Card::Four),
            '5' => Ok(Card::Five),
            '6' => Ok(Card::Six),
            '7' => Ok(Card::Seven),
            '8' => Ok(Card::Eight),
            '9' => Ok(Card::Nine),
            'T' => Ok(Card::Ten),
            'J' => Ok(if wildcard { Card::Joker } else { Card::Jack }),
            'Q' => Ok(Card::Queen),
            'K' => Ok(Card::King),
            'A' => Ok(Card::Ace),
            _ => Err(Report::msg(format!("unrecognized card {}", value))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
32T3K 765
T55J5 684
KK677 28
KTJJT 220
QQQJA 483"#;

    #[test]
    fn part_one_works() {
        assert_eq!(total_winnings::<false>(TEST_INPUT).unwrap(), 6440);
        assert_eq!(part_one().unwrap(), 249638405);
    }

    #[test]
    fn part_two_works() {
        assert_eq!(total_winnings::<true>(TEST_INPUT).unwrap(), 5905);
        assert_eq!(part_two().unwrap(), 249776650);
    }
}
