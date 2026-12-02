use fnv::FnvBuildHasher;
use itertools::Itertools;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn from_char(c: char) -> Option<Waypoint> {
        match c {
            'r' => Some(Self::Red),
            'o' => Some(Self::Orange),
            'y' => Some(Self::Yellow),
            'g' => Some(Self::Green),
            'b' => Some(Self::Blue),
            'v' => Some(Self::Violet),
            _ => None,
        }
    }

    fn distance_to_target(self, target: Waypoint) -> u64 {
        let current = self as u64;
        let mut target = target as u64;
        if current >= target {
            target += 6;
        }

        target - current
    }

    fn next_optimal_target(self) -> Waypoint {
        match self {
            Self::Red => Self::Violet,
            Self::Orange => Self::Red,
            Self::Yellow => Self::Orange,
            Self::Green => Self::Yellow,
            Self::Blue => Self::Green,
            Self::Violet => Self::Blue,
        }
    }
}

#[aoc_generator(day02)]
fn parse(input: &str) -> Vec<Waypoint> {
    input.chars().filter_map(Waypoint::from_char).collect_vec()
}

#[aoc(day02, part1)]
fn part1(waypoints: &[Waypoint]) -> u64 {
    let mut current = Waypoint::Red;
    let mut covered = 0;
    for &w in waypoints {
        covered += current.distance_to_target(w);
        current = w;
    }

    covered
}

#[aoc(day02, part2)]
fn part2(waypoints: &[Waypoint]) -> usize {
    let count = waypoints
        .iter()
        .copied()
        .counts_with_hasher(FnvBuildHasher::new());

    let mut current = Waypoint::Red;
    let mut stepped_off = false;
    let mut covered = count.get(&Waypoint::Red).copied().unwrap_or(0) * 6;

    while !stepped_off || current != Waypoint::Red {
        let mut next = current.next_optimal_target();
        while next != Waypoint::Red && count.get(&next).copied().unwrap_or(0) == 0 {
            next = next.next_optimal_target();
        }

        if next == Waypoint::Red {
            break;
        }

        stepped_off = true;
        let count = count.get(&next).copied().expect("Cannot be None") - 1;
        covered += current.distance_to_target(next) as usize;
        current = next;
        covered += count * 6;
    }

    covered
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
        assert_eq!(part1(&parse("obbvb")), 16);
    }

    #[test]
    fn part1_example2() {
        assert_eq!(part1(&parse("roygbv")), 11);
    }

    #[test]
    fn part1_example3() {
        assert_eq!(part1(&parse("vbgyor")), 30);
    }

    #[test]
    fn part1_example4() {
        assert_eq!(part1(&parse("vvvvvv")), 35);
    }

    #[test]
    fn part2_example1() {
        assert_eq!(part2(&parse("rybryb")), 32);
    }

    #[test]
    fn part2_example2() {
        assert_eq!(part2(&parse("vrvbvg")), 33);
    }

    #[test]
    fn part2_example3() {
        assert_eq!(part2(&parse("groovyyoyo")), 55);
    }

    #[test]
    fn part2_example4() {
        assert_eq!(part2(&parse("roygbvroygbvroygbv")), 103);
    }
}
