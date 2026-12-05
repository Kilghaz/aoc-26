use crate::grid::Grid;
use crate::vec2::Vector2i;

pub fn find_squares(grid: Grid<bool>) -> i64 {
    grid.iter()
        .filter(|(_, val)| **val)
        .map(|(point, _)| find_squares_for_point(&grid, point))
        .sum()
}

fn find_squares_for_point(grid: &Grid<bool>, start: Vector2i) -> i64 {
    let max_k = (grid.width - start.x).min(grid.height - start.y);
    let mut squares: i64 = 0;
    for k in 1..max_k {
        if is_square(grid, start, k) {
            squares += 1;
        };
    }
    squares
}

fn is_square(grid: &Grid<bool>, start: Vector2i, k: i64) -> bool {
    grid[start]
        && grid[Vector2i {
            x: start.x + k,
            y: start.y,
        }]
        && grid[Vector2i {
            x: start.x,
            y: start.y + k,
        }]
        && grid[Vector2i {
            x: start.x + k,
            y: start.y + k,
        }]
}
