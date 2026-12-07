use crate::days::day_7::location::{Locations, Rule, parse_locations};
use crate::vec2::{Vector2, Vector2i};

pub fn run(input: &str) -> String {
    let locations = parse_locations(input);
    let Vector2 { x, y } = find_position("SHOVEL", &locations);
    format!("{}, {}", x, y)
}

fn find_position(name: &str, locations: &Locations) -> Vector2i {
    match &locations[name][0] {
        Rule::At(position) => *position,
        Rule::Offset(offset, from) => find_position(from, locations) + *offset,
        Rule::Between(left, right) => {
            let sum = find_position(left, locations) + find_position(right, locations);
            Vector2i {
                x: sum.x / 2,
                y: sum.y / 2,
            }
        }
    }
}
