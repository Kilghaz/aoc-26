use crate::days::day_6::light::{LightGrid, LightMap, parse_lights};
use crate::vec2::{Direction, Vector2i};
use std::collections::HashMap;
use std::sync::LazyLock;

pub fn run(input: &str) -> String {
    let lights = parse_lights(input);
    let grid = layout_lights(&lights);
    let orientation = find_orientation(&grid, &REFERENCE);
    let shift = REFERENCE[&1] - orientation(grid[&1]);
    let Vector2i { x, y } = orientation(grid[&2026]) + shift;
    format!("x: {}, y: {}", x, y)
}


fn find_orientation(light_grid: &LightGrid, reference: &LightGrid) -> OrientationFn {
    *ORIENTATIONS
        .iter()
        .find(|&orientation| {
            orientation(light_grid[&1]) - orientation(light_grid[&2]) == reference[&1] - reference[&2]
                && orientation(light_grid[&1]) - orientation(light_grid[&3]) == reference[&1] - reference[&3]
                && orientation(light_grid[&2]) - orientation(light_grid[&3]) == reference[&2] - reference[&3]
        })
        .unwrap()
}

fn layout_lights(lights: &LightMap) -> LightGrid {
    let (&corner_id, _) = lights.iter().find(|(_id, connections)| connections.len() == 2).unwrap();

    let mut grid: LightGrid = HashMap::from([(corner_id, Vector2i { x: 0, y: 0 })]);
    let mut current: u64 = corner_id;
    let mut row = vec![corner_id];

    loop {
        let next = *lights[&current]
            .iter()
            .find(|&it| !grid.contains_key(it) && lights[it].len() < 4)
            .unwrap();
        grid.insert(next, grid[&current] + Direction::Right.into());
        row.push(next);
        current = next;

        if lights[&current].len() == 2 {
            break;
        }
    }

    while grid.len() < lights.len() {
        let mut next_row = Vec::new();
        for id in &row {
            let above = *lights[id].iter().find(|it| !grid.contains_key(it)).unwrap();
            grid.insert(above, grid[id] + Direction::Up.into());
            next_row.push(above);
        }
        row = next_row;
    }

    grid
}

static REFERENCE: LazyLock<HashMap<u64, Vector2i>> = LazyLock::new(|| {
    HashMap::from([
        (1, Vector2i { x: 47, y: 30 }), // The light with ID 1 goes at coordinates 47,30.
        (2, Vector2i { x: 29, y: 59 }), // The light with ID 2 goes at coordinates 29,59.
        (3, Vector2i { x: 56, y: 35 }), // The light with ID 3 goes at coordinates 56,35.
    ])
});

type OrientationFn = fn(Vector2i) -> Vector2i;
static ORIENTATIONS: [OrientationFn; 8] = [
    |vec: Vector2i| Vector2i { x: vec.x, y: vec.y },
    |vec: Vector2i| Vector2i { x: vec.x, y: -vec.y },
    |vec: Vector2i| Vector2i { x: -vec.x, y: vec.y },
    |vec: Vector2i| Vector2i { x: -vec.x, y: -vec.y },
    |vec: Vector2i| Vector2i { x: vec.y, y: vec.x },
    |vec: Vector2i| Vector2i { x: vec.y, y: -vec.x },
    |vec: Vector2i| Vector2i { x: -vec.y, y: vec.x },
    |vec: Vector2i| Vector2i { x: -vec.y, y: -vec.x },
];
