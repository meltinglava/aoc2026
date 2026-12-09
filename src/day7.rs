use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
};

use aoc_runner_derive::aoc;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, alpha1},
    combinator::map,
    sequence::{preceded, separated_pair},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Coord((i64, i64));

impl From<(i64, i64)> for Coord {
    fn from(value: (i64, i64)) -> Self {
        Self(value)
    }
}

impl Coord {
    fn parse_coord(input: &str) -> IResult<&str, Self> {
        map(
            separated_pair(complete::i64, complete::char(','), complete::i64),
            Coord,
        )
        .parse(input)
    }

    fn negate(&self) -> Self {
        (-self.0.0, -self.0.1).into()
    }
}

impl Display for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0.0, self.0.1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Location<'a> {
    At(Coord),
    Relative(Coord, &'a str),
    Between(&'a str, &'a str),
    NextStep(&'a str, &'a str),
}

impl<'a> Location<'a> {
    fn parse_location(input: &'a str) -> IResult<&'a str, Self> {
        alt((
            map(preceded(tag("at "), Coord::parse_coord), Self::At),
            map(
                separated_pair(Coord::parse_coord, tag(" from "), alpha1),
                |(c, t)| Self::Relative(c, t),
            ),
            map(
                preceded(
                    tag("between "),
                    separated_pair(alpha1, tag(" and "), alpha1),
                ),
                |(a, b)| Self::Between(a, b),
            ),
        ))
        .parse(input)
    }
}

fn parse<'a>(input: &'a str) -> HashMap<&'a str, HashSet<Location<'a>>> {
    input
        .lines()
        .map(|line| {
            separated_pair(alpha1, tag(" is "), Location::parse_location)
                .parse(line)
                .unwrap()
                .1
        })
        .flat_map(|(t, l)| match l {
            Location::At(_) => vec![(t, l)],
            Location::Relative(coord, r) => {
                vec![(t, l), (r, Location::Relative(coord.negate(), t))]
            }
            Location::Between(a, b) => vec![
                (t, l),
                (a, Location::NextStep(t, b)),
                (b, Location::NextStep(t, a)),
            ],
            _ => unreachable!(),
        })
        .fold(HashMap::new(), |mut fold, (t, l)| {
            fold.entry(t).or_default().insert(l);
            fold
        })
}

fn find_location<'a, 'b, 'c>(
    target: &'a str,
    locations: &HashMap<&'b str, HashSet<Location<'b>>>,
    dp: &mut HashMap<&'c str, Coord>,
) -> Option<Coord>
where
    'b: 'a,
    'a: 'c,
{
    if let Some(coord) = dp.get(target) {
        return Some(*coord);
    }

    for location in &locations[target] {
        match location {
            Location::At(coord) => {
                dp.insert(target, *coord);
                return Some(*coord);
            }
            Location::Relative(coord, t) => {
                let Some(r) = find_location(t, locations, dp) else {
                    continue;
                };
                let coord = (coord.0.0 + r.0.0, coord.0.1 + r.0.1).into();
                dp.insert(target, coord);
                return Some(coord);
            }
            Location::Between(a, b) => {
                let Some(a) = find_location(a, locations, dp) else {
                    continue;
                };
                let Some(b) = find_location(b, locations, dp) else {
                    continue;
                };
                let coord = ((a.0.0 + b.0.0) / 2, (a.0.1 + b.0.1) / 2).into();
                dp.insert(target, coord);
                return Some(coord);
            }
            Location::NextStep(t, a) => {
                let Some(a) = find_location(a, locations, dp) else {
                    continue;
                };
                let Some(t) = find_location(t, locations, dp) else {
                    continue;
                };
                let coord = (2 * t.0.0 - a.0.0, 2 * t.0.1 - a.0.1).into();
                dp.insert(target, coord);
                return Some(coord);
            }
        }
    }
    None
}

fn find_target(input: &str, target: &str) -> String {
    let locations = parse(input);
    let mut dp = HashMap::new();
    let coord = find_location(target, &locations, &mut dp).unwrap();
    format!("{coord}")
}

#[aoc(day7, part1)]
fn part1(input: &str) -> String {
    find_target(input, "SHOVEL")
}

#[aoc(day7, part2)]
fn part2(input: &str) -> String {
    find_target(input, "X")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = indoc::indoc! {"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
    "};

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "10185,13797");
    }
}
