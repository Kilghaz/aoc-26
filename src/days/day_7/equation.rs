use crate::days::day_7::location::{Locations, Rule};
use crate::vec2::Vector2f;
use std::collections::HashMap;

#[derive(Clone)]
pub struct Equation {
    coefficients: HashMap<String, f64>,
    constant: Vector2f,
}

pub type System = Vec<Equation>;

// https://en.wikipedia.org/wiki/Gaussian_elimination
pub fn solve(system: &System, variable: &str) -> Option<Vector2f> {
    let mut system = system.clone();

    (0..system.len()).for_each(|i| {
        let Some(v) = system[i].coefficients.keys().next().cloned() else { return };
        let pivot = system[i].coefficients[&v];
        for value in system[i].coefficients.values_mut() {
            *value = *value / pivot;
        }
        system[i].constant = system[i].constant * (1.0 / pivot);

        let eq = system[i].clone();
        system.iter_mut()
            .enumerate()
            .filter(|(j, other)| *j != i && other.coefficients.contains_key(&v))
            .for_each(|(_, other)| {
                let k = other.coefficients[&v];
                eq.coefficients.iter().for_each(|(name, c)| {
                    *other.coefficients.entry(name.clone()).or_insert(0.0) -= k * c;
                });
                other.constant = other.constant - eq.constant * k;
                other.coefficients.retain(|_, c| c.abs() > 1e-9); // retain vs. remove to account for rounding errors
            })
    });

    system.iter()
        .find(|eq| eq.coefficients.contains_key(variable) && eq.coefficients.len() == 1)
        .map(|eq| eq.constant)
}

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
    locations
        .iter()
        .flat_map(|(name, rules)| rules.iter().map(|it| to_equation(name, it)))
        .collect()
}
