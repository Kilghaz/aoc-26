use crate::grid::Grid;
use crate::vec2::Vector2i;

pub fn find_squares(grid: Grid<bool>, find_squares_for_point: impl Fn(&Grid<bool>, Vector2i) -> i64) -> i64 {
    grid.iter()
        .filter(|(_, val)| **val)
        .map(|(point, _)| find_squares_for_point(&grid, point))
        .sum::<i64>()
}

pub fn is_square(grid: &Grid<bool>, start: Vector2i, d: Vector2i) -> bool {
    let turned = Vector2i { x: -d.y, y: d.x };
    let is_tree = |p: Vector2i| grid.get(p) == Some(&true);
    is_tree(start) && is_tree(start + d) && is_tree(start + d + turned) && is_tree(start + turned)
}
