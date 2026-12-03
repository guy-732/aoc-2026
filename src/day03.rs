use itertools::Itertools;

#[aoc_generator(day03)]
fn parse(input: &str) -> ndarray::Array2<bool> {
    let arrays = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.as_bytes()
                .iter()
                .map(|&b| match b {
                    b'.' => false,
                    b'#' => true,
                    _ => panic!("Byte {:?} is neither '.' nor '#'", b as char),
                })
                .collect_vec()
        })
        .collect_vec();

    let height = arrays.len();
    let width = arrays[0].len();
    let array = arrays
        .into_iter()
        .inspect(|line| {
            if line.len() != width {
                panic!("Lines with differing width in input");
            }
        })
        .flatten()
        .collect_vec();

    ndarray::Array2::<bool>::from_shape_vec((height, width), array)
        .expect("Could not create ndarray")
}

fn count_trees_with_left_corner_part1(corner: (usize, usize), map: &ndarray::Array2<bool>) -> u64 {
    let max_to_check = (map.shape()[0] - corner.0).min(map.shape()[1] - corner.1);
    let mut count = 0;
    for i in 1..max_to_check {
        if map[(corner.0 + i, corner.1)]
            && map[(corner.0, corner.1 + i)]
            && map[(corner.0 + i, corner.1 + i)]
        {
            count += 1;
        }
    }

    count
}

#[aoc(day03, part1)]
fn part1(map: &ndarray::Array2<bool>) -> u64 {
    let mut count = 0;
    for i in 0..map.shape()[0] {
        for j in 0..map.shape()[1] {
            if map[(i, j)] {
                count += count_trees_with_left_corner_part1((i, j), map);
            }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1_SQAURES: [&str; 4] = [
        "#...#
         .....
         .....
         .....
         #...#",
        ".#..#
         .....
         .....
         .#..#
         .....",
        ".....
         .....
         .##..
         .##..
         .....",
        "#.###
         .##.#
         ##.##
         .#.#.
         .##.#",
    ];

    const EXAMPLE_2_SQAURES: [&str; 4] = [
        "#..#
         .##.
         .##.
         #..#",
        "#...#
         .....
         ..#.#
         .....
         #.#.#",
        "#...#..
         .......
         ..#...#
         .......
         #...#..
         .......
         ..#...#",
        ".##..
         .##.#
         .....
         #.##.
         ..##.",
    ];

    const EXAMPLE_5_SQUARES: &str = "
        #.#.#
        .....
        #.#.#
        .....
        #.#.#";

    const EXAMPLE_30_SQUARES: &str = "
        #####
        #####
        #####
        #####
        #####";

    #[test]
    fn part1_example_1_squares() {
        for ex in EXAMPLE_1_SQAURES {
            assert_eq!(part1(&parse(ex)), 1);
        }
    }

    #[test]
    fn part1_example_2_squares() {
        for ex in EXAMPLE_2_SQAURES {
            assert_eq!(part1(&parse(ex)), 2);
        }
    }

    #[test]
    fn part1_example_5_squares() {
        assert_eq!(part1(&parse(EXAMPLE_5_SQUARES)), 5);
    }

    #[test]
    fn part1_example_30_squares() {
        assert_eq!(part1(&parse(EXAMPLE_30_SQUARES)), 30);
    }
}
