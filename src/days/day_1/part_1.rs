use crate::days::day_1::parse::parse_counts;

pub fn run(_input: &str) -> String {
    let mut counts = parse_counts(_input);

    counts.sort_by(|a, b| b.1.cmp(&a.1));

    let result: i64 = counts[..3].iter().map(|entry| entry.0).product();

    return result.to_string();
}
