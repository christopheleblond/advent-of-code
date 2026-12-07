pub type Position = (u16, u16);
pub type Square = (Position, Position, Position, Position);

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
        .filter(|(x, y)| start.0 > *x && start.1 > *y)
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
