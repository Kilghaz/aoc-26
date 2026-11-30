use crate::numeric::Numeric;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Vector3<T> {
    pub x: T,
    pub y: T,
    pub z: T
}

pub type Vector3i = Vector3<i64>;
pub type Vector3f = Vector3<f64>;

impl <T: Numeric> Vector3<T> {
    pub fn add(&self, other: Vector3<T>) -> Vector3<T> {
        return Vector3::<T> { x: self.x + other.x, y: self.y + other.y, z: self.z + other.z };
    }

    pub fn subtract(&self, other: Vector3<T>) -> Vector3<T> {
        return Vector3::<T> { x: self.x - other.x, y: self.y - other.y, z: self.z - other.z };
    }

    pub fn multiply(&self, scalar: T) -> Vector3<T> {
        return Vector3::<T> { x: self.x * scalar, y: self.y * scalar, z: self.z * scalar };
    }

    pub fn cross(&self, other: Vector3<T>) -> Vector3<T> {
        Vector3 {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    pub fn dot(&self, other: Vector3<T>) -> T {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn magnitude(&self) -> f64 {
        let (x, y, z): (f64, f64, f64) = (self.x.as_(), self.y.as_(), self.z.as_());
        return (x * x + y * y + z * z).sqrt();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magnitude() {
        let vector = Vector3i { x: 2, y: 3, z: 6 };

        assert_eq!(vector.magnitude(), 7.0);
    }

    #[test]
    fn cross() {
        let x = Vector3i { x: 1, y: 0, z: 0 };
        let y = Vector3i { x: 0, y: 1, z: 0 };
        assert_eq!(x.cross(y), Vector3i { x: 0, y: 0, z: 1 });

        let a = Vector3i { x: 2, y: 3, z: 4 };
        let b = Vector3i { x: 5, y: 6, z: 7 };
        assert_eq!(a.cross(b), Vector3i { x: -3, y: 6, z: -3 });
    }
}
