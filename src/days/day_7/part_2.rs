use crate::days::day_7::equation::{solve, to_system};
use crate::days::day_7::location::{Locations, parse_locations};
use crate::vec2::{Vector2, Vector2f, Vector2i};

pub fn run(input: &str) -> String {
    let locations = parse_locations(input);
    let Vector2 { x, y } = find_position("X", &locations);
    format!("{}, {}", x, y)
}

fn find_position(name: &str, locations: &Locations) -> Vector2i {
    let system = to_system(&locations);
    let Vector2f { x, y } = solve(&system, name).unwrap();
    Vector2i { x: x.round() as i64, y: y.round() as i64 }
}
