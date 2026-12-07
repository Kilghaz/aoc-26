use crate::days::day_7::location::{Locations, Rule};
use crate::vec2::Vector2f;
use std::collections::HashMap;
use std::ptr::eq;

pub struct Equation {
    coefficients: HashMap<String, f64>,
    constant: Vector2f,
}

pub type System = Vec<Equation>;

pub fn to_equation(name: &str, rule: &Rule) -> Equation {
    match rule {
        Rule::At(position) => Equation {
            coefficients: HashMap::from([(name.to_string(), 1f64)]),
            constant: (*position).into(),
        },
        Rule::Offset(offset, from) => Equation {
            coefficients: HashMap::from([(name.to_string(), 1f64), (from.to_string(), -1f64)]),
            constant: (*offset).into(),
        },
        Rule::Between(left, right) => Equation {
            coefficients: HashMap::from([(name.to_string(), 2f64), (left.to_string(), -1f64), (right.to_string(), -1f64)]),
            constant: Vector2f { x: 0f64, y: 0f64 },
        },
    }
}

pub fn to_system(locations: &Locations) -> System {
    locations.iter().flat_map(|(name, rules)| {
        rules.iter().map(|it| to_equation(name, it))
    }).collect()
}
