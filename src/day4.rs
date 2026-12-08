use std::collections::HashMap;

use aoc_runner_derive::{aoc, aoc_generator};

#[aoc_generator(day4)]
fn parse(input: &str) -> Vec<Vec<usize>> {
    let mappings: HashMap<char, usize> =
        "?roygbv".chars().enumerate().map(|(a, b)| (b, a)).collect();
    input
        .lines()
        .map(|line| line.chars().map(|c| *mappings.get(&c).unwrap()).collect())
        .collect()
}

fn instructions_for_barcode(barcode: &[usize]) -> usize {
    let mut map = HashMap::new();
    for offset in 1..barcode.len() {
        map.clear();
        if barcode[offset..]
            .iter()
            .zip(&barcode[..(barcode.len() - 1)])
            .enumerate()
            .all(|(index, (&a, &b))| {
                if a == b {
                    true
                } else if a == 0 || b == 0 {
                    let value = a.max(b);
                    *map.entry(index % offset).or_insert(value) == value
                } else {
                    false
                }
            })
        {
            return offset;
        }
    }
    barcode.len()
}

#[aoc(day4, part1)]
fn part1(barcodes: &[Vec<usize>]) -> usize {
    barcodes
        .iter()
        .map(|barcode| instructions_for_barcode(barcode.as_slice()))
        .sum()
}

#[aoc(day4, part2)]
fn part2(barcodes: &[Vec<usize>]) -> usize {
    let all_codes: Vec<usize> = barcodes.iter().flatten().copied().collect();
    instructions_for_barcode(&all_codes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_instructions() {
        assert_eq!(instructions_for_barcode(&[0, 0, 0, 3, 6, 0]), 2)
    }
}
