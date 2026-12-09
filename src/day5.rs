#![allow(warnings)]
use std::collections::{HashMap, HashSet};

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete,
    combinator::{map, value},
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace { from: i64, to: i64 },
    Oct,
    Bksp,
}

impl Button {
    fn parse_any_button(input: &str) -> IResult<&str, Self> {
        delimited(
            complete::char('['),
            alt((
                Self::parse_multiply,
                Self::parse_divide,
                Self::parse_replace,
                Self::parse_oct,
                Self::parse_bksp,
                Self::parse_append,
            )),
            complete::char(']'),
        )
        .parse(input)
    }

    fn parse_append(input: &str) -> IResult<&str, Self> {
        map(complete::i64, Self::Append).parse(input)
    }

    fn parse_multiply(input: &str) -> IResult<&str, Self> {
        map(preceded(complete::char('*'), complete::i64), Self::Multiply).parse(input)
    }

    fn parse_divide(input: &str) -> IResult<&str, Self> {
        map(preceded(complete::char('/'), complete::i64), Self::Divide).parse(input)
    }

    fn parse_replace(input: &str) -> IResult<&str, Self> {
        map(
            separated_pair(complete::i64, tag("->"), complete::i64),
            |(from, to)| Self::Replace { from, to },
        )
        .parse(input)
    }

    fn parse_oct(input: &str) -> IResult<&str, Self> {
        value(Self::Oct, tag("oct")).parse(input)
    }

    fn parse_bksp(input: &str) -> IResult<&str, Self> {
        value(Self::Bksp, tag("bksp")).parse(input)
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
struct Display {
    display: i64,
}

impl Display {
    fn apply(&mut self, button: Button) {
        let original = self.display;
        match button {
            Button::Append(n) => {
                self.display *= 10;
                self.display += n;
            }
            Button::Multiply(n) => self.display *= n,
            Button::Divide(n) => self.display /= n,
            Button::Replace { from, to } => self.replace(from, to),
            Button::Oct => self.oct(),
            Button::Bksp => self.display /= 10,
        }
        if self.display >= 10000 {
            self.display = original;
        }
    }

    fn oct(&mut self) {
        self.display = format!("{:o}", self.display).parse().unwrap()
    }

    fn replace(&mut self, from: i64, to: i64) {
        assert!((0..10).contains(&from));
        let mut new: i64 = 0;
        if self.display == 0 {
            if from == 0 {
                self.display = to;
            }
            return;
        }
        for n in (0..(self.display.ilog10() + 1)).rev() {
            let number = (self.display / 10_i64.pow(n)) % 10;
            new *= 10;
            new += if number == from { to } else { number };
        }
        self.display = new
    }
}

#[aoc_generator(day5)]
fn parse(input: &str) -> Vec<Button> {
    separated_list1(complete::char(' '), Button::parse_any_button)
        .parse(input)
        .unwrap()
        .1
}

#[aoc(day5, part1)]
fn part1(buttons: &[Button]) -> i64 {
    (1..=3)
        .flat_map(|k| {
            std::iter::repeat(buttons.iter())
                .take(k)
                .multi_cartesian_product()
        })
        .map(|c| {
            let mut display = Display::default();
            c.iter().copied().for_each(|b| display.apply(*b));
            display.display
        })
        .unique()
        .sum()
}

fn explore_display(display: Display, buttons: &[Button], seen: &mut HashSet<i64>) {
    if !seen.insert(display.display) {
        return;
    }
    buttons.iter().for_each(|&button| {
        let mut display = display;
        display.apply(button);
        explore_display(display, buttons, seen)
    });
}

#[aoc(day5, part2)]
fn part2(buttons: &[Button]) -> i64 {
    let mut seen = HashSet::new();
    explore_display(Display::default(), buttons, &mut seen);
    seen.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_parse_input() {
        parse(TEST_INPUT);
    }

    #[test]
    fn test_oct() {
        let mut display = Display { display: 123 };
        display.oct();
        assert_eq!(display, Display { display: 173 });
        display.oct();
        assert_eq!(display, Display { display: 255 });
    }

    #[test]
    fn test_replace() {
        let mut display = Display { display: 101 };
        display.replace(1, 8);
        assert_eq!(display, Display { display: 808 });
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(TEST_INPUT)), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(TEST_INPUT)), 35332647);
    }
}
