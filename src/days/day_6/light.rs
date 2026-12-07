use std::collections::HashMap;

pub type LightMap = HashMap<u64, Vec<u64>>;

pub fn parse_lights(input: &str) -> LightMap {
    let mut lights: LightMap = HashMap::new();
    for line in input.lines() {
        let (left, right) = line.split_once('-').unwrap();
        let id: u64 = left.parse().unwrap();
        for other in right.split(',').map(|it| it.parse::<u64>().unwrap()) {
            lights.entry(id).or_default().push(other);
            lights.entry(other).or_default().push(id);
        }
    }
    lights
}
