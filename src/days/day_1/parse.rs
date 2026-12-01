use std::collections::HashMap;

use crate::parser::parse_ints;

pub fn parse_counts(input: &str) -> Vec<(i64, i64)> {
    let ids = parse_ints(input);

    let mut counts: HashMap<i64, i64> = HashMap::new();

    for id in &ids {
        *counts.entry(*id).or_insert(0) += 1
    }

    return counts.into_iter().collect();
}
