use crate::days::day_6::light::{LightGrid, LightMap, parse_lights};
use crate::vec2::{Direction, Vector2i};
use std::collections::HashMap;

pub fn run(input: &str) -> String {
    let lights = parse_lights(input);
    layout_lights(&lights);

    "".to_string()
}

fn layout_lights(lights: &LightMap) -> LightGrid {
    let (&corner_id, _) = lights.iter().find(|(_id, connections)| connections.len() == 2).unwrap();

    let mut grid: LightGrid = HashMap::from([(corner_id, Vector2i { x: 0, y: 0 })]);
    let mut current: u64 = corner_id;

    loop {
        let connections = lights.get(&current).unwrap();
        let next = *connections.iter().find(|&it| !grid.contains_key(it) && lights[it].len() < 4).unwrap();
        grid.insert(next, *grid.get(&current).unwrap() + Direction::Right.into());
        current = next;

        if lights[&current].len() == 2 {
            break;
        }
    }

    grid
}
