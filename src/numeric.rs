use num_traits::AsPrimitive;
use std::ops::{Add, Sub, Mul, Div};

pub trait Numeric:
    Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Copy
    + AsPrimitive<f64>
{}

impl<T> Numeric for T
where
    T: Add<Output = T>
        + Sub<Output = T>
        + Mul<Output = T>
        + Div<Output = T>
        + Copy
        + AsPrimitive<f64>
{}
