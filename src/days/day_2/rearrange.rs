use crate::days::day_2::robot::distance_between;
use std::collections::HashMap;

pub fn rearrange_program(program: &str) -> String {
    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in program.chars() {
        *counts.entry(c).or_default() += 1;
    }

    let mut current = 'r';
    let mut result = String::new();

    while let Some(next) = find_next(current, &counts) {
        *counts.get_mut(&next).unwrap() -= 1;
        result.push(next);
        current = next;
    }

    result
}

fn find_next(current: char, counts: &HashMap<char, usize>) -> Option<char> {
    counts
        .iter()
        .filter(|&(_, &n)| n > 0)
        .map(|(&c, _)| c)
        .max_by_key(|&c| distance_between(current, c))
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
