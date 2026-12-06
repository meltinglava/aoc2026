use std::ops::Range;

use aoc_runner_derive::{aoc, aoc_generator};
use indexmap::IndexSet;

#[derive(Debug)]
struct Trees {
    locations: IndexSet<(usize, usize)>,
    size: (usize, usize),
}

#[aoc_generator(day3)]
fn parse(input: &str) -> Trees {
    let locations = input
        .lines()
        .enumerate()
        .flat_map(|(line_nr, line)| {
            line.chars()
                .enumerate()
                .map(move |(char_nr, c)| (c, (char_nr, line_nr)))
        })
        .filter(|(c, _)| *c == '#')
        .map(|(_, point)| point)
        .collect();

    let lines = input.lines().count();
    let width = input.lines().next().unwrap().chars().count();

    Trees {
        locations,
        size: (width, lines),
    }
}

fn calculate_growth_potential(position: (usize, usize), size: (usize, usize)) -> Range<usize> {
    1..[size.0 - position.0, size.1 - position.1]
        .into_iter()
        .min()
        .unwrap()
}

#[aoc(day3, part1)]
fn part1(input: &Trees) -> usize {
    input
        .locations
        .iter()
        .map(|tree| {
            calculate_growth_potential(*tree, input.size)
                .filter(|offset| {
                    [
                        (tree.0, tree.1 + offset),
                        (tree.0 + offset, tree.1),
                        (tree.0 + offset, tree.1 + offset),
                    ]
                    .into_iter()
                    .all(|pos| input.locations.contains(&pos))
                })
                .count()
        })
        .sum()
}

fn calculate_growth_potential_2d(
    position: (usize, usize),
    size: (usize, usize),
) -> impl Iterator<Item = (usize, usize)> {
    (1..(size.0 - position.0)).flat_map(move |x| (0..(size.1 - position.1)).map(move |y| (x, y)))
}

#[aoc(day3, part2)]
fn part2(input: &Trees) -> usize {
    input
        .locations
        .iter()
        .map(|tree| {
            calculate_growth_potential_2d(*tree, input.size)
                .filter_map(|(offset_x, offset_y)| {
                    Some(
                        [
                            (tree.0 + offset_x, tree.1 + offset_y),
                            (
                                (tree.0 + offset_x).checked_sub(offset_y)?,
                                tree.1 + offset_x + offset_y,
                            ),
                            (tree.0.checked_sub(offset_y)?, tree.1 + offset_x),
                        ]
                        .into_iter()
                        .all(|pos| input.locations.contains(&pos)),
                    )
                })
                .filter(|s| *s)
                .count()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    /// One `#[test]` per example, so every failing example is reported.
    macro_rules! example {
        ($name:ident, $part:ident, $expected:expr, $input:expr) => {
            #[test]
            fn $name() {
                assert_eq!($part(&parse($input)), $expected, "grid:\n{}", $input);
            }
        };
    }

    example!(
        part1_example_01,
        part1,
        1,
        indoc! {"
        #...#
        .....
        .....
        .....
        #...#
    "}
    );

    example!(
        part1_example_02,
        part1,
        1,
        indoc! {"
        .#..#
        .....
        .....
        .#..#
        .....
    "}
    );

    example!(
        part1_example_03,
        part1,
        1,
        indoc! {"
        .....
        .....
        .##..
        .##..
        .....
    "}
    );

    example!(
        part1_example_04,
        part1,
        1,
        indoc! {"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "}
    );

    example!(
        part1_example_05,
        part1,
        2,
        indoc! {"
        #..#
        .##.
        .##.
        #..#
    "}
    );

    example!(
        part1_example_06,
        part1,
        2,
        indoc! {"
        #...#
        .....
        ..#.#
        .....
        #.#.#
    "}
    );

    example!(
        part1_example_07,
        part1,
        2,
        indoc! {"
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#
    "}
    );

    example!(
        part1_example_08,
        part1,
        2,
        indoc! {"
        .##..
        .##.#
        .....
        #.##.
        ..##.
    "}
    );

    example!(
        part1_example_09,
        part1,
        5,
        indoc! {"
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
    "}
    );

    example!(
        part1_example_10,
        part1,
        30,
        indoc! {"
        #####
        #####
        #####
        #####
        #####
    "}
    );

    example!(
        part2_example_01,
        part2,
        1,
        indoc! {"
        #...#
        .....
        .....
        .....
        #...#
    "}
    );

    example!(
        part2_example_02,
        part2,
        1,
        indoc! {"
        .#...
        ....#
        .....
        #....
        ...#.
    "}
    );

    example!(
        part2_example_03,
        part2,
        1,
        indoc! {"
        ..#..
        .....
        #...#
        .....
        ..#..
    "}
    );

    example!(
        part2_example_04,
        part2,
        1,
        indoc! {"
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....
    "}
    );

    example!(
        part2_example_05,
        part2,
        6,
        indoc! {"
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
    "}
    );

    example!(
        part2_example_06,
        part2,
        6,
        indoc! {"
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..
    "}
    );

    example!(
        part2_example_07,
        part2,
        5,
        indoc! {"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "}
    );

    example!(
        part2_example_08,
        part2,
        196,
        indoc! {"
        #######
        #######
        #######
        #######
        #######
        #######
        #######
    "}
    );
}
