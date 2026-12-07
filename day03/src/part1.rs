use crate::common::{
    Position, Square, calc_square_from_bottom_right_position, find_all_previous_trees_at_line,
    square_exists,
};

pub fn run(map: String) -> u64 {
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
                let previous_tree_in_same_line =
                    find_all_previous_trees_at_line(&current, &tree_positions);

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

#[cfg(test)]
mod tests {
    use crate::part1::run;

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
        assert_eq!(5, run(map));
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
