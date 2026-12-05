use crate::days::day_3::square::is_square;
use crate::grid::Grid;
use crate::parser::parse_grid;
use crate::vec2::Vector2i;

pub fn run(_input: &str) -> String {
    let grid = parse_grid(_input).map(|_, &v| v == '#');

    grid.iter()
        .filter(|(_, val)| **val)
        .map(|(point, _)| find_squares_for_point(&grid, point))
        .sum::<i64>()
        .to_string()
}

pub fn find_squares_for_point(grid: &Grid<bool>, start: Vector2i) -> i64 {
    let mut squares: i64 = 0;
    for dx in 1..grid.width {
        for dy in 0..grid.height {
            if is_square(grid, start, Vector2i { x: dx, y: dy }) {
                squares += 1;
            };
        }
    }
    squares
}
