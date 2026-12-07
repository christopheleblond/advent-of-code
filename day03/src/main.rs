mod common;
mod part1;

use std::fs;

use crate::common::{Position, find_all_previous_positions, format_positions, square_exists};

fn main() {
    let map = fs::read_to_string("input.txt").unwrap();

    let result = run2(map);

    println!("Result: {}", result);
}

fn run2(map: String) -> u64 {
    let mut tree_positions: Vec<Position> = Vec::new();
    let mut current: Position = (0, 0);
    let mut count = 0;

    println!("{}", map);

    for line in map.split_terminator("\n") {
        current.0 = 0;
        for col in line.chars() {
            if col == '#' {
                tree_positions.push(current);

                let previous_trees = find_all_previous_positions(&current, &tree_positions);

                println!("Previous trees: {}", format_positions(&previous_trees));

                let valid_square_count = previous_trees
                    .iter()
                    .map(|bottom_left| {
                        common::calc_square_with_all_rotations(bottom_left, &current)
                    })
                    .filter(|opt_square| {
                        if let Some(square) = opt_square {
                            square_exists(square, &tree_positions)
                        } else {
                            false
                        }
                    })
                    .count();

                count += valid_square_count as u64;
            }
            current.0 += 1;
        }

        current.1 += 1;
    }

    count
}

#[cfg(test)]
mod tests {
    use crate::run2;

    fn assert_squares(content: &str, expected_count: u64) {
        assert_eq!(expected_count, run2(String::from(content)));
    }

    #[test]
    fn run_test_1() {
        assert_squares(
            "#...#
.....
.....
.....
#...#",
            1,
        );
    }

    #[test]
    fn run_test_2() {
        assert_squares(
            ".#...
....#
.....
#....
...#.",
            1,
        );
    }

    #[test]
    fn run_test_3() {
        assert_squares(
            "..#..
.....
#...#
.....
..#..",
            1,
        );
    }

    #[test]
    fn run_test_4() {
        assert_squares(
            "....#..
.......
#......
.......
......#
.......
..#....",
            1,
        );
    }

    #[test]
    fn run_test_6squares() {
        assert_squares(
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            6,
        );
    }

    #[test]
    fn run_test_6squares_1() {
        assert_squares(
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
            6,
        );
    }

    #[test]
    fn run_test_5squares_1() {
        assert_squares(
            "#.###
.##.#
##.##
.#.#.
.##.#",
            5,
        );
    }

    #[test]
    fn run_test196squares() {
        assert_squares(
            "#######
#######
#######
#######
#######
#######
#######",
            196,
        );
    }
}
