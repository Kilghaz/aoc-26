use crate::grid::Grid;

pub fn parse_lines(input: &str) -> Vec<&str> {
    input.lines().collect()
}

pub fn parse_grid(input: &str) -> Grid<char> {
    let rows: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    let cells = rows
        .iter()
        .flat_map(|row| (0..width).map(|x| row.get(x).copied().unwrap_or(' ')))
        .collect();
    Grid::new(width as i64, rows.len() as i64, cells)
}

pub fn parse_ints(input: &str) -> Vec<i64> {
    input
        .split(|c: char| !c.is_ascii_digit() && c != '-')
        .filter_map(|token| token.parse().ok())
        .collect()
}
