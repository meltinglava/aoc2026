use std::collections::HashMap;

use aoc_runner_derive::{aoc, aoc_generator};

#[derive(Debug, PartialEq, Eq, Clone, Copy, PartialOrd, Ord, Hash)]
enum Target {
    Red,    //  (r),
    Orange, //  (o),
    Yellow, //  (y),
    Green,  //  (g),
    Blue,   //  (b),
    Violet, //  (v).
}

impl TryFrom<char> for Target {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Target::Red),
            'o' => Ok(Target::Orange),
            'y' => Ok(Target::Yellow),
            'g' => Ok(Target::Green),
            'b' => Ok(Target::Blue),
            'v' => Ok(Target::Violet),
            n => Err(format!("Character unknown: {n}")),
        }
    }
}

impl Target {
    fn default_rotation() -> [Self; 6] {
        [
            Target::Red,
            Target::Orange,
            Target::Yellow,
            Target::Green,
            Target::Blue,
            Target::Violet,
        ]
    }

    fn sort_order() -> HashMap<Target, usize> {
        [
            Target::Red,
            Target::Violet,
            Target::Blue,
            Target::Green,
            Target::Yellow,
            Target::Orange,
        ]
        .into_iter()
        .enumerate()
        .map(|(a, b)| (b, a))
        .collect()
    }
}

#[aoc_generator(day2)]
fn parse(input: &str) -> Vec<Target> {
    input.chars().map(|c| c.try_into().unwrap()).collect()
}

#[aoc(day2, part1)]
fn part1(input: &[Target]) -> usize {
    let rotation = Target::default_rotation();
    let mut field = rotation.iter().copied().cycle().skip(1).enumerate();
    for target in input {
        field.find(|(_, waypoint)| waypoint == target);
    }
    field.next().unwrap().0
}

#[aoc(day2, part2)]
fn part2(input: &[Target]) -> usize {
    let sort_order = Target::sort_order();
    let mut input = input.to_vec();
    input.sort_unstable_by_key(|k| sort_order.get(k).unwrap());
    part1(&input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLES_PART_1: [(&str, usize); 4] = [
        ("obbvb", 16),
        ("roygbv", 11),
        ("vbgyor", 30),
        ("vvvvvv", 35),
    ];

    #[test]
    fn part1_example() {
        for (input, output) in EXAMPLES_PART_1 {
            assert_eq!(part1(&parse(input)), output);
        }
    }

    const EXAMPLES_PART_2: [(&str, usize); 4] = [
        ("rybryb", 32),
        ("vrvbvg", 33),
        ("groovyyoyo", 55),
        ("roygbvroygbvroygbv", 103),
    ];

    #[test]
    fn part2_example() {
        for (input, output) in EXAMPLES_PART_2 {
            assert_eq!(part2(&parse(input)), output);
        }
    }
}
