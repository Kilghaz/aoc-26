use crate::vec2::Vector2i;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq)]
pub enum Rule {
    At(Vector2i),
    Offset(Vector2i, String),
    Between(String, String),
}

pub type Locations = HashMap<String, Vec<Rule>>;

pub fn parse_locations(input: &str) -> Locations {
    let mut locations = Locations::new();
    for line in input.lines() {
        let (name, rule) = parse_line(line);
        locations.entry(name.to_string()).or_default().push(rule);
    }
    locations
}

static AT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\w+) is at ([+-]?\d+),([+-]?\d+)$").unwrap());
static OFFSET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\w+) is ([+-]?\d+),([+-]?\d+) from (\w+)$").unwrap());
static BETWEEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\w+) is between (\w+) and (\w+)$").unwrap());

fn parse_line(line: &str) -> (&str, Rule) {
    if let Some((_, [name, x, y])) = AT.captures(line).map(|c| c.extract()) {
        return (name, Rule::At(parse_vector(x, y)));
    }
    if let Some((_, [name, x, y, from])) = OFFSET.captures(line).map(|c| c.extract()) {
        return (name, Rule::Offset(parse_vector(x, y), from.to_string()));
    }
    if let Some((_, [name, left, right])) = BETWEEN.captures(line).map(|c| c.extract()) {
        return (name, Rule::Between(left.to_string(), right.to_string()));
    }
    panic!("unknown rule: {line}")
}

fn parse_vector(x: &str, y: &str) -> Vector2i {
    Vector2i {
        x: x.parse().unwrap(),
        y: y.parse().unwrap(),
    }
}

#[cfg(test)]
mod tests {
    use crate::days::day_7::location::{Rule, parse_locations};
    use crate::vec2::Vector2i;

    #[test]
    fn parses_all_rule_kinds() {
        let locations = parse_locations("A is at 10606,13707\nB is +17,-161 from A\nSHOVEL is between F and C\n");

        assert_eq!(locations["A"], vec![Rule::At(Vector2i { x: 10606, y: 13707 })]);
        assert_eq!(locations["B"], vec![Rule::Offset(Vector2i { x: 17, y: -161 }, "A".to_string())]);
        assert_eq!(locations["SHOVEL"], vec![Rule::Between("F".to_string(), "C".to_string())]);
    }

    #[test]
    fn keeps_every_rule_of_a_name() {
        let locations = parse_locations("BS is -89,+131 from JRTT\nBS is between DJQD and TTGJ");

        assert_eq!(locations["BS"].len(), 2);
    }
}
