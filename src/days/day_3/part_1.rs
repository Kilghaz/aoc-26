use crate::grid::Grid;
use crate::parser::parse_grid;
use crate::vec2::Vector2i;

pub fn run(_input: &str) -> String {
    let grid = parse_grid(_input)
        .map(|_, &v| v == '#');

    grid.iter()
        .filter(|(_, val)| **val)
        .map(|(point, _)| find_squares_for_point(&grid, point))
        .sum::<i64>()
        .to_string()
}

fn find_squares_for_point(grid: &Grid<bool>, start: Vector2i) -> i64 {
    let max_k = (grid.width - start.x).min(grid.height - start.y);
    let mut squares: i64 = 0;
    for dx in 1..max_k {
        if crate::days::day_3::square::is_square(grid, start, Vector2i { x: dx, y: 0 }) {
            squares += 1;
        };
    }
    squares
}
