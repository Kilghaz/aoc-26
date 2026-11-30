use crate::numeric::Numeric;

use strum::{EnumIter};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Vector2 <T> {
    pub x: T,
    pub y: T
}

pub type Vector2i = Vector2<i64>;
pub type Vector2f = Vector2<f64>;

impl <T : Numeric> Vector2 <T> {
    pub fn add(&self, other: Vector2<T>) -> Vector2<T> {
        return Vector2::<T> { x: self.x + other.x, y: self.y + other.y };
    }

    pub fn subtract(&self, other: Vector2<T>) -> Vector2<T> {
        return Vector2::<T> { x: self.x - other.x, y: self.y - other.y };
    }

    pub fn multiply(&self, scalar: T) -> Vector2<T> {
        return Vector2::<T> { x: self.x * scalar, y: self.y * scalar };
    }
}

#[derive(Debug, Clone, Copy, EnumIter)]
pub enum Direction {
    Up,
	Down,
	Left,
	Right,
	UpRight,
	DownRight,
	UpLeft,
	DownLeft,
}

#[derive(Debug, Clone, Copy, EnumIter)]
pub enum OrthogonalDirection {
    Up,
	Down,
	Left,
	Right,
}

#[derive(Debug, Clone, Copy, EnumIter)]
pub enum DiagonalDirection {
    UpRight,
	DownRight,
	UpLeft,
	DownLeft,
}

impl From<OrthogonalDirection> for Direction {
    fn from(value: OrthogonalDirection) -> Self {
        match value {
            OrthogonalDirection::Up => Direction::Up,
            OrthogonalDirection::Down => Direction::Down,
            OrthogonalDirection::Left => Direction::Left,
            OrthogonalDirection::Right => Direction::Right,
        }
    }
}

impl From<DiagonalDirection> for Direction {
    fn from(value: DiagonalDirection) -> Self {
        match value {
            DiagonalDirection::UpLeft => Direction::UpLeft,
            DiagonalDirection::UpRight => Direction::UpRight,
            DiagonalDirection::DownLeft => Direction::DownLeft,
            DiagonalDirection::DownRight => Direction::DownRight,
        }
    }
}

impl From<Direction> for Vector2i {
    fn from(direction: Direction) -> Self {
        match direction {
            Direction::Up => Vector2i {x: 0, y: 1},
            Direction::Down => Vector2i {x: 0, y: -1},
            Direction::Left => Vector2i {x: -1, y: 0},
            Direction::Right => Vector2i {x: 1, y: 0},
            Direction::UpRight => Vector2i {x: 1, y: 1},
            Direction::DownRight => Vector2i {x: 1, y: -1},
            Direction::UpLeft => Vector2i {x: -1, y: 1},
            Direction::DownLeft => Vector2i {x: -1, y: -1},
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTOR_FIXTURE_A: Vector2i = Vector2i { x: 5, y: 10 };
    const VECTOR_FIXTURE_B: Vector2i = Vector2i { x: 3, y: 6 };

    #[test]
    fn add() {
        let result = VECTOR_FIXTURE_A.add(VECTOR_FIXTURE_B);

        assert_eq!(result.x, 8);
        assert_eq!(result.y, 16);
    }

    #[test]
    fn subtract() {
        let result = VECTOR_FIXTURE_A.subtract(VECTOR_FIXTURE_B);

        assert_eq!(result.x, 2);
        assert_eq!(result.y, 4);
    }

    #[test]
    fn multiplay() {
        let result = VECTOR_FIXTURE_A.multiply(10);

        assert_eq!(result.x, 50);
        assert_eq!(result.y, 100);
    }
}
