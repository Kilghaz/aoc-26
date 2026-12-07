use crate::days::day_6::light::parse_lights;
use std::collections::{HashMap, HashSet};

pub fn run(input: &str) -> String {
    let lights = parse_lights(input);

    find_center(&lights).to_string()
}

type LightMap = HashMap<u64, Vec<u64>>;

fn find_center(lights: &LightMap) -> u64 {
    let mut current: LightMap = lights.clone();

    while current.len() > 1 {
        current.retain(|_id, connections| connections.len() > 3);
        let remaining: HashSet<u64> = current.keys().copied().collect();
        current.values_mut().for_each(|connections| {
            connections.retain(|it| remaining.contains(it))
        });
    }

    *current.keys().next().unwrap()
}
