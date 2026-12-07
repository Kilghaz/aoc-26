use std::collections::HashSet;
use crate::days::day_5::button::{parse_button, Button};

pub fn run(input: &str) -> String {
    let buttons: Vec<Box<dyn Button>> = input.split_whitespace().map(parse_button).collect();
    reachable(&buttons).iter().sum::<u64>().to_string()
}

fn reachable(buttons: &[Box<dyn Button>]) -> HashSet<u64> {
    let mut seen: HashSet<u64> = HashSet::from([0]);
    let mut frontier: Vec<u64> = vec![0];

    while !frontier.is_empty() {
        let mut next = Vec::new();
        buttons.iter().for_each(|it| {
            frontier.iter().for_each(|&display| {
                let value = it.press(display);
                if value > 9999 {
                    return;
                }
                if seen.insert(value) {
                    next.push(value);
                }
            });
        });
        frontier = next
    }

    seen
}
