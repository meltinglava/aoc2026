use aoc_runner_derive::{aoc, aoc_generator};
use indexmap::IndexMap;

#[aoc_generator(day1)]
fn parse(input: &str) -> Vec<usize> {
    input
        .lines()
        .map(|n| n.parse().unwrap())
        .collect()
}

fn find_3_extremes(input: &[usize], reverse: bool) -> usize {
    let mut values = input.iter().fold(IndexMap::<usize, usize>::new(), |mut fold, item| {
        fold.entry(*item).and_modify(|n| *n += 1).or_insert(1);
        fold
    });

    values.sort_unstable_by(|_, v0, _, v1|{
        let ord = v0.cmp(v1);
        if reverse {
            ord.reverse()
        } else {
            ord
        }
    });

    values.keys().take(3).copied().product()
}
#[aoc(day1, part1)]
fn part1(input: &[usize]) -> usize {
    find_3_extremes(input, true)
}

#[aoc(day1, part2)]
fn part2(input: &[usize]) -> usize {
    find_3_extremes(input, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = indoc::indoc!{"
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
    "};
    
    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 193050);
    }
}
