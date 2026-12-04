use crate::util::grid::Grid;
use crate::util::Point;

pub fn day03(input: Grid) -> u16 {
    let mut acc = 0;

    for y in 0..input.rows() {
        for x in 0..input.columns() {
            let point = Point::new(x as i32, y as i32);
            if input[&point] == '#' {
                acc += find_southeast_corners(&input, &point);
            }
        }
    }

    return acc;
}

fn find_southeast_corners(input: &Grid, from: &Point) -> u16 {
    let diagonal_offset = Point::new(1, 1);

    let mut acc = 0;

    let mut pointer: Point = from.clone() + &diagonal_offset;
    while input.is_in_range(&pointer) {
        if are_corners_set(input, &from, &pointer) {
            acc += 1;
        }

        pointer = pointer + &diagonal_offset;
    }

    return acc;
}

fn are_corners_set(input: &Grid, nw_corner: &Point, se_corner: &Point) -> bool {
    let ne_corner = Point::new(se_corner.x(), nw_corner.y());
    let sw_corner = Point::new(nw_corner.x(), se_corner.y());

    return input[&ne_corner] == '#'
        && input[&sw_corner] == '#'
        && input[&se_corner] == '#'
        && input[&nw_corner] == '#';
}