use std::collections::HashMap;

use crate::parser::parse_ints;

pub fn run(_input: &str) -> String {
    let ids = parse_ints(_input);

    let mut counts: HashMap<i64, i64> = HashMap::new();

    for id in &ids {
        *counts.entry(*id).or_insert(0) += 1
    }

    let mut entries: Vec<_> = counts.iter().collect();
    entries.sort_by(|a, b| a.1.cmp(b.1));

    let result: i64 = (&entries[..3]).iter().map(|entry| entry.0).product();

    return result.to_string();
}
