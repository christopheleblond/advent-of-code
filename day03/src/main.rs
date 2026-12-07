use std::fs;

type Position = (u16, u16);
type Square = (Position, Position, Position, Position);

fn main() {
    let map = fs::read_to_string("input.txt").unwrap();

    let result = run(map);

    println!("Result: {}", result);
}

fn run(map: String) -> u64 {
    let mut tree_positions: Vec<Position> = Vec::new();
    let mut current: Position = (0, 0);
    let mut count = 0;

    println!("{}", map);

    for line in map.split_terminator("\n") {
        current.0 = 0;
        for col in line.chars() {
            if col == '#' {
                tree_positions.push(current);

                // check if square in previous positions
                let mut previous_tree_in_same_line =
                    find_all_previous_trees_at_line(&current, &tree_positions);
                previous_tree_in_same_line.push(current);

                let squares = previous_tree_in_same_line
                    .iter()
                    .map(|&tree| {
                        let dimension = current.0 - tree.0;
                        calc_square_from_bottom_right_position(current, dimension)
                    })
                    .filter(|opt| {
                        if let Some(square) = opt {
                            square_exists(square, &tree_positions)
                        } else {
                            false
                        }
                    })
                    .count();

                count += squares as u64;
            }

            current.0 += 1;
        }

        current.1 += 1;
    }

    tree_positions
        .iter()
        .for_each(|(x, y)| println!("pos({}, {})", x, y));

    count
}

fn find_all_previous_trees_at_line(pos: &Position, positions: &Vec<Position>) -> Vec<Position> {
    let line = pos.1;

    let mut result: Vec<Position> = Vec::new();

    for &p in positions {
        if p.1 == pos.1 && p.0 < pos.0 {
            result.push(p);
        }
    }

    result
}

fn calc_square_from_bottom_right_position(origin: Position, dimension: u16) -> Option<Square> {
    let x = origin.0.checked_sub(dimension);
    let y = origin.1.checked_sub(dimension);

    if x.is_none() || y.is_none() {
        None
    } else {
        Some((
            (origin.0 - dimension, origin.1 - dimension),
            (origin.0, origin.1 - dimension),
            origin,
            (origin.0 - dimension, origin.1),
        ))
    }
}

fn tree_exists_at(pos: Position, positions: &Vec<Position>) -> bool {
    for &p in positions {
        if pos == p {
            return true;
        }
    }
    false
}

fn square_exists(square: &Square, positions: &Vec<Position>) -> bool {
    tree_exists_at(square.0, positions)
        && tree_exists_at(square.1, positions)
        && tree_exists_at(square.2, positions)
        && tree_exists_at(square.3, positions)
}

#[cfg(test)]
mod tests {

    use crate::run;

    #[test]
    fn run_test_1() {
        let map = String::from(
            "#...#
.....
.....
.....
#...#",
        );
        assert_eq!(1, run(map));
    }

    #[test]
    fn run_test_2() {
        let map = String::from(
            ".#..#
.....
.....
.#..#
.....",
        );
        assert_eq!(1, run(map));
    }

    #[test]
    fn run_test_3() {
        let map = String::from(
            ".....
.....
.##..
.##..
.....",
        );
        assert_eq!(1, run(map));
    }

    #[test]
    fn run_test_4() {
        let map = String::from(
            "#.###
.##.#
##.##
.#.#.
.##.#",
        );
        assert_eq!(1, run(map));
    }

    #[test]
    fn run_test_2squares_1() {
        let map = String::from(
            "#..#
.##.
.##.
#..#",
        );
        assert_eq!(2, run(map));
    }

    #[test]
    fn run_test_2squares_2() {
        let map = String::from(
            "#...#
.....
..#.#
.....
#.#.#",
        );
        assert_eq!(2, run(map));
    }

    #[test]
    fn run_test_2squares_3() {
        let map = String::from(
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        );
        assert_eq!(2, run(map));
    }

    #[test]
    fn run_test_2squares_4() {
        let map = String::from(
            ".##..
.##.#
.....
#.##.
..##.",
        );
        assert_eq!(2, run(map));
    }

    #[test]
    fn run_test_5squares() {
        let map = String::from(
            "#.#.#
.....
#.#.#
.....
#.#.#",
        );
        assert_eq!(2, run(map));
    }

    #[test]
    fn run_test_30squares() {
        let map = String::from(
            "#####
#####
#####
#####
#####",
        );
        assert_eq!(30, run(map));
    }
}
