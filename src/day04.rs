use itertools::Itertools;
use num::range_step;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Colors {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
}

impl Colors {
    fn from_char(c: char) -> Self {
        match c {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            '?' => Self::Any,
            _ => panic!("Unknown char {:?}", c),
        }
    }

    fn compatible_fold(&mut self, other: Self) -> bool {
        if other == Self::Any {
            true
        } else if *self == Self::Any {
            *self = other;
            true
        } else {
            *self == other
        }
    }
}

#[aoc_generator(day04)]
fn parse(input: &str) -> Vec<Vec<Colors>> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().map(Colors::from_char).collect_vec())
        .collect_vec()
}

fn try_pattern(barcode: &[Colors], len: usize) -> bool {
    for i in 0..len {
        let mut color = Colors::Any;
        for j in range_step(i, barcode.len(), len) {
            if !color.compatible_fold(barcode[j]) {
                return false;
            }
        }
    }

    true
}

fn minimum_instruction(barcode: &[Colors]) -> u64 {
    for pattern_len in 1..barcode.len() {
        if try_pattern(barcode, pattern_len) {
            return pattern_len as u64;
        }
    }

    barcode.len() as u64
}

#[aoc(day04, part1)]
fn part1(barcodes: &[Vec<Colors>]) -> u64 {
    barcodes.iter().map(|b| minimum_instruction(b)).sum()
}

#[aoc(day04, part2)]
fn part2(barcodes: &[Vec<Colors>]) -> u64 {
    let giant = barcodes.iter().flatten().copied().collect_vec();
    minimum_instruction(&giant)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
        assert_eq!(part1(&parse("rgbrgbrgbr")), 3);
    }

    #[test]
    fn part1_example2() {
        assert_eq!(part1(&parse("?rv")), 2);
    }

    #[test]
    fn part1_example3() {
        assert_eq!(part1(&parse("o??v???y")), 5);
    }

    #[test]
    fn part1_example4() {
        assert_eq!(part1(&parse("??bg?v??")), 4);
    }

    #[test]
    fn part1_example5() {
        assert_eq!(part1(&parse("??b?????")), 1);
    }

    #[test]
    fn part1_example6() {
        assert_eq!(part1(&parse("???")), 1);
    }

    const P2_EXAMPLE: &str = "
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r";

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(P2_EXAMPLE)), 16);
    }
}
