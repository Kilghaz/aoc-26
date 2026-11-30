use std::ops::{Index, IndexMut};

use crate::vec2::Vector2i;

pub struct Grid<T> {
    pub width: i64,
    pub height: i64,
    cells: Vec<T>
}

impl <T> Grid<T> {
    fn index_of(&self, p: Vector2i) -> Option<usize> {
        if p.x < 0 || p.y < 0 || p.x >= self.width || p.y >= self.height {
            return None;
        }
        return Some((p.y * self.width + p.x) as usize);
    }

    pub fn get(&self, p: Vector2i) -> Option<&T> {
        return self.index_of(p).map(|i| &self.cells[i]);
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
