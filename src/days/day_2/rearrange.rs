use crate::days::day_2::pattern::PATTERN;
use crate::days::day_2::robot::distance_between;
use num_traits::Zero;
use std::collections::HashMap;

pub fn rearrange_program(program: &str) -> String {
    let chars: Vec<char> = program.chars().collect();
    let mut counts: HashMap<char, i64> = PATTERN
        .chars()
        .into_iter()
        .map(|pattern_char| {
            (
                pattern_char,
                chars.iter().filter(|&&c| c == pattern_char).count() as i64,
            )
        })
        .collect();

    let mut current = 'r';
    let mut result = String::new();

    while counts.iter().map(|item| item.1).sum::<i64>() > 0 {
        let next = find_next(current, &counts);
        if let Some(value) = counts.get_mut(&next) {
            *value -= 1
        };
        result.push(next);
        current = next;
    }

    result
}

fn find_next(current: char, counts: &HashMap<char, i64>) -> char {
    let mut available: Vec<char> = counts
        .iter()
        .filter(|item| !item.1.is_zero())
        .map(|item| *item.0)
        .collect();

    available.sort_by(|&a, &b| distance_between(current, b).cmp(&(distance_between(current, a))));

    *available.first().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::days::day_2::robot::run_robot;

    #[test]
    fn rearrange_rybryb() {
        assert_eq!(rearrange_program("rybryb"), "rrbbyy");
    }

    #[test]
    fn rearrange_vrvbvg() {
        assert_eq!(rearrange_program("vrvbvg"), "rvvvbg");
    }

    #[test]
    fn rearrange_and_run_groovyyoyo() {
        assert_eq!(run_robot(rearrange_program("groovyyoyo").as_str()), 55);
    }

    #[test]
    fn rearrange_and_run_roygbvroygbvroygbv() {
        assert_eq!(
            run_robot(rearrange_program("roygbvroygbvroygbv").as_str()),
            103
        );
    }
}
