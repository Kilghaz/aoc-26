use std::ops::{Index, IndexMut};

use crate::vec2::Vector2i;

pub struct Grid<T> {
    pub width: i64,
    pub height: i64,
    cells: Vec<T>
}

impl <T> Grid<T> {
    /// Creates a grid from its cells in row-major order (row 0 first).
    pub fn new(width: i64, height: i64, cells: Vec<T>) -> Grid<T> {
        assert_eq!(cells.len() as i64, width * height, "cell count does not match {width}x{height}");
        return Grid { width, height, cells };
    }

    fn index_of(&self, p: Vector2i) -> Option<usize> {
        if p.x < 0 || p.y < 0 || p.x >= self.width || p.y >= self.height {
            return None;
        }
        Some((p.y * self.width + p.x) as usize)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Vector2i, &T)> {
        self.cells.iter().enumerate().map(|(i, value)| {
            let i = i as i64;
            (Vector2i { x: i % self.width, y: i / self.width }, value)
        })
    }

    pub fn get(&self, p: Vector2i) -> Option<&T> {
        self.index_of(p).map(|i| &self.cells[i])
    }

    pub fn map<U>(&self, f: impl Fn(Vector2i, &T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            cells: self.iter().map(|(p, value)| f(p, value)).collect(),
        }
    }
}

impl<T> Index<Vector2i> for Grid<T> {
    type Output = T;

    fn index(&self, p: Vector2i) -> &T {
        match self.index_of(p) {
            Some(i) => &self.cells[i],
            None => panic!("{p:?} is outside the {}x{} grid", self.width, self.height),
        }
    }
}

impl<T> IndexMut<Vector2i> for Grid<T> {
    fn index_mut(&mut self, p: Vector2i) -> &mut T {
        match self.index_of(p) {
            Some(i) => &mut self.cells[i],
            None => panic!("{p:?} is outside the {}x{} grid", self.width, self.height),
        }
    }
}
