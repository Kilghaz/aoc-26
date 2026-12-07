use crate::days::day_7::equation::to_system;
use crate::days::day_7::location::{parse_locations, Locations, Rule};
use crate::vec2::{Vector2, Vector2i};

pub fn run(input: &str) -> String {
    let locations = parse_locations(input);
    let system = to_system(&locations);

    "".to_string()
}

fn find_position(name: &str, locations: &Locations) -> Vector2i {
    // Reference:
    // https://en.wikipedia.org/wiki/Gaussian_elimination

    Vector2i { x: 0, y: 0 }
}
