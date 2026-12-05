use crate::grid::Grid;
use crate::vec2::Vector2i;

pub fn find_squares_for_point(grid: &Grid<bool>, start: Vector2i) -> i64 {
    let max_k = (grid.width - start.x).min(grid.height - start.y);
    let mut squares: i64 = 0;
    for k in 1..max_k {
        if is_square(grid, start, Vector2i { x: k, y: 0 }) {
            squares += 1;
        };
    }
    squares
}

fn is_square(grid: &Grid<bool>, start: Vector2i, d: Vector2i) -> bool {
    let turned = Vector2i { x: -d.y, y: d.x };

    grid[start] && grid[start + d] && grid[start + d + turned] && grid[start + turned]
}
