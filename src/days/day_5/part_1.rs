use crate::days::day_5::button::{Button, parse_button};
use std::collections::HashSet;

pub fn run(input: &str) -> String {
    let buttons: Vec<Box<dyn Button>> = input.split_whitespace().map(parse_button).collect();
    reachable(&buttons, 3).iter().sum::<u64>().to_string()
}

fn reachable(buttons: &[Box<dyn Button>], presses: usize) -> HashSet<u64> {
    let mut seen: HashSet<u64> = HashSet::from([0]);
    let mut frontier: Vec<u64> = vec![0];

    for _i in 0..presses {
        let mut next = Vec::new();
        buttons.iter().for_each(|it| {
            frontier.iter().for_each(|&display| {
                let mut value = display;
                value = it.press(value);
                if seen.insert(value) {
                    next.push(value);
                }
            });
        });
        frontier = next
    }

    seen
}
