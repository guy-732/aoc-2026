use std::collections::BinaryHeap;

use itertools::Itertools;

#[aoc_generator(day01)]
fn parse(input: &str) -> Vec<u16> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|l| l.parse().expect("Could not parse num"))
        .collect_vec()
}

fn count_occurences(ids: &[u16]) -> Vec<(usize, u16)> {
    let mut occurences = [0_usize; 1000];
    for &id in ids {
        occurences[id as usize] += 1;
    }

    let mut result = BinaryHeap::new();
    for (id, count) in occurences.into_iter().enumerate() {
        if count == 0 {
            continue;
        }

        result.push((count, id as u16));
    }

    result.into_sorted_vec()
}

#[aoc(day01, part1)]
fn part1(input: &[u16]) -> u64 {
    count_occurences(input)
        .iter()
        .rev()
        .take(3)
        .map(|(_, id)| *id as u64)
        .product()
}

#[aoc(day01, part2)]
fn part2(input: &[u16]) -> u64 {
    count_occurences(input)
        .iter()
        .take(3)
        .map(|(_, id)| *id as u64)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "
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
        76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 193050);
    }
}
