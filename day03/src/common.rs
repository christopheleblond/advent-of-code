use std::fmt::{Display, write};

pub type Position = (u16, u16);
pub type Square = (Position, Position, Position, Position);

pub fn format_position(pos: Position) -> String {
    format!("({}, {})", pos.0, pos.1)
}

pub fn format_positions(positions: &Vec<Position>) -> String {
    let mut output = String::new();

    for pos in positions {
        output.push_str(&format_position(*pos));
    }

    output
}

pub fn find_all_previous_trees_at_line(pos: &Position, positions: &Vec<Position>) -> Vec<Position> {
    let line = pos.1;

    let mut result: Vec<Position> = Vec::new();

    for &p in positions {
        if p.1 == pos.1 && p.0 < pos.0 {
            result.push(p);
        }
    }

    result
}

pub fn find_all_previous_positions(start: &Position, positions: &Vec<Position>) -> Vec<Position> {
    positions
        .iter()
        .filter(|(x, y)| {
            if *x == start.0 && *y == start.1 {
                false
            } else {
                start.0 >= *x && start.1 >= *y
            }
        })
        .copied()
        .collect()
}

pub fn calc_square_with_all_rotations(
    bottom_left: &Position,
    bottom_right: &Position,
) -> Option<Square> {
    let dimensions = (
        bottom_right.0 - bottom_left.0,
        bottom_right.1 - bottom_left.1,
    );

    let ax = bottom_left.0 + dimensions.1;
    let ay = bottom_left.1.checked_sub(dimensions.0);
    if ay.is_none() {
        None
    } else {
        let bx = ax + dimensions.0;
        let by = ay.unwrap() + dimensions.1;

        let top_left = (ax, ay.unwrap());
        let top_right = (bx, by);

        return Some((top_left, top_right, *bottom_left, *bottom_right));
    }

    /*
        A.x = C.x + dim.y
    A.y = C.y - dim.x

    B.x = A.x + dim.x
    B.y = A.y + dim.y

         */
}

pub fn calc_square_from_bottom_right_position(origin: Position, dimension: u16) -> Option<Square> {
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

pub fn tree_exists_at(pos: Position, positions: &Vec<Position>) -> bool {
    for &p in positions {
        if pos == p {
            return true;
        }
    }
    false
}

pub fn square_exists(square: &Square, positions: &Vec<Position>) -> bool {
    tree_exists_at(square.0, positions)
        && tree_exists_at(square.1, positions)
        && tree_exists_at(square.2, positions)
        && tree_exists_at(square.3, positions)
}
