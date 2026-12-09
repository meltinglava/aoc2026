use std::collections::HashMap;

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use nom::{
    IResult, Parser,
    character::complete::{self, line_ending},
    multi::separated_list1,
    sequence::separated_pair,
};
use petgraph::{algo::dijkstra, graphmap::UnGraphMap};

type LightGrid = UnGraphMap<usize, ()>;

fn parse_manual(input: &str) -> IResult<&str, Vec<(usize, Vec<usize>)>> {
    separated_list1(
        line_ending,
        separated_pair(
            complete::usize,
            complete::char('-'),
            separated_list1(complete::char(','), complete::usize),
        ),
    )
    .parse(input)
}

#[aoc_generator(day6)]
fn parse(input: &str) -> LightGrid {
    let (_, manual) = parse_manual(input).unwrap();
    let mut grid = LightGrid::new();
    for (connection, connected) in manual {
        grid.add_node(connection);
        for conn in connected {
            grid.add_node(conn);
            assert!(grid.add_edge(connection, conn, ()).is_none());
        }
    }
    grid
}

#[aoc(day6, part1)]
fn part1(input: &LightGrid) -> usize {
    let corners = input
        .nodes()
        .filter(|n| input.neighbors(*n).count() == 2)
        .collect_vec();
    let dists = corners
        .iter()
        .copied()
        .map(|c| dijkstra(input, c, None, |_| 1))
        .collect_vec();
    input
        .nodes()
        .find(|n| dists.iter().map(|d| d[n]).all_equal())
        .unwrap()
}

fn find_offset(target: (i64, i64), location: (i64, i64)) -> (i64, i64) {
    (location.0 - target.0, location.1 - target.1)
}

fn find_target<I>(input: &LightGrid, target_id: usize, known_positions: I) -> String
where
    I: IntoIterator<Item = (usize, (i64, i64))>,
{
    let known_positions: HashMap<_, _> = known_positions.into_iter().collect();
    let grid_size = input.node_count().isqrt() as i64;
    // step 1. Find 2 corers on the same side;
    let corners = input
        .nodes()
        .filter(|n| input.neighbors(*n).count() == 2)
        .collect_vec();
    let dists: HashMap<_, _> = corners
        .iter()
        .copied()
        .map(|c| (c, dijkstra(input, c, None, |_| 1)))
        .collect();
    let corners = corners
        .iter()
        .copied()
        .array_combinations::<2>()
        .find(|p| dists[&p[0]][&p[1]] == grid_size - 1)
        .unwrap();

    // part 2 Give all nodes coordinates

    let mut coordinates = HashMap::new();
    coordinates.insert(corners[0], (0i64, 0));
    coordinates.insert(corners[1], (0, grid_size - 1));
    input
        .nodes()
        .filter(|n| !corners.contains(n))
        .for_each(|n| {
            let d0 = dists[&corners[0]][&n];
            let d1 = dists[&corners[1]][&n];
            let x = (d0 + d1 - (grid_size - 1)) / 2;
            let y = d0 - x;
            coordinates.insert(n, (x, y));
        });

    // find the permutation for that gives targe_nodes the same offset;
    let rotations_and_mirrors = [
        |(x, y): (i64, i64)| (x, y),
        |(x, y): (i64, i64)| (-y, x),
        |(x, y): (i64, i64)| (-x, -y),
        |(x, y): (i64, i64)| (y, -x),
        |(x, y): (i64, i64)| (-x, y),
        |(x, y): (i64, i64)| (y, x),
        |(x, y): (i64, i64)| (x, -y),
        |(x, y): (i64, i64)| (-y, -x),
    ];

    let correct_rotation = rotations_and_mirrors
        .into_iter()
        .find(|r| {
            known_positions
                .iter()
                .map(|(n, c)| find_offset(*c, r(coordinates[n])))
                .all_equal()
        })
        .unwrap();

    // find the target

    let known = known_positions.iter().next().unwrap();

    let offset = find_offset(*known.1, correct_rotation(coordinates[known.0]));

    let target_pos = find_offset(offset, correct_rotation(coordinates[&target_id]));

    format!("{},{}", target_pos.0, target_pos.1)
}

#[aoc(day6, part2)]
fn part2(input: &LightGrid) -> String {
    find_target(input, 2026, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))])
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE: &str = indoc! {"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    "};

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 6);
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            find_target(
                &parse(EXAMPLE),
                7,
                [(1, (11, 20)), (2, (10, 22)), (3, (12, 20)),]
            ),
            "12,22"
        );
    }
}
