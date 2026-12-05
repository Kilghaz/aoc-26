use crate::days::day_3::square::find_squares;
use crate::parser::parse_grid;

pub fn run(_input: &str) -> String {
    let grid = parse_grid(_input).map(|_, &v| v == '#');

    find_squares(grid).to_string()
}
