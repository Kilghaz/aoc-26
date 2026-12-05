use crate::grid::Grid;
use crate::parser::parse_grid;

pub fn run(_input: &str) -> String {
    let grid = parse_grid(_input).map(|_, &v| v == '#');
    find_squares(grid).to_string()
}

fn find_squares(grid: Grid<bool>) -> i64 {
    grid.iter()
        .filter(|(_, val)| **val)
        .map(|(point, _)| crate::days::day_3::square::find_squares_for_point(&grid, point))
        .sum()
}
