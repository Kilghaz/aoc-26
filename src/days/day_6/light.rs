use std::collections::HashMap;

pub fn parse_lights(input: &str) -> HashMap<u64, Vec<u64>> {
    let mut lights: HashMap<u64, Vec<u64>> = HashMap::new();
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
