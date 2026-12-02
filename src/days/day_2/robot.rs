use crate::days::day_2::pattern::PATTERN;

const START: char = 'r';

pub fn run_robot(program: &str) -> i64 {
    std::iter::once(START)
        .chain(program.chars())
        .zip(program.chars())
        .map(|(from, to)| distance_between(from, to))
        .sum()
}

pub fn distance_between(a: char, b: char) -> i64 {
    let n = PATTERN.len();
    ((position(b) + n - position(a) - 1) % n + 1) as i64
}

fn position(c: char) -> usize {
    PATTERN
        .find(c)
        .unwrap_or_else(|| panic!("{c:?} is not a valid color"))
}

#[cfg(test)]
mod tests {
    use crate::days::day_2::robot::run_robot;

    #[test]
    fn run_obbvb() {
        assert_eq!(run_robot("obbvb"), 16);
    }

    #[test]
    fn run_roygbv() {
        assert_eq!(run_robot("roygbv"), 11);
    }

    #[test]
    fn run_vbgyor() {
        assert_eq!(run_robot("vbgyor"), 30);
    }

    #[test]
    fn run_vvvvvv() {
        assert_eq!(run_robot("vvvvvv"), 35);
    }
}
