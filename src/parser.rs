/// Splits the input into lines.
pub fn lines(input: &str) -> Vec<&str> {
    input.lines().collect()
}

/// Parses a character grid, indexed as `grid[x][y]`.
pub fn parse_grid(input: &str) -> Vec<Vec<char>> {
    let rows: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    (0..width)
        .map(|x| {
            rows.iter()
                .map(|row| row.get(x).copied().unwrap_or(' '))
                .collect()
        })
        .collect()
}

/// Extracts all (optionally negative) integers from a string.
pub fn parse_ints(input: &str) -> Vec<i64> {
    input
        .split(|c: char| !c.is_ascii_digit() && c != '-')
        .filter_map(|token| token.parse().ok())
        .collect()
}
